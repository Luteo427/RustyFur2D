# Записи 1635001–1636000

[По модулям](README.md) · [Предыдущий том](symbols-1635.md) · [Следующий том](symbols-1637.md)

<a id="sym-1635001"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 661 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 661–685

```
663 Инициализирует — : impl_( 0)
667 Объявляет — stack_context stack_ctx;
669 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
670 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
672 Операция — typedef detail::pull_coroutine_object< push_coroutine< R >, R, Fn, StackAllocator > object_t;
676 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
677 Вызывает BOOST_ASSERT( 0 != size)
678 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
679 Вызывает BOOST_ASSERT( 0 != sp)
681 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
683 Вызывает BOOST_ASSERT( impl_)
684 Вызывает impl_->pull()
```

<a id="sym-1635002"></a>

## boost::coroutines::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 688 · function

```
boost::coroutines::pull_coroutine::~pull_coroutine()
```

AST · строки 688–695

```
690 Если ( 0 != impl_)
692   Вызывает impl_->destroy()
693   Записывает в impl_ значение 0
```

<a id="sym-1635003"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 697 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (pull_coroutine)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 697–699

```
699 Вызывает swap( other)
```

<a id="sym-1635004"></a>

## boost::coroutines::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 701 · function

```
pull_coroutine & boost::coroutines::pull_coroutine::operator =(BOOST_RV_REF (pull_coroutine)other)
```

Границы Ctags · строки 701–706

```
703 Объявляет — pull_coroutine tmp( boost::move( other) );
704 Вызывает swap( tmp)
705 Возвращает * this
```

<a id="sym-1635005"></a>

## boost::coroutines::pull_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 708 · prototype

```
boost::coroutines::pull_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635006"></a>

## boost::coroutines::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 710 · function

```
bool boost::coroutines::pull_coroutine::operator !() const
```

AST · строки 710–711

```
711 Возвращает 0 == impl_ || impl_->is_complete()
```

<a id="sym-1635007"></a>

## boost::coroutines::pull_coroutine::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 713 · function

```
void boost::coroutines::pull_coroutine::swap(pull_coroutine & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 713–714

```
714 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1635008"></a>

## boost::coroutines::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 716 · function

```
pull_coroutine & boost::coroutines::pull_coroutine::operator ()()
```

Границы Ctags · строки 716–722

```
718 Вызывает BOOST_ASSERT( * this)
720 Вызывает impl_->pull()
721 Возвращает * this
```

<a id="sym-1635009"></a>

## boost::coroutines::pull_coroutine::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 724 · function

```
R boost::coroutines::pull_coroutine::get() const
```

AST · строки 724–729

```
726 Вызывает BOOST_ASSERT( 0 != impl_)
728 Возвращает impl_->get()
```

<a id="sym-1635010"></a>

## boost::coroutines::pull_coroutine::iterator::fetch_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 737 · function

```
void boost::coroutines::pull_coroutine::iterator::fetch_()
```

AST · строки 737–748

```
739 Вызывает BOOST_ASSERT( c_)
741 Если ( ! ( * c_) )
743   Записывает в c_ значение 0
744   Записывает в val_ значение 0
745   Завершает вызов без значения
747 Записывает в val_ значение c_->impl_->get_pointer()
```

<a id="sym-1635011"></a>

## boost::coroutines::pull_coroutine::iterator::increment_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 750 · function

```
void boost::coroutines::pull_coroutine::iterator::increment_()
```

AST · строки 750–757

```
752 Вызывает BOOST_ASSERT( c_)
753 Вызывает BOOST_ASSERT( * c_)
755 Вызывает ( * c_)()
756 Вызывает fetch_()
```

<a id="sym-1635012"></a>

## boost::coroutines::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 769 · function

```
boost::coroutines::pull_coroutine::iterator::iterator()
```

AST · строки 769–771

```
769 Инициализирует — : c_( 0), val_( 0)
771 Пустое тело функции.
```

<a id="sym-1635013"></a>

## boost::coroutines::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 773 · function

```
boost::coroutines::pull_coroutine::iterator::iterator(pull_coroutine<R> * c)
```

AST · строки 773–775

```
773 Инициализирует — : c_( c), val_( 0)
775 Вызывает fetch_()
```

<a id="sym-1635014"></a>

## boost::coroutines::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 777 · function

```
boost::coroutines::pull_coroutine::iterator::iterator(iterator const & other)
```

AST · строки 777–779

```
777 Инициализирует — : c_( other.c_), val_( other.val_)
779 Пустое тело функции.
```

<a id="sym-1635015"></a>

## boost::coroutines::pull_coroutine::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 781 · function

```
iterator & boost::coroutines::pull_coroutine::iterator::operator =(iterator const & other)
```

Границы Ctags · строки 781–787

```
783 Если ( this == & other)
783   Возвращает * this
784 Записывает в c_ значение other.c_
785 Записывает в val_ значение other.val_
786 Возвращает * this
```

<a id="sym-1635016"></a>

## boost::coroutines::pull_coroutine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 789 · function

```
bool boost::coroutines::pull_coroutine::iterator::operator ==(iterator const & other) const
```

AST · строки 789–790

```
790 Возвращает other.c_ == c_ && other.val_ == val_
```

<a id="sym-1635017"></a>

## boost::coroutines::pull_coroutine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 792 · function

```
bool boost::coroutines::pull_coroutine::iterator::operator !=(iterator const & other) const
```

AST · строки 792–793

```
793 Возвращает other.c_ != c_ || other.val_ != val_
```

<a id="sym-1635018"></a>

## boost::coroutines::pull_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 795 · function

```
iterator & boost::coroutines::pull_coroutine::iterator::operator ++()
```

Границы Ctags · строки 795–799

```
797 Вызывает increment_()
798 Возвращает * this
```

<a id="sym-1635019"></a>

## boost::coroutines::pull_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 801 · prototype

```
iterator boost::coroutines::pull_coroutine::iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635020"></a>

## boost::coroutines::pull_coroutine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 803 · function

```
reference_t boost::coroutines::pull_coroutine::iterator::operator *() const
```

AST · строки 803–809

```
805 Если ( ! val_)
806   Вызывает boost::throw_exception( invalid_result() )
808 Возвращает * val_
```

<a id="sym-1635021"></a>

## boost::coroutines::pull_coroutine::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 811 · function

```
pointer_t boost::coroutines::pull_coroutine::iterator::operator ->() const
```

AST · строки 811–817

```
813 Если ( ! val_)
814   Вызывает boost::throw_exception( invalid_result() )
816 Возвращает val_
```

<a id="sym-1635022"></a>

## boost::coroutines::pull_coroutine::const_iterator::fetch_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 826 · function

```
void boost::coroutines::pull_coroutine::const_iterator::fetch_()
```

AST · строки 826–837

```
828 Вызывает BOOST_ASSERT( c_)
830 Если ( ! ( * c_) )
832   Записывает в c_ значение 0
833   Записывает в val_ значение 0
834   Завершает вызов без значения
836 Записывает в val_ значение c_->impl_->get_pointer()
```

<a id="sym-1635023"></a>

## boost::coroutines::pull_coroutine::const_iterator::increment_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 839 · function

```
void boost::coroutines::pull_coroutine::const_iterator::increment_()
```

AST · строки 839–846

```
841 Вызывает BOOST_ASSERT( c_)
842 Вызывает BOOST_ASSERT( * c_)
844 Вызывает ( * c_)()
845 Вызывает fetch_()
```

<a id="sym-1635024"></a>

## boost::coroutines::pull_coroutine::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 858 · function

```
boost::coroutines::pull_coroutine::const_iterator::const_iterator()
```

AST · строки 858–860

```
858 Инициализирует — : c_( 0), val_( 0)
860 Пустое тело функции.
```

<a id="sym-1635025"></a>

## boost::coroutines::pull_coroutine::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 862 · function

```
boost::coroutines::pull_coroutine::const_iterator::const_iterator(pull_coroutine<R> const * c)
```

AST · строки 862–865

```
862 Инициализирует — : c_( const_cast< pull_coroutine< R > * >( c) ), val_( 0)
865 Вызывает fetch_()
```

<a id="sym-1635026"></a>

## boost::coroutines::pull_coroutine::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 867 · function

```
boost::coroutines::pull_coroutine::const_iterator::const_iterator(const_iterator const & other)
```

AST · строки 867–869

```
867 Инициализирует — : c_( other.c_), val_( other.val_)
869 Пустое тело функции.
```

<a id="sym-1635027"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 871 · function

```
const_iterator & boost::coroutines::pull_coroutine::const_iterator::operator =(const_iterator const & other)
```

Границы Ctags · строки 871–877

```
873 Если ( this == & other)
873   Возвращает * this
874 Записывает в c_ значение other.c_
875 Записывает в val_ значение other.val_
876 Возвращает * this
```

<a id="sym-1635028"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 879 · function

```
bool boost::coroutines::pull_coroutine::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 879–880

```
880 Возвращает other.c_ == c_ && other.val_ == val_
```

<a id="sym-1635029"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 882 · function

```
bool boost::coroutines::pull_coroutine::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 882–883

```
883 Возвращает other.c_ != c_ || other.val_ != val_
```

<a id="sym-1635030"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 885 · function

```
const_iterator & boost::coroutines::pull_coroutine::const_iterator::operator ++()
```

Границы Ctags · строки 885–889

```
887 Вызывает increment_()
888 Возвращает * this
```

<a id="sym-1635031"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 891 · prototype

```
const_iterator boost::coroutines::pull_coroutine::const_iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635032"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 893 · function

```
reference_t boost::coroutines::pull_coroutine::const_iterator::operator *() const
```

AST · строки 893–899

```
895 Если ( ! val_)
896   Вызывает boost::throw_exception( invalid_result() )
898 Возвращает * val_
```

<a id="sym-1635033"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 901 · function

```
pointer_t boost::coroutines::pull_coroutine::const_iterator::operator ->() const
```

AST · строки 901–907

```
903 Если ( ! val_)
904   Вызывает boost::throw_exception( invalid_result() )
906 Возвращает val_
```

<a id="sym-1635034"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 931 · function

```
pull_coroutine boost::coroutines::pull_coroutine::pull_coroutine(detail::synthesized_t::flag_t,impl_type & impl)
```

AST · строки 931–933

```
931 Инициализирует — : impl_( & impl)
933 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635035"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 936 · function

```
boost::coroutines::pull_coroutine::pull_coroutine()
```

Границы Ctags · строки 936–938

```
938 Пустое тело функции.
```

<a id="sym-1635036"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 944 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(coroutine_fn fn,attributes const & attrs=attributes ())
```

AST · строки 944–968

```
945 Инициализирует — : impl_( 0)
949 Объявляет — stack_context stack_ctx;
950 Объявляет — stack_allocator stack_alloc;
952 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
953 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
955 Операция — typedef detail::pull_coroutine_object< push_coroutine< R & >, R &, coroutine_fn, stack_allocator > object_t;
959 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
960 Вызывает BOOST_ASSERT( 0 != size)
961 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
962 Вызывает BOOST_ASSERT( 0 != sp)
964 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
966 Вызывает BOOST_ASSERT( impl_)
967 Вызывает impl_->pull()
```

<a id="sym-1635037"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 971 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 971–995

```
973 Инициализирует — : impl_( 0)
977 Объявляет — stack_context stack_ctx;
979 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
980 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
982 Операция — typedef detail::pull_coroutine_object< push_coroutine< R & >, R &, coroutine_fn, StackAllocator > object_t;
986 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
987 Вызывает BOOST_ASSERT( 0 != size)
988 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
989 Вызывает BOOST_ASSERT( 0 != sp)
991 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
993 Вызывает BOOST_ASSERT( impl_)
994 Вызывает impl_->pull()
```

<a id="sym-1635038"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 998 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes ())
```

AST · строки 998–1022

```
999 Инициализирует — : impl_( 0)
1003 Объявляет — stack_context stack_ctx;
1004 Объявляет — stack_allocator stack_alloc;
1006 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1007 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1009 Операция — typedef detail::pull_coroutine_object< push_coroutine< R & >, R &, Fn, stack_allocator > object_t;
1013 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1014 Вызывает BOOST_ASSERT( 0 != size)
1015 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1016 Вызывает BOOST_ASSERT( 0 != sp)
1018 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1020 Вызывает BOOST_ASSERT( impl_)
1021 Вызывает impl_->pull()
```

<a id="sym-1635039"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1025 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 1025–1049

```
1027 Инициализирует — : impl_( 0)
1031 Объявляет — stack_context stack_ctx;
1033 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1034 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1036 Операция — typedef detail::pull_coroutine_object< push_coroutine< R & >, R &, Fn, StackAllocator > object_t;
1040 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1041 Вызывает BOOST_ASSERT( 0 != size)
1042 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1043 Вызывает BOOST_ASSERT( 0 != sp)
1045 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1047 Вызывает BOOST_ASSERT( impl_)
1048 Вызывает impl_->pull()
```

<a id="sym-1635040"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1052 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(Fn fn,attributes const & attrs=attributes ())
```

AST · строки 1052–1076

```
1053 Инициализирует — : impl_( 0)
1057 Объявляет — stack_context stack_ctx;
1058 Объявляет — stack_allocator stack_alloc;
1060 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1061 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1063 Операция — typedef detail::pull_coroutine_object< push_coroutine< R & >, R &, Fn, stack_allocator > object_t;
1067 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1068 Вызывает BOOST_ASSERT( 0 != size)
1069 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1070 Вызывает BOOST_ASSERT( 0 != sp)
1072 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1074 Вызывает BOOST_ASSERT( impl_)
1075 Вызывает impl_->pull()
```

<a id="sym-1635041"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1079 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 1079–1103

```
1081 Инициализирует — : impl_( 0)
1085 Объявляет — stack_context stack_ctx;
1087 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1088 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1090 Операция — typedef detail::pull_coroutine_object< push_coroutine< R & >, R &, Fn, StackAllocator > object_t;
1094 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1095 Вызывает BOOST_ASSERT( 0 != size)
1096 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1097 Вызывает BOOST_ASSERT( 0 != sp)
1099 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1101 Вызывает BOOST_ASSERT( impl_)
1102 Вызывает impl_->pull()
```

<a id="sym-1635042"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1106 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes ())
```

AST · строки 1106–1130

```
1107 Инициализирует — : impl_( 0)
1111 Объявляет — stack_context stack_ctx;
1112 Объявляет — stack_allocator stack_alloc;
1114 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1115 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1117 Операция — typedef detail::pull_coroutine_object< push_coroutine< R & >, R &, Fn, stack_allocator > object_t;
1121 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1122 Вызывает BOOST_ASSERT( 0 != size)
1123 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1124 Вызывает BOOST_ASSERT( 0 != sp)
1126 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1128 Вызывает BOOST_ASSERT( impl_)
1129 Вызывает impl_->pull()
```

<a id="sym-1635043"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1133 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 1133–1157

```
1135 Инициализирует — : impl_( 0)
1139 Объявляет — stack_context stack_ctx;
1141 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1142 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1144 Операция — typedef detail::pull_coroutine_object< push_coroutine< R & >, R &, Fn, StackAllocator > object_t;
1148 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1149 Вызывает BOOST_ASSERT( 0 != size)
1150 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1151 Вызывает BOOST_ASSERT( 0 != sp)
1153 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1155 Вызывает BOOST_ASSERT( impl_)
1156 Вызывает impl_->pull()
```

<a id="sym-1635044"></a>

## boost::coroutines::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1160 · function

```
boost::coroutines::pull_coroutine::~pull_coroutine()
```

AST · строки 1160–1167

```
1162 Если ( 0 != impl_)
1164   Вызывает impl_->destroy()
1165   Записывает в impl_ значение 0
```

<a id="sym-1635045"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1169 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (pull_coroutine)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1169–1171

```
1171 Вызывает swap( other)
```

<a id="sym-1635046"></a>

## boost::coroutines::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1173 · function

```
pull_coroutine & boost::coroutines::pull_coroutine::operator =(BOOST_RV_REF (pull_coroutine)other)
```

Границы Ctags · строки 1173–1178

```
1175 Объявляет — pull_coroutine tmp( boost::move( other) );
1176 Вызывает swap( tmp)
1177 Возвращает * this
```

<a id="sym-1635047"></a>

## boost::coroutines::pull_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1180 · prototype

```
boost::coroutines::pull_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635048"></a>

## boost::coroutines::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1182 · function

```
bool boost::coroutines::pull_coroutine::operator !() const
```

AST · строки 1182–1183

```
1183 Возвращает 0 == impl_ || impl_->is_complete()
```

<a id="sym-1635049"></a>

## boost::coroutines::pull_coroutine::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1185 · function

```
void boost::coroutines::pull_coroutine::swap(pull_coroutine & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 1185–1186

```
1186 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1635050"></a>

## boost::coroutines::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1188 · function

```
pull_coroutine & boost::coroutines::pull_coroutine::operator ()()
```

Границы Ctags · строки 1188–1194

```
1190 Вызывает BOOST_ASSERT( * this)
1192 Вызывает impl_->pull()
1193 Возвращает * this
```

<a id="sym-1635051"></a>

## boost::coroutines::pull_coroutine::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1196 · function

```
R & boost::coroutines::pull_coroutine::get() const
```

Возвращает результат impl_->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1196–1197

```
1197 Возвращает impl_->get()
```

<a id="sym-1635052"></a>

## boost::coroutines::pull_coroutine::iterator::fetch_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1205 · function

```
void boost::coroutines::pull_coroutine::iterator::fetch_()
```

AST · строки 1205–1216

```
1207 Вызывает BOOST_ASSERT( c_)
1209 Если ( ! ( * c_) )
1211   Записывает в c_ значение 0
1212   Записывает в val_ значение 0
1213   Завершает вызов без значения
1215 Записывает в val_ значение c_->impl_->get_pointer()
```

<a id="sym-1635053"></a>

## boost::coroutines::pull_coroutine::iterator::increment_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1218 · function

```
void boost::coroutines::pull_coroutine::iterator::increment_()
```

AST · строки 1218–1225

```
1220 Вызывает BOOST_ASSERT( c_)
1221 Вызывает BOOST_ASSERT( * c_)
1223 Вызывает ( * c_)()
1224 Вызывает fetch_()
```

<a id="sym-1635054"></a>

## boost::coroutines::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1237 · function

```
boost::coroutines::pull_coroutine::iterator::iterator()
```

AST · строки 1237–1239

```
1237 Инициализирует — : c_( 0), val_( 0)
1239 Пустое тело функции.
```

<a id="sym-1635055"></a>

## boost::coroutines::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1241 · function

```
boost::coroutines::pull_coroutine::iterator::iterator(pull_coroutine<R &> * c)
```

AST · строки 1241–1243

```
1241 Инициализирует — : c_( c), val_( 0)
1243 Вызывает fetch_()
```

<a id="sym-1635056"></a>

## boost::coroutines::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1245 · function

```
boost::coroutines::pull_coroutine::iterator::iterator(iterator const & other)
```

AST · строки 1245–1247

```
1245 Инициализирует — : c_( other.c_), val_( other.val_)
1247 Пустое тело функции.
```

<a id="sym-1635057"></a>

## boost::coroutines::pull_coroutine::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1249 · function

```
iterator & boost::coroutines::pull_coroutine::iterator::operator =(iterator const & other)
```

Границы Ctags · строки 1249–1255

```
1251 Если ( this == & other)
1251   Возвращает * this
1252 Записывает в c_ значение other.c_
1253 Записывает в val_ значение other.val_
1254 Возвращает * this
```

<a id="sym-1635058"></a>

## boost::coroutines::pull_coroutine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1257 · function

```
bool boost::coroutines::pull_coroutine::iterator::operator ==(iterator const & other) const
```

AST · строки 1257–1258

```
1258 Возвращает other.c_ == c_ && other.val_ == val_
```

<a id="sym-1635059"></a>

## boost::coroutines::pull_coroutine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1260 · function

```
bool boost::coroutines::pull_coroutine::iterator::operator !=(iterator const & other) const
```

AST · строки 1260–1261

```
1261 Возвращает other.c_ != c_ || other.val_ != val_
```

<a id="sym-1635060"></a>

## boost::coroutines::pull_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1263 · function

```
iterator & boost::coroutines::pull_coroutine::iterator::operator ++()
```

Границы Ctags · строки 1263–1267

```
1265 Вызывает increment_()
1266 Возвращает * this
```

<a id="sym-1635061"></a>

## boost::coroutines::pull_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1269 · prototype

```
iterator boost::coroutines::pull_coroutine::iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635062"></a>

## boost::coroutines::pull_coroutine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1271 · function

```
reference_t boost::coroutines::pull_coroutine::iterator::operator *() const
```

AST · строки 1271–1277

```
1273 Если ( ! val_)
1274   Вызывает boost::throw_exception( invalid_result() )
1276 Возвращает * val_
```

<a id="sym-1635063"></a>

## boost::coroutines::pull_coroutine::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1279 · function

```
pointer_t boost::coroutines::pull_coroutine::iterator::operator ->() const
```

AST · строки 1279–1285

```
1281 Если ( ! val_)
1282   Вызывает boost::throw_exception( invalid_result() )
1284 Возвращает val_
```

<a id="sym-1635064"></a>

## boost::coroutines::pull_coroutine::const_iterator::fetch_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1294 · function

```
void boost::coroutines::pull_coroutine::const_iterator::fetch_()
```

AST · строки 1294–1305

```
1296 Вызывает BOOST_ASSERT( c_)
1298 Если ( ! ( * c_) )
1300   Записывает в c_ значение 0
1301   Записывает в val_ значение 0
1302   Завершает вызов без значения
1304 Записывает в val_ значение c_->impl_->get_pointer()
```

<a id="sym-1635065"></a>

## boost::coroutines::pull_coroutine::const_iterator::increment_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1307 · function

```
void boost::coroutines::pull_coroutine::const_iterator::increment_()
```

AST · строки 1307–1314

```
1309 Вызывает BOOST_ASSERT( c_)
1310 Вызывает BOOST_ASSERT( * c_)
1312 Вызывает ( * c_)()
1313 Вызывает fetch_()
```

<a id="sym-1635066"></a>

## boost::coroutines::pull_coroutine::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1326 · function

```
boost::coroutines::pull_coroutine::const_iterator::const_iterator()
```

AST · строки 1326–1328

```
1326 Инициализирует — : c_( 0), val_( 0)
1328 Пустое тело функции.
```

<a id="sym-1635067"></a>

## boost::coroutines::pull_coroutine::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1330 · function

```
boost::coroutines::pull_coroutine::const_iterator::const_iterator(pull_coroutine<R &> const * c)
```

AST · строки 1330–1333

```
1330 Инициализирует — : c_( const_cast< pull_coroutine< R & > * >( c) ), val_( 0)
1333 Вызывает fetch_()
```

<a id="sym-1635068"></a>

## boost::coroutines::pull_coroutine::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1335 · function

```
boost::coroutines::pull_coroutine::const_iterator::const_iterator(const_iterator const & other)
```

AST · строки 1335–1337

```
1335 Инициализирует — : c_( other.c_), val_( other.val_)
1337 Пустое тело функции.
```

<a id="sym-1635069"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1339 · function

```
const_iterator & boost::coroutines::pull_coroutine::const_iterator::operator =(const_iterator const & other)
```

Границы Ctags · строки 1339–1345

```
1341 Если ( this == & other)
1341   Возвращает * this
1342 Записывает в c_ значение other.c_
1343 Записывает в val_ значение other.val_
1344 Возвращает * this
```

<a id="sym-1635070"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1347 · function

```
bool boost::coroutines::pull_coroutine::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 1347–1348

```
1348 Возвращает other.c_ == c_ && other.val_ == val_
```

<a id="sym-1635071"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1350 · function

```
bool boost::coroutines::pull_coroutine::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 1350–1351

```
1351 Возвращает other.c_ != c_ || other.val_ != val_
```

<a id="sym-1635072"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1353 · function

```
const_iterator & boost::coroutines::pull_coroutine::const_iterator::operator ++()
```

Границы Ctags · строки 1353–1357

```
1355 Вызывает increment_()
1356 Возвращает * this
```

<a id="sym-1635073"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1359 · prototype

```
const_iterator boost::coroutines::pull_coroutine::const_iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635074"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1361 · function

```
reference_t boost::coroutines::pull_coroutine::const_iterator::operator *() const
```

AST · строки 1361–1367

```
1363 Если ( ! val_)
1364   Вызывает boost::throw_exception( invalid_result() )
1366 Возвращает * val_
```

<a id="sym-1635075"></a>

## boost::coroutines::pull_coroutine::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1369 · function

```
pointer_t boost::coroutines::pull_coroutine::const_iterator::operator ->() const
```

AST · строки 1369–1375

```
1371 Если ( ! val_)
1372   Вызывает boost::throw_exception( invalid_result() )
1374 Возвращает val_
```

<a id="sym-1635076"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1399 · function

```
pull_coroutine boost::coroutines::pull_coroutine::pull_coroutine(detail::synthesized_t::flag_t,impl_type & impl)
```

AST · строки 1399–1401

```
1399 Инициализирует — : impl_( & impl)
1401 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635077"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1404 · function

```
boost::coroutines::pull_coroutine::pull_coroutine()
```

Границы Ctags · строки 1404–1406

```
1406 Пустое тело функции.
```

<a id="sym-1635078"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1412 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(coroutine_fn fn,attributes const & attrs=attributes ())
```

AST · строки 1412–1436

```
1413 Инициализирует — : impl_( 0)
1417 Объявляет — stack_context stack_ctx;
1418 Объявляет — stack_allocator stack_alloc;
1420 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1421 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1423 Операция — typedef detail::pull_coroutine_object< push_coroutine< void >, void, coroutine_fn, stack_allocator > object_t;
1427 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1428 Вызывает BOOST_ASSERT( 0 != size)
1429 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1430 Вызывает BOOST_ASSERT( 0 != sp)
1432 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1434 Вызывает BOOST_ASSERT( impl_)
1435 Вызывает impl_->pull()
```

<a id="sym-1635079"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1439 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 1439–1463

```
1441 Инициализирует — : impl_( 0)
1445 Объявляет — stack_context stack_ctx;
1447 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1448 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1450 Операция — typedef detail::pull_coroutine_object< push_coroutine< void >, void, coroutine_fn, StackAllocator > object_t;
1454 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1455 Вызывает BOOST_ASSERT( 0 != size)
1456 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1457 Вызывает BOOST_ASSERT( 0 != sp)
1459 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1461 Вызывает BOOST_ASSERT( impl_)
1462 Вызывает impl_->pull()
```

<a id="sym-1635080"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1466 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes ())
```

AST · строки 1466–1490

```
1467 Инициализирует — : impl_( 0)
1471 Объявляет — stack_context stack_ctx;
1472 Объявляет — stack_allocator stack_alloc;
1474 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1475 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1477 Операция — typedef detail::pull_coroutine_object< push_coroutine< void >, void, Fn, stack_allocator > object_t;
1481 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1482 Вызывает BOOST_ASSERT( 0 != size)
1483 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1484 Вызывает BOOST_ASSERT( 0 != sp)
1486 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1488 Вызывает BOOST_ASSERT( impl_)
1489 Вызывает impl_->pull()
```

<a id="sym-1635081"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1493 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 1493–1517

```
1495 Инициализирует — : impl_( 0)
1499 Объявляет — stack_context stack_ctx;
1501 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1502 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1504 Операция — typedef detail::pull_coroutine_object< push_coroutine< void >, void, Fn, StackAllocator > object_t;
1508 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1509 Вызывает BOOST_ASSERT( 0 != size)
1510 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1511 Вызывает BOOST_ASSERT( 0 != sp)
1513 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1515 Вызывает BOOST_ASSERT( impl_)
1516 Вызывает impl_->pull()
```

<a id="sym-1635082"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1520 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(Fn fn,attributes const & attrs=attributes ())
```

AST · строки 1520–1544

```
1521 Инициализирует — : impl_( 0)
1525 Объявляет — stack_context stack_ctx;
1526 Объявляет — stack_allocator stack_alloc;
1528 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1529 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1531 Операция — typedef detail::pull_coroutine_object< push_coroutine< void >, void, Fn, stack_allocator > object_t;
1535 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1536 Вызывает BOOST_ASSERT( 0 != size)
1537 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1538 Вызывает BOOST_ASSERT( 0 != sp)
1540 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1542 Вызывает BOOST_ASSERT( impl_)
1543 Вызывает impl_->pull()
```

<a id="sym-1635083"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1547 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 1547–1571

```
1549 Инициализирует — : impl_( 0)
1553 Объявляет — stack_context stack_ctx;
1555 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1556 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1558 Операция — typedef detail::pull_coroutine_object< push_coroutine< void >, void, Fn, StackAllocator > object_t;
1562 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1563 Вызывает BOOST_ASSERT( 0 != size)
1564 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1565 Вызывает BOOST_ASSERT( 0 != sp)
1567 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1569 Вызывает BOOST_ASSERT( impl_)
1570 Вызывает impl_->pull()
```

<a id="sym-1635084"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1574 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes ())
```

AST · строки 1574–1598

```
1575 Инициализирует — : impl_( 0)
1579 Объявляет — stack_context stack_ctx;
1580 Объявляет — stack_allocator stack_alloc;
1582 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1583 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1585 Операция — typedef detail::pull_coroutine_object< push_coroutine< void >, void, Fn, stack_allocator > object_t;
1589 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1590 Вызывает BOOST_ASSERT( 0 != size)
1591 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1592 Вызывает BOOST_ASSERT( 0 != sp)
1594 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1596 Вызывает BOOST_ASSERT( impl_)
1597 Вызывает impl_->pull()
```

<a id="sym-1635085"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1601 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 1601–1625

```
1603 Инициализирует — : impl_( 0)
1607 Объявляет — stack_context stack_ctx;
1609 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1610 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1612 Операция — typedef detail::pull_coroutine_object< push_coroutine< void >, void, Fn, StackAllocator > object_t;
1616 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1617 Вызывает BOOST_ASSERT( 0 != size)
1618 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1619 Вызывает BOOST_ASSERT( 0 != sp)
1621 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1623 Вызывает BOOST_ASSERT( impl_)
1624 Вызывает impl_->pull()
```

<a id="sym-1635086"></a>

## boost::coroutines::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1628 · function

```
boost::coroutines::pull_coroutine::~pull_coroutine()
```

AST · строки 1628–1635

```
1630 Если ( 0 != impl_)
1632   Вызывает impl_->destroy()
1633   Записывает в impl_ значение 0
```

<a id="sym-1635087"></a>

## boost::coroutines::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1637 · function

```
boost::coroutines::pull_coroutine::pull_coroutine(BOOST_RV_REF (pull_coroutine)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1637–1639

```
1639 Вызывает swap( other)
```

<a id="sym-1635088"></a>

## boost::coroutines::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1641 · function

```
pull_coroutine & boost::coroutines::pull_coroutine::operator =(BOOST_RV_REF (pull_coroutine)other)
```

Границы Ctags · строки 1641–1646

```
1643 Объявляет — pull_coroutine tmp( boost::move( other) );
1644 Вызывает swap( tmp)
1645 Возвращает * this
```

<a id="sym-1635089"></a>

## boost::coroutines::pull_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1648 · prototype

```
boost::coroutines::pull_coroutine::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635090"></a>

## boost::coroutines::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1650 · function

```
bool boost::coroutines::pull_coroutine::operator !() const
```

AST · строки 1650–1651

```
1651 Возвращает 0 == impl_ || impl_->is_complete()
```

<a id="sym-1635091"></a>

## boost::coroutines::pull_coroutine::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1653 · function

```
void boost::coroutines::pull_coroutine::swap(pull_coroutine & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 1653–1654

```
1654 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1635092"></a>

## boost::coroutines::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1656 · function

```
pull_coroutine & boost::coroutines::pull_coroutine::operator ()()
```

Границы Ctags · строки 1656–1662

```
1658 Вызывает BOOST_ASSERT( * this)
1660 Вызывает impl_->pull()
1661 Возвращает * this
```

<a id="sym-1635093"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1671 · function

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
#ifdef BOOST_MSVC
```

AST · строки 1671–1694

```
1672 Инициализирует — : impl_( 0)
1676 Объявляет — stack_context stack_ctx;
1677 Объявляет — stack_allocator stack_alloc;
1679 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1680 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1682 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg >, Arg, coroutine_fn, stack_allocator > object_t;
1686 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1687 Вызывает BOOST_ASSERT( 0 != size)
1688 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1689 Вызывает BOOST_ASSERT( 0 != sp)
1691 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1693 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635094"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1698 · function

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
#ifdef BOOST_MSVC
```

AST · строки 1698–1721

```
1700 Инициализирует — : impl_( 0)
1704 Объявляет — stack_context stack_ctx;
1706 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1707 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1709 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg >, Arg, coroutine_fn, StackAllocator > object_t;
1713 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1714 Вызывает BOOST_ASSERT( 0 != size)
1715 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1716 Вызывает BOOST_ASSERT( 0 != sp)
1718 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1720 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635095"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1724 · function

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
#ifdef BOOST_MSVC
```

AST · строки 1724–1747

```
1725 Инициализирует — : impl_( 0)
1729 Объявляет — stack_context stack_ctx;
1730 Объявляет — stack_allocator stack_alloc;
1732 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1733 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1735 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg & >, Arg &, coroutine_fn, stack_allocator > object_t;
1739 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1740 Вызывает BOOST_ASSERT( 0 != size)
1741 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1742 Вызывает BOOST_ASSERT( 0 != sp)
1744 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1746 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635096"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1751 · function

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
#ifdef BOOST_MSVC
```

AST · строки 1751–1774

```
1753 Инициализирует — : impl_( 0)
1757 Объявляет — stack_context stack_ctx;
1759 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1760 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1762 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg & >, Arg &, coroutine_fn, StackAllocator > object_t;
1766 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1767 Вызывает BOOST_ASSERT( 0 != size)
1768 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1769 Вызывает BOOST_ASSERT( 0 != sp)
1771 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1773 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635097"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1776 · function

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
#ifdef BOOST_MSVC
```

AST · строки 1776–1799

```
1777 Инициализирует — : impl_( 0)
1781 Объявляет — stack_context stack_ctx;
1782 Объявляет — stack_allocator stack_alloc;
1784 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1785 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1787 Операция — typedef detail::push_coroutine_object< pull_coroutine< void >, void, coroutine_fn, stack_allocator > object_t;
1791 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1792 Вызывает BOOST_ASSERT( 0 != size)
1793 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1794 Вызывает BOOST_ASSERT( 0 != sp)
1796 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1798 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635098"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1802 · function

```
boost::coroutines::push_coroutine::push_coroutine(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
#ifdef BOOST_MSVC
```

AST · строки 1802–1825

```
1804 Инициализирует — : impl_( 0)
1808 Объявляет — stack_context stack_ctx;
1810 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1811 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1813 Операция — typedef detail::push_coroutine_object< pull_coroutine< void >, void, coroutine_fn, StackAllocator > object_t;
1817 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1818 Вызывает BOOST_ASSERT( 0 != size)
1819 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1820 Вызывает BOOST_ASSERT( 0 != sp)
1822 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1824 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635099"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1829 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
```

AST · строки 1829–1852

```
1830 Инициализирует — : impl_( 0)
1834 Объявляет — stack_context stack_ctx;
1835 Объявляет — stack_allocator stack_alloc;
1837 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1838 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1840 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg >, Arg, Fn, stack_allocator > object_t;
1844 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1845 Вызывает BOOST_ASSERT( 0 != size)
1846 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1847 Вызывает BOOST_ASSERT( 0 != sp)
1849 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1851 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635100"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1856 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
```

AST · строки 1856–1879

```
1858 Инициализирует — : impl_( 0)
1862 Объявляет — stack_context stack_ctx;
1864 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1865 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1867 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg >, Arg, Fn, StackAllocator > object_t;
1871 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1872 Вызывает BOOST_ASSERT( 0 != size)
1873 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1874 Вызывает BOOST_ASSERT( 0 != sp)
1876 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1878 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635101"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1883 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
```

AST · строки 1883–1906

```
1884 Инициализирует — : impl_( 0)
1888 Объявляет — stack_context stack_ctx;
1889 Объявляет — stack_allocator stack_alloc;
1891 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1892 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1894 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg & >, Arg &, Fn, stack_allocator > object_t;
1898 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1899 Вызывает BOOST_ASSERT( 0 != size)
1900 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1901 Вызывает BOOST_ASSERT( 0 != sp)
1903 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1905 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635102"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1910 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
```

AST · строки 1910–1933

```
1912 Инициализирует — : impl_( 0)
1916 Объявляет — stack_context stack_ctx;
1918 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1919 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1921 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg & >, Arg &, Fn, StackAllocator > object_t;
1925 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1926 Вызывает BOOST_ASSERT( 0 != size)
1927 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1928 Вызывает BOOST_ASSERT( 0 != sp)
1930 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1932 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635103"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1936 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
```

AST · строки 1936–1959

```
1937 Инициализирует — : impl_( 0)
1941 Объявляет — stack_context stack_ctx;
1942 Объявляет — stack_allocator stack_alloc;
1944 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1945 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1947 Операция — typedef detail::push_coroutine_object< pull_coroutine< void >, void, Fn, stack_allocator > object_t;
1951 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1952 Вызывает BOOST_ASSERT( 0 != size)
1953 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1954 Вызывает BOOST_ASSERT( 0 != sp)
1956 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1958 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635104"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1962 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES
```

AST · строки 1962–1985

```
1964 Инициализирует — : impl_( 0)
1968 Объявляет — stack_context stack_ctx;
1970 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1971 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
1973 Операция — typedef detail::push_coroutine_object< pull_coroutine< void >, void, Fn, StackAllocator > object_t;
1977 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
1978 Вызывает BOOST_ASSERT( 0 != size)
1979 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
1980 Вызывает BOOST_ASSERT( 0 != sp)
1982 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
1984 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635105"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 1989 · function

```
boost::coroutines::push_coroutine::push_coroutine(Fn fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 1989–2012

```
1990 Инициализирует — : impl_( 0)
1994 Объявляет — stack_context stack_ctx;
1995 Объявляет — stack_allocator stack_alloc;
1997 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
1998 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2000 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg >, Arg, Fn, stack_allocator > object_t;
2004 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2005 Вызывает BOOST_ASSERT( 0 != size)
2006 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2007 Вызывает BOOST_ASSERT( 0 != sp)
2009 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2011 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635106"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2016 · function

```
boost::coroutines::push_coroutine::push_coroutine(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2016–2039

```
2018 Инициализирует — : impl_( 0)
2022 Объявляет — stack_context stack_ctx;
2024 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2025 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2027 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg >, Arg, Fn, StackAllocator > object_t;
2031 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2032 Вызывает BOOST_ASSERT( 0 != size)
2033 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2034 Вызывает BOOST_ASSERT( 0 != sp)
2036 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2038 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635107"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2043 · function

```
boost::coroutines::push_coroutine::push_coroutine(Fn fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2043–2066

```
2044 Инициализирует — : impl_( 0)
2048 Объявляет — stack_context stack_ctx;
2049 Объявляет — stack_allocator stack_alloc;
2051 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2052 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2054 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg & >, Arg &, Fn, stack_allocator > object_t;
2058 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2059 Вызывает BOOST_ASSERT( 0 != size)
2060 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2061 Вызывает BOOST_ASSERT( 0 != sp)
2063 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2065 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635108"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2070 · function

```
boost::coroutines::push_coroutine::push_coroutine(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2070–2093

```
2072 Инициализирует — : impl_( 0)
2076 Объявляет — stack_context stack_ctx;
2078 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2079 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2081 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg & >, Arg &, Fn, StackAllocator > object_t;
2085 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2086 Вызывает BOOST_ASSERT( 0 != size)
2087 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2088 Вызывает BOOST_ASSERT( 0 != sp)
2090 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2092 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635109"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2096 · function

```
boost::coroutines::push_coroutine::push_coroutine(Fn fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2096–2119

```
2097 Инициализирует — : impl_( 0)
2101 Объявляет — stack_context stack_ctx;
2102 Объявляет — stack_allocator stack_alloc;
2104 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2105 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2107 Операция — typedef detail::push_coroutine_object< pull_coroutine< void >, void, Fn, stack_allocator > object_t;
2111 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2112 Вызывает BOOST_ASSERT( 0 != size)
2113 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2114 Вызывает BOOST_ASSERT( 0 != sp)
2116 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2118 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635110"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2122 · function

```
boost::coroutines::push_coroutine::push_coroutine(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2122–2145

```
2124 Инициализирует — : impl_( 0)
2128 Объявляет — stack_context stack_ctx;
2130 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2131 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2133 Операция — typedef detail::push_coroutine_object< pull_coroutine< void >, void, Fn, StackAllocator > object_t;
2137 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2138 Вызывает BOOST_ASSERT( 0 != size)
2139 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2140 Вызывает BOOST_ASSERT( 0 != sp)
2142 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2144 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635111"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2149 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2149–2172

```
2150 Инициализирует — : impl_( 0)
2154 Объявляет — stack_context stack_ctx;
2155 Объявляет — stack_allocator stack_alloc;
2157 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2158 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2160 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg >, Arg, Fn, stack_allocator > object_t;
2164 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2165 Вызывает BOOST_ASSERT( 0 != size)
2166 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2167 Вызывает BOOST_ASSERT( 0 != sp)
2169 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2171 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635112"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2176 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2176–2199

```
2178 Инициализирует — : impl_( 0)
2182 Объявляет — stack_context stack_ctx;
2184 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2185 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2187 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg >, Arg, Fn, StackAllocator > object_t;
2191 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2192 Вызывает BOOST_ASSERT( 0 != size)
2193 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2194 Вызывает BOOST_ASSERT( 0 != sp)
2196 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2198 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635113"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2203 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2203–2226

```
2204 Инициализирует — : impl_( 0)
2208 Объявляет — stack_context stack_ctx;
2209 Объявляет — stack_allocator stack_alloc;
2211 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2212 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2214 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg & >, Arg &, Fn, stack_allocator > object_t;
2218 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2219 Вызывает BOOST_ASSERT( 0 != size)
2220 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2221 Вызывает BOOST_ASSERT( 0 != sp)
2223 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2225 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635114"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2230 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2230–2253

```
2232 Инициализирует — : impl_( 0)
2236 Объявляет — stack_context stack_ctx;
2238 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2239 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2241 Операция — typedef detail::push_coroutine_object< pull_coroutine< Arg & >, Arg &, Fn, StackAllocator > object_t;
2245 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2246 Вызывает BOOST_ASSERT( 0 != size)
2247 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2248 Вызывает BOOST_ASSERT( 0 != sp)
2250 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2252 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635115"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2256 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2256–2279

```
2257 Инициализирует — : impl_( 0)
2261 Объявляет — stack_context stack_ctx;
2262 Объявляет — stack_allocator stack_alloc;
2264 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2265 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2267 Операция — typedef detail::push_coroutine_object< pull_coroutine< void >, void, Fn, stack_allocator > object_t;
2271 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2272 Вызывает BOOST_ASSERT( 0 != size)
2273 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2274 Вызывает BOOST_ASSERT( 0 != sp)
2276 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2278 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635116"></a>

## boost::coroutines::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2282 · function

```
boost::coroutines::push_coroutine::push_coroutine(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES_ASYMMETRIC_COROUTINE_H
#ifndef BOOST_NO_CXX11_RVALUE_REFERENCES → #else
```

AST · строки 2282–2305

```
2284 Инициализирует — : impl_( 0)
2288 Объявляет — stack_context stack_ctx;
2290 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
2291 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
2293 Операция — typedef detail::push_coroutine_object< pull_coroutine< void >, void, Fn, StackAllocator > object_t;
2297 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
2298 Вызывает BOOST_ASSERT( 0 != size)
2299 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
2300 Вызывает BOOST_ASSERT( 0 != sp)
2302 Записывает в impl_ значение new ( sp) object_t( fn, attrs, detail::preallocated( sp, size, stack_ctx), stack_alloc)
2304 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635117"></a>

## boost::coroutines::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2309 · function

```
void boost::coroutines::swap(pull_coroutine<R> & l,pull_coroutine<R> & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 2309–2310

```
2310 Вызывает l.swap( r)
```

<a id="sym-1635118"></a>

## boost::coroutines::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2313 · function

```
void boost::coroutines::swap(push_coroutine<Arg> & l,push_coroutine<Arg> & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 2313–2314

```
2314 Вызывает l.swap( r)
```

<a id="sym-1635119"></a>

## boost::coroutines::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2318 · function

```
pull_coroutine<R>::iterator boost::coroutines::range_begin(pull_coroutine<R> & c)
```

AST с фрагментами · строки 2318–2319

```
2319 Возвращает typename pull_coroutine< R >::iterator( & c)
```

<a id="sym-1635120"></a>

## boost::coroutines::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2323 · function

```
pull_coroutine<R>::const_iterator boost::coroutines::range_begin(pull_coroutine<R> const & c)
```

AST с фрагментами · строки 2323–2324

```
2324 Возвращает typename pull_coroutine< R >::const_iterator( & c)
```

<a id="sym-1635121"></a>

## boost::coroutines::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2328 · function

```
pull_coroutine<R>::iterator boost::coroutines::range_end(pull_coroutine<R> &)
```

AST с фрагментами · строки 2328–2329

```
2329 Возвращает typename pull_coroutine< R >::iterator()
```

<a id="sym-1635122"></a>

## boost::coroutines::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2333 · function

```
pull_coroutine<R>::const_iterator boost::coroutines::range_end(pull_coroutine<R> const &)
```

AST с фрагментами · строки 2333–2334

```
2334 Возвращает typename pull_coroutine< R >::const_iterator()
```

<a id="sym-1635123"></a>

## boost::coroutines::range_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2338 · function

```
push_coroutine<Arg>::iterator boost::coroutines::range_begin(push_coroutine<Arg> & c)
```

AST с фрагментами · строки 2338–2339

```
2339 Возвращает typename push_coroutine< Arg >::iterator( & c)
```

<a id="sym-1635124"></a>

## boost::coroutines::range_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2343 · function

```
push_coroutine<Arg>::iterator boost::coroutines::range_end(push_coroutine<Arg> &)
```

AST с фрагментами · строки 2343–2344

```
2344 Возвращает typename push_coroutine< Arg >::iterator()
```

<a id="sym-1635125"></a>

## boost::coroutines::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2363 · function

```
pull_coroutine<R>::iterator boost::coroutines::begin(pull_coroutine<R> & c)
```

Возвращает результат coroutines::range_begin с аргументами  c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2363–2364

```
2364 Возвращает coroutines::range_begin( c)
```

<a id="sym-1635126"></a>

## boost::coroutines::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2368 · function

```
pull_coroutine<R>::const_iterator boost::coroutines::begin(pull_coroutine<R> const & c)
```

Возвращает результат coroutines::range_begin с аргументами  c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2368–2369

```
2369 Возвращает coroutines::range_begin( c)
```

<a id="sym-1635127"></a>

## boost::coroutines::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2373 · function

```
pull_coroutine<R>::iterator boost::coroutines::end(pull_coroutine<R> & c)
```

Возвращает результат coroutines::range_end с аргументами  c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2373–2374

```
2374 Возвращает coroutines::range_end( c)
```

<a id="sym-1635128"></a>

## boost::coroutines::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2378 · function

```
pull_coroutine<R>::const_iterator boost::coroutines::end(pull_coroutine<R> const & c)
```

Возвращает результат coroutines::range_end с аргументами  c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2378–2379

```
2379 Возвращает coroutines::range_end( c)
```

<a id="sym-1635129"></a>

## boost::coroutines::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2383 · function

```
push_coroutine<R>::iterator boost::coroutines::begin(push_coroutine<R> & c)
```

Возвращает результат coroutines::range_begin с аргументами  c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2383–2384

```
2384 Возвращает coroutines::range_begin( c)
```

<a id="sym-1635130"></a>

## boost::coroutines::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/asymmetric_coroutine.hpp, строка 2388 · function

```
push_coroutine<R>::iterator boost::coroutines::end(push_coroutine<R> & c)
```

Возвращает результат coroutines::range_end с аргументами  c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2388–2389

```
2389 Возвращает coroutines::range_end( c)
```

<a id="sym-1635131"></a>

## boost::coroutines::attributes::attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/attributes.hpp, строка 29 · function

```
boost::coroutines::attributes::attributes()
```

Границы Ctags · строки 29–32

```
32 Пустое тело функции.
```

<a id="sym-1635132"></a>

## boost::coroutines::attributes::attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/attributes.hpp, строка 34 · function

```
boost::coroutines::attributes::attributes(std::size_t size_)
```

AST · строки 34–37

```
34 Инициализирует — : size( size_), do_unwind( stack_unwind)
37 Пустое тело функции.
```

<a id="sym-1635133"></a>

## boost::coroutines::attributes::attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/attributes.hpp, строка 39 · function

```
boost::coroutines::attributes::attributes(flag_unwind_t do_unwind_)
```

AST · строки 39–42

```
39 Инициализирует — : size( stack_allocator::traits_type::default_size() ), do_unwind( do_unwind_)
42 Пустое тело функции.
```

<a id="sym-1635134"></a>

## boost::coroutines::attributes::attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/attributes.hpp, строка 44 · function

```
boost::coroutines::attributes::attributes(std::size_t size_,flag_unwind_t do_unwind_)
```

AST · строки 44–49

```
46 Инициализирует — : size( size_), do_unwind( do_unwind_)
49 Пустое тело функции.
```

<a id="sym-1635135"></a>

## boost::coroutines::detail::coroutine_context::coroutine_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/coroutine_context.hpp, строка 50 · prototype

```
boost::coroutines::detail::coroutine_context::coroutine_context()
```

Комментарий исходника

```
default ctor represents the current execution-context
```

<a id="sym-1635136"></a>

## boost::coroutines::detail::coroutine_context::coroutine_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/coroutine_context.hpp, строка 55 · prototype

```
boost::coroutines::detail::coroutine_context::coroutine_context(ctx_fn fn,preallocated const & palloc)
```

Комментарий исходника

```
ctor creates a new execution-context running coroutine-fn `fn`
`ctx_` will be allocated on top of the stack managed by parameter
`stack_ctx`
```

<a id="sym-1635137"></a>

## boost::coroutines::detail::coroutine_context::coroutine_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/coroutine_context.hpp, строка 57 · prototype

```
boost::coroutines::detail::coroutine_context::coroutine_context(coroutine_context const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635138"></a>

## boost::coroutines::detail::coroutine_context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/coroutine_context.hpp, строка 59 · prototype

```
coroutine_context & boost::coroutines::detail::coroutine_context::operator =(coroutine_context const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635139"></a>

## boost::coroutines::detail::coroutine_context::jump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/coroutine_context.hpp, строка 61 · prototype

```
void * boost::coroutines::detail::coroutine_context::jump(coroutine_context &,void * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635140"></a>

## boost::coroutines::detail::coroutine_context::stack_ctx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/coroutine_context.hpp, строка 63 · function

```
stack_context & boost::coroutines::detail::coroutine_context::stack_ctx()
```

Границы Ctags · строки 63–64

```
64 Возвращает palloc_.sctx
```

<a id="sym-1635141"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 30 · function

```
boost::coroutines::detail::parameters::parameters()
```

AST · строки 30–32

```
30 Инициализирует — : data( 0), do_unwind( false), coro( 0)
32 Пустое тело функции.
```

<a id="sym-1635142"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 34 · function

```
boost::coroutines::detail::parameters::parameters(void * coro_)
```

AST · строки 34–36

```
34 Инициализирует — : data( 0), do_unwind( false), coro( coro_)
36 Вызывает BOOST_ASSERT( 0 != coro)
```

<a id="sym-1635143"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 38 · function

```
boost::coroutines::detail::parameters::parameters(Data * data_,void * coro_)
```

AST · строки 38–43

```
38 Инициализирует — : data( data_), do_unwind( false), coro( coro_)
41 Вызывает BOOST_ASSERT( 0 != data)
42 Вызывает BOOST_ASSERT( 0 != coro)
```

<a id="sym-1635144"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 45 · function

```
boost::coroutines::detail::parameters::parameters(unwind_t::flag_t)
```

AST · строки 45–47

```
45 Инициализирует — : data( 0), do_unwind( true)
47 Пустое тело функции.
```

<a id="sym-1635145"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 57 · function

```
boost::coroutines::detail::parameters::parameters()
```

AST · строки 57–59

```
57 Инициализирует — : data( 0), do_unwind( false), coro( 0)
59 Пустое тело функции.
```

<a id="sym-1635146"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 61 · function

```
boost::coroutines::detail::parameters::parameters(void * coro_)
```

AST · строки 61–63

```
61 Инициализирует — : data( 0), do_unwind( false), coro( coro_)
63 Вызывает BOOST_ASSERT( 0 != coro)
```

<a id="sym-1635147"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 65 · function

```
boost::coroutines::detail::parameters::parameters(Data * data_,void * coro_)
```

AST · строки 65–70

```
65 Инициализирует — : data( data_), do_unwind( false), coro( coro_)
68 Вызывает BOOST_ASSERT( 0 != data)
69 Вызывает BOOST_ASSERT( 0 != coro)
```

<a id="sym-1635148"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 72 · function

```
boost::coroutines::detail::parameters::parameters(unwind_t::flag_t)
```

AST · строки 72–74

```
72 Инициализирует — : data( 0), do_unwind( true), coro( 0)
74 Пустое тело функции.
```

<a id="sym-1635149"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 83 · function

```
boost::coroutines::detail::parameters::parameters()
```

AST · строки 83–85

```
83 Инициализирует — : do_unwind( false), coro(0)
85 Пустое тело функции.
```

<a id="sym-1635150"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 87 · function

```
boost::coroutines::detail::parameters::parameters(void * coro_)
```

AST · строки 87–89

```
87 Инициализирует — : do_unwind( false), coro( coro_)
89 Вызывает BOOST_ASSERT( 0 != coro)
```

<a id="sym-1635151"></a>

## boost::coroutines::detail::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/parameters.hpp, строка 91 · function

```
boost::coroutines::detail::parameters::parameters(unwind_t::flag_t)
```

AST · строки 91–93

```
91 Инициализирует — : do_unwind( true), coro( 0)
93 Пустое тело функции.
```

<a id="sym-1635152"></a>

## boost::coroutines::detail::preallocated::preallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/preallocated.hpp, строка 30 · function

```
boost::coroutines::detail::preallocated::preallocated()
```

Границы Ctags · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1635153"></a>

## boost::coroutines::detail::preallocated::preallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/preallocated.hpp, строка 34 · function

```
boost::coroutines::detail::preallocated::preallocated(void * sp_,std::size_t size_,stack_context sctx_)
```

AST · строки 34–36

```
34 Инициализирует — : sp( sp_), size( size_), sctx( sctx_)
35 Пустое тело функции.
```

<a id="sym-1635154"></a>

## boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 47 · function

```
boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 47–57

```
49 Инициализирует — : flags_( 0), except_(), caller_( caller), callee_( callee), result_( 0)
56 Если ( unwind)
56   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635155"></a>

## boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 59 · function

```
boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl(coroutine_context * caller,coroutine_context * callee,bool unwind,R * result)
```

AST · строки 59–70

```
62 Инициализирует — : flags_( 0), except_(), caller_( caller), callee_( callee), result_( result)
69 Если ( unwind)
69   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635156"></a>

## boost::coroutines::detail::pull_coroutine_impl::~pull_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 72 · function

```
boost::coroutines::detail::pull_coroutine_impl::~pull_coroutine_impl()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1635157"></a>

## boost::coroutines::detail::pull_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 74 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::force_unwind() const
```

AST · строки 74–75

```
75 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635158"></a>

## boost::coroutines::detail::pull_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 77 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::unwind_requested() const
```

AST · строки 77–78

```
78 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635159"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 80 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_started() const
```

AST · строки 80–81

```
81 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635160"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 83 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_running() const
```

AST · строки 83–84

```
84 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635161"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 86 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_complete() const
```

AST · строки 86–87

```
87 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635162"></a>

## boost::coroutines::detail::pull_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 89 · function

```
void boost::coroutines::detail::pull_coroutine_impl::unwind_stack()
```

AST · строки 89–102

```
91 Если ( is_started() && ! is_complete() && force_unwind() )
93   Обновляет flags_ операцией |= с flag_unwind_stack
94   Объявляет — param_type to( unwind_t::force_unwind);
95   Вызывает caller_->jump( * callee_, & to)
98   Обновляет flags_ операцией &= с ~flag_unwind_stack
100   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635163"></a>

## boost::coroutines::detail::pull_coroutine_impl::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 104 · function

```
void boost::coroutines::detail::pull_coroutine_impl::pull()
```

AST · строки 104–120

```
106 Вызывает BOOST_ASSERT( ! is_running() )
107 Вызывает BOOST_ASSERT( ! is_complete() )
109 Обновляет flags_ операцией |= с flag_running
110 Объявляет — param_type to( this);
111 Операция — param_type * from( static_cast< param_type * >( caller_->jump( * callee_, & to) ) )
116 Обновляет flags_ операцией &= с ~flag_running
117 Записывает в result_ значение from->data
118 Если ( from->do_unwind)
118   Выбрасывает исключение — throw forced_unwind();
119 Если ( except_)
119   Вызывает rethrow_exception( except_)
```

<a id="sym-1635164"></a>

## boost::coroutines::detail::pull_coroutine_impl::has_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 122 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::has_result() const
```

Результат определяет оператор != для левого операнда 0 и правого операнда result_.

AST · строки 122–123

```
123 Возвращает 0 != result_
```

<a id="sym-1635165"></a>

## boost::coroutines::detail::pull_coroutine_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 125 · function

```
R boost::coroutines::detail::pull_coroutine_impl::get() const
```

AST · строки 125–131

```
127 Если ( ! has_result() )
128   Вызывает boost::throw_exception( invalid_result() )
130 Возвращает * result_
```

<a id="sym-1635166"></a>

## boost::coroutines::detail::pull_coroutine_impl::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 133 · function

```
R * boost::coroutines::detail::pull_coroutine_impl::get_pointer() const
```

AST · строки 133–139

```
135 Если ( ! has_result() )
136   Вызывает boost::throw_exception( invalid_result() )
138 Возвращает result_
```

<a id="sym-1635167"></a>

## boost::coroutines::detail::pull_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 141 · prototype

```
void boost::coroutines::detail::pull_coroutine_impl::destroy()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635168"></a>

## boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 157 · function

```
boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 157–167

```
159 Инициализирует — : flags_( 0), except_(), caller_( caller), callee_( callee), result_( 0)
166 Если ( unwind)
166   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635169"></a>

## boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 169 · function

```
boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl(coroutine_context * caller,coroutine_context * callee,bool unwind,R * result)
```

AST · строки 169–180

```
172 Инициализирует — : flags_( 0), except_(), caller_( caller), callee_( callee), result_( result)
179 Если ( unwind)
179   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635170"></a>

## boost::coroutines::detail::pull_coroutine_impl::~pull_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 182 · function

```
boost::coroutines::detail::pull_coroutine_impl::~pull_coroutine_impl()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1635171"></a>

## boost::coroutines::detail::pull_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 184 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::force_unwind() const
```

AST · строки 184–185

```
185 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635172"></a>

## boost::coroutines::detail::pull_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 187 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::unwind_requested() const
```

AST · строки 187–188

```
188 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635173"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 190 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_started() const
```

AST · строки 190–191

```
191 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635174"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 193 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_running() const
```

AST · строки 193–194

```
194 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635175"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 196 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_complete() const
```

AST · строки 196–197

```
197 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635176"></a>

## boost::coroutines::detail::pull_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 199 · function

```
void boost::coroutines::detail::pull_coroutine_impl::unwind_stack()
```

AST · строки 199–212

```
201 Если ( is_started() && ! is_complete() && force_unwind() )
203   Обновляет flags_ операцией |= с flag_unwind_stack
204   Объявляет — param_type to( unwind_t::force_unwind);
205   Вызывает caller_->jump( * callee_, & to)
208   Обновляет flags_ операцией &= с ~flag_unwind_stack
210   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635177"></a>

## boost::coroutines::detail::pull_coroutine_impl::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 214 · function

```
void boost::coroutines::detail::pull_coroutine_impl::pull()
```

AST · строки 214–230

```
216 Вызывает BOOST_ASSERT( ! is_running() )
217 Вызывает BOOST_ASSERT( ! is_complete() )
219 Обновляет flags_ операцией |= с flag_running
220 Объявляет — param_type to( this);
221 Операция — param_type * from( static_cast< param_type * >( caller_->jump( * callee_, & to) ) )
226 Обновляет flags_ операцией &= с ~flag_running
227 Записывает в result_ значение from->data
228 Если ( from->do_unwind)
228   Выбрасывает исключение — throw forced_unwind();
229 Если ( except_)
229   Вызывает rethrow_exception( except_)
```

<a id="sym-1635178"></a>

## boost::coroutines::detail::pull_coroutine_impl::has_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 232 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::has_result() const
```

Результат определяет оператор != для левого операнда 0 и правого операнда result_.

AST · строки 232–233

```
233 Возвращает 0 != result_
```

<a id="sym-1635179"></a>

## boost::coroutines::detail::pull_coroutine_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 235 · function

```
R & boost::coroutines::detail::pull_coroutine_impl::get() const
```

Границы Ctags · строки 235–241

```
237 Если ( ! has_result() )
238   Вызывает boost::throw_exception( invalid_result() )
240 Возвращает * result_
```

<a id="sym-1635180"></a>

## boost::coroutines::detail::pull_coroutine_impl::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 243 · function

```
R * boost::coroutines::detail::pull_coroutine_impl::get_pointer() const
```

AST · строки 243–249

```
245 Если ( ! has_result() )
246   Вызывает boost::throw_exception( invalid_result() )
248 Возвращает result_
```

<a id="sym-1635181"></a>

## boost::coroutines::detail::pull_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 251 · prototype

```
void boost::coroutines::detail::pull_coroutine_impl::destroy()
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635182"></a>

## boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 266 · function

```
boost::coroutines::detail::pull_coroutine_impl::pull_coroutine_impl(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 266–275

```
268 Инициализирует — : flags_( 0), except_(), caller_( caller), callee_( callee)
274 Если ( unwind)
274   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635183"></a>

## boost::coroutines::detail::pull_coroutine_impl::~pull_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 277 · function

```
boost::coroutines::detail::pull_coroutine_impl::~pull_coroutine_impl()
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-1635184"></a>

## boost::coroutines::detail::pull_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 279 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::force_unwind() const
```

AST · строки 279–280

```
280 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635185"></a>

## boost::coroutines::detail::pull_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 282 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::unwind_requested() const
```

AST · строки 282–283

```
283 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635186"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 285 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_started() const
```

AST · строки 285–286

```
286 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635187"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 288 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_running() const
```

AST · строки 288–289

```
289 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635188"></a>

## boost::coroutines::detail::pull_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 291 · function

```
bool boost::coroutines::detail::pull_coroutine_impl::is_complete() const
```

AST · строки 291–292

```
292 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635189"></a>

## boost::coroutines::detail::pull_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 294 · function

```
void boost::coroutines::detail::pull_coroutine_impl::unwind_stack()
```

AST · строки 294–307

```
296 Если ( is_started() && ! is_complete() && force_unwind() )
298   Обновляет flags_ операцией |= с flag_unwind_stack
299   Объявляет — param_type to( unwind_t::force_unwind);
300   Вызывает caller_->jump( * callee_, & to)
303   Обновляет flags_ операцией &= с ~flag_unwind_stack
305   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635190"></a>

## boost::coroutines::detail::pull_coroutine_impl::pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 309 · function

```
void boost::coroutines::detail::pull_coroutine_impl::pull()
```

AST · строки 309–324

```
311 Вызывает BOOST_ASSERT( ! is_running() )
312 Вызывает BOOST_ASSERT( ! is_complete() )
314 Обновляет flags_ операцией |= с flag_running
315 Объявляет — param_type to( this);
316 Операция — param_type * from( static_cast< param_type * >( caller_->jump( * callee_, & to) ) )
321 Обновляет flags_ операцией &= с ~flag_running
322 Если ( from->do_unwind)
322   Выбрасывает исключение — throw forced_unwind();
323 Если ( except_)
323   Вызывает rethrow_exception( except_)
```

<a id="sym-1635191"></a>

## boost::coroutines::detail::pull_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_impl.hpp, строка 326 · prototype

```
void boost::coroutines::detail::pull_coroutine_impl::destroy()
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635192"></a>

## boost::coroutines::detail::pull_coroutine_context::pull_coroutine_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 46 · function

```
boost::coroutines::detail::pull_coroutine_context::pull_coroutine_context(preallocated const & palloc,Coro *)
```

AST · строки 46–49

```
46 Инициализирует — : caller(), callee( trampoline_pull< Coro >, palloc)
49 Пустое тело функции.
```

<a id="sym-1635193"></a>

## boost::coroutines::detail::pull_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 65 · function

```
void boost::coroutines::detail::pull_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 65–72

```
67 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
68 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
69 Вызывает obj->unwind_stack()
70 Вызывает obj->~obj_t()
71 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635194"></a>

## boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 76 · function

```
boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 76–86

```
78 Инициализирует — : ctx_t( palloc, this), base_t( & this->caller, & this->callee, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
86 Пустое тело функции.
```

<a id="sym-1635195"></a>

## boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 89 · function

```
boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 89–103

```
103 Пустое тело функции.
```

<a id="sym-1635196"></a>

## boost::coroutines::detail::pull_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 105 · function

```
void boost::coroutines::detail::pull_coroutine_object::run()
```

AST · строки 105–133

```
107 Вызывает BOOST_ASSERT( ! base_t::unwind_requested() )
109 Обновляет base_t::flags_ операцией |= с flag_started
110 Обновляет base_t::flags_ операцией |= с flag_running
113 Объявляет — typename PushCoro::synth_type b( & this->callee, & this->caller, false);
114 Объявляет — PushCoro push_coro( synthesized_t::syntesized, b);
115 Защищённый блок — try
116   Вызывает fn_( push_coro)
117   Обработчик исключения — catch ( forced_unwind const&)
119 Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
120   Вложенное определение — catch ( abi::__forced_unwind const&)
123 Вложенное определение — catch (...)
126 Обновляет base_t::flags_ операцией |= с flag_complete
127 Обновляет base_t::flags_ операцией &= с ~flag_running
128 Объявляет — typename base_t::param_type to;
129 Вызывает this->callee.jump( this->caller, & to)
132 Вызывает BOOST_ASSERT_MSG( false, "pull_coroutine is complete")
```

<a id="sym-1635197"></a>

## boost::coroutines::detail::pull_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 135 · function

```
void boost::coroutines::detail::pull_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 135–136

```
136 Вызывает deallocate_( this)
```

<a id="sym-1635198"></a>

## boost::coroutines::detail::pull_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 152 · function

```
void boost::coroutines::detail::pull_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 152–159

```
154 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
155 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
156 Вызывает obj->unwind_stack()
157 Вызывает obj->~obj_t()
158 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635199"></a>

## boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 163 · function

```
boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 163–173

```
165 Инициализирует — : ctx_t( palloc, this), base_t( & this->caller, & this->callee, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
173 Пустое тело функции.
```

<a id="sym-1635200"></a>

## boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 176 · function

```
boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 176–190

```
190 Пустое тело функции.
```

<a id="sym-1635201"></a>

## boost::coroutines::detail::pull_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 192 · function

```
void boost::coroutines::detail::pull_coroutine_object::run()
```

AST · строки 192–220

```
194 Вызывает BOOST_ASSERT( ! base_t::unwind_requested() )
196 Обновляет base_t::flags_ операцией |= с flag_started
197 Обновляет base_t::flags_ операцией |= с flag_running
200 Объявляет — typename PushCoro::synth_type b( & this->callee, & this->caller, false);
201 Объявляет — PushCoro push_coro( synthesized_t::syntesized, b);
202 Защищённый блок — try
203   Вызывает fn_( push_coro)
204   Обработчик исключения — catch ( forced_unwind const&)
206 Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
207   Вложенное определение — catch ( abi::__forced_unwind const&)
210 Вложенное определение — catch (...)
213 Обновляет base_t::flags_ операцией |= с flag_complete
214 Обновляет base_t::flags_ операцией &= с ~flag_running
215 Объявляет — typename base_t::param_type to;
216 Вызывает this->callee.jump( this->caller, & to)
219 Вызывает BOOST_ASSERT_MSG( false, "pull_coroutine is complete")
```

<a id="sym-1635202"></a>

## boost::coroutines::detail::pull_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 222 · function

```
void boost::coroutines::detail::pull_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 222–223

```
223 Вызывает deallocate_( this)
```

<a id="sym-1635203"></a>

## boost::coroutines::detail::pull_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 239 · function

```
void boost::coroutines::detail::pull_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 239–246

```
241 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
242 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
243 Вызывает obj->unwind_stack()
244 Вызывает obj->~obj_t()
245 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635204"></a>

## boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 250 · function

```
boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 250–260

```
252 Инициализирует — : ctx_t( palloc, this), base_t( & this->caller, & this->callee, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
260 Пустое тело функции.
```

<a id="sym-1635205"></a>

## boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 263 · function

```
boost::coroutines::detail::pull_coroutine_object::pull_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 263–277

```
277 Пустое тело функции.
```

<a id="sym-1635206"></a>

## boost::coroutines::detail::pull_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 279 · function

```
void boost::coroutines::detail::pull_coroutine_object::run()
```

AST · строки 279–307

```
281 Вызывает BOOST_ASSERT( ! base_t::unwind_requested() )
283 Обновляет base_t::flags_ операцией |= с flag_started
284 Обновляет base_t::flags_ операцией |= с flag_running
287 Объявляет — typename PushCoro::synth_type b( & this->callee, & this->caller, false);
288 Объявляет — PushCoro push_coro( synthesized_t::syntesized, b);
289 Защищённый блок — try
290   Вызывает fn_( push_coro)
291   Обработчик исключения — catch ( forced_unwind const&)
293 Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
294   Вложенное определение — catch ( abi::__forced_unwind const&)
297 Вложенное определение — catch (...)
300 Обновляет base_t::flags_ операцией |= с flag_complete
301 Обновляет base_t::flags_ операцией &= с ~flag_running
302 Объявляет — typename base_t::param_type to;
303 Вызывает this->callee.jump( this->caller, & to)
306 Вызывает BOOST_ASSERT_MSG( false, "pull_coroutine is complete")
```

<a id="sym-1635207"></a>

## boost::coroutines::detail::pull_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_object.hpp, строка 309 · function

```
void boost::coroutines::detail::pull_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 309–310

```
310 Вызывает deallocate_( this)
```

<a id="sym-1635208"></a>

## boost::coroutines::detail::pull_coroutine_synthesized::pull_coroutine_synthesized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_synthesized.hpp, строка 31 · function

```
boost::coroutines::detail::pull_coroutine_synthesized::pull_coroutine_synthesized(coroutine_context * caller,coroutine_context * callee,bool unwind,R * result)
```

AST · строки 31–36

```
34 Инициализирует — : impl_t( caller, callee, unwind, result)
36 Пустое тело функции.
```

<a id="sym-1635209"></a>

## boost::coroutines::detail::pull_coroutine_synthesized::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_synthesized.hpp, строка 38 · function

```
void boost::coroutines::detail::pull_coroutine_synthesized::destroy()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1635210"></a>

## boost::coroutines::detail::pull_coroutine_synthesized::pull_coroutine_synthesized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_synthesized.hpp, строка 48 · function

```
boost::coroutines::detail::pull_coroutine_synthesized::pull_coroutine_synthesized(coroutine_context * caller,coroutine_context * callee,bool unwind,R * result)
```

AST · строки 48–53

```
51 Инициализирует — : impl_t( caller, callee, unwind, result)
53 Пустое тело функции.
```

<a id="sym-1635211"></a>

## boost::coroutines::detail::pull_coroutine_synthesized::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_synthesized.hpp, строка 55 · function

```
void boost::coroutines::detail::pull_coroutine_synthesized::destroy()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1635212"></a>

## boost::coroutines::detail::pull_coroutine_synthesized::pull_coroutine_synthesized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_synthesized.hpp, строка 65 · function

```
boost::coroutines::detail::pull_coroutine_synthesized::pull_coroutine_synthesized(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 65–69

```
67 Инициализирует — : impl_t( caller, callee, unwind)
69 Пустое тело функции.
```

<a id="sym-1635213"></a>

## boost::coroutines::detail::pull_coroutine_synthesized::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/pull_coroutine_synthesized.hpp, строка 71 · function

```
void boost::coroutines::detail::pull_coroutine_synthesized::destroy()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1635214"></a>

## boost::coroutines::detail::push_coroutine_impl::push_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 46 · function

```
boost::coroutines::detail::push_coroutine_impl::push_coroutine_impl(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 46–55

```
48 Инициализирует — : flags_( 0), except_(), caller_( caller), callee_( callee)
54 Если ( unwind)
54   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635215"></a>

## boost::coroutines::detail::push_coroutine_impl::~push_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 57 · function

```
boost::coroutines::detail::push_coroutine_impl::~push_coroutine_impl()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1635216"></a>

## boost::coroutines::detail::push_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 59 · function

```
bool boost::coroutines::detail::push_coroutine_impl::force_unwind() const
```

AST · строки 59–60

```
60 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635217"></a>

## boost::coroutines::detail::push_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 62 · function

```
bool boost::coroutines::detail::push_coroutine_impl::unwind_requested() const
```

AST · строки 62–63

```
63 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635218"></a>

## boost::coroutines::detail::push_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 65 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_started() const
```

AST · строки 65–66

```
66 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635219"></a>

## boost::coroutines::detail::push_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 68 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_running() const
```

AST · строки 68–69

```
69 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635220"></a>

## boost::coroutines::detail::push_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 71 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_complete() const
```

AST · строки 71–72

```
72 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635221"></a>

## boost::coroutines::detail::push_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 74 · function

```
void boost::coroutines::detail::push_coroutine_impl::unwind_stack()
```

AST · строки 74–87

```
76 Если ( is_started() && ! is_complete() && force_unwind() )
78   Обновляет flags_ операцией |= с flag_unwind_stack
79   Объявляет — param_type to( unwind_t::force_unwind);
80   Вызывает caller_->jump( * callee_, & to)
83   Обновляет flags_ операцией &= с ~flag_unwind_stack
85   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635222"></a>

## boost::coroutines::detail::push_coroutine_impl::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 89 · function

```
void boost::coroutines::detail::push_coroutine_impl::push(Arg const & arg)
```

AST · строки 89–104

```
91 Вызывает BOOST_ASSERT( ! is_running() )
92 Вызывает BOOST_ASSERT( ! is_complete() )
94 Обновляет flags_ операцией |= с flag_running
95 Объявляет — param_type to( const_cast< Arg * >( & arg), this);
96 Операция — param_type * from( static_cast< param_type * >( caller_->jump( * callee_, & to) ) )
101 Обновляет flags_ операцией &= с ~flag_running
102 Если ( from->do_unwind)
102   Выбрасывает исключение — throw forced_unwind();
103 Если ( except_)
103   Вызывает rethrow_exception( except_)
```

<a id="sym-1635223"></a>

## boost::coroutines::detail::push_coroutine_impl::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 106 · function

```
void boost::coroutines::detail::push_coroutine_impl::push(BOOST_RV_REF (Arg)arg)
```

AST · строки 106–121

```
108 Вызывает BOOST_ASSERT( ! is_running() )
109 Вызывает BOOST_ASSERT( ! is_complete() )
111 Обновляет flags_ операцией |= с flag_running
112 Объявляет — param_type to( const_cast< Arg * >( & arg), this);
113 Операция — param_type * from( static_cast< param_type * >( caller_->jump( * callee_, & to) ) )
118 Обновляет flags_ операцией &= с ~flag_running
119 Если ( from->do_unwind)
119   Выбрасывает исключение — throw forced_unwind();
120 Если ( except_)
120   Вызывает rethrow_exception( except_)
```

<a id="sym-1635224"></a>

## boost::coroutines::detail::push_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 123 · prototype

```
void boost::coroutines::detail::push_coroutine_impl::destroy()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635225"></a>

## boost::coroutines::detail::push_coroutine_impl::push_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 138 · function

```
boost::coroutines::detail::push_coroutine_impl::push_coroutine_impl(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 138–147

```
140 Инициализирует — : flags_( 0), except_(), caller_( caller), callee_( callee)
146 Если ( unwind)
146   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635226"></a>

## boost::coroutines::detail::push_coroutine_impl::~push_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 149 · function

```
boost::coroutines::detail::push_coroutine_impl::~push_coroutine_impl()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1635227"></a>

## boost::coroutines::detail::push_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 151 · function

```
bool boost::coroutines::detail::push_coroutine_impl::force_unwind() const
```

AST · строки 151–152

```
152 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635228"></a>

## boost::coroutines::detail::push_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 154 · function

```
bool boost::coroutines::detail::push_coroutine_impl::unwind_requested() const
```

AST · строки 154–155

```
155 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635229"></a>

## boost::coroutines::detail::push_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 157 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_started() const
```

AST · строки 157–158

```
158 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635230"></a>

## boost::coroutines::detail::push_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 160 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_running() const
```

AST · строки 160–161

```
161 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635231"></a>

## boost::coroutines::detail::push_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 163 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_complete() const
```

AST · строки 163–164

```
164 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635232"></a>

## boost::coroutines::detail::push_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 166 · function

```
void boost::coroutines::detail::push_coroutine_impl::unwind_stack()
```

AST · строки 166–179

```
168 Если ( is_started() && ! is_complete() && force_unwind() )
170   Обновляет flags_ операцией |= с flag_unwind_stack
171   Объявляет — param_type to( unwind_t::force_unwind);
172   Вызывает caller_->jump( * callee_, & to)
175   Обновляет flags_ операцией &= с ~flag_unwind_stack
177   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635233"></a>

## boost::coroutines::detail::push_coroutine_impl::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 181 · function

```
void boost::coroutines::detail::push_coroutine_impl::push(Arg & arg)
```

AST · строки 181–196

```
183 Вызывает BOOST_ASSERT( ! is_running() )
184 Вызывает BOOST_ASSERT( ! is_complete() )
186 Обновляет flags_ операцией |= с flag_running
187 Объявляет — param_type to( & arg, this);
188 Операция — param_type * from( static_cast< param_type * >( caller_->jump( * callee_, & to) ) )
193 Обновляет flags_ операцией &= с ~flag_running
194 Если ( from->do_unwind)
194   Выбрасывает исключение — throw forced_unwind();
195 Если ( except_)
195   Вызывает rethrow_exception( except_)
```

<a id="sym-1635234"></a>

## boost::coroutines::detail::push_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 198 · prototype

```
void boost::coroutines::detail::push_coroutine_impl::destroy()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635235"></a>

## boost::coroutines::detail::push_coroutine_impl::push_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 213 · function

```
boost::coroutines::detail::push_coroutine_impl::push_coroutine_impl(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 213–222

```
215 Инициализирует — : flags_( 0), except_(), caller_( caller), callee_( callee)
221 Если ( unwind)
221   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635236"></a>

## boost::coroutines::detail::push_coroutine_impl::~push_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 224 · function

```
boost::coroutines::detail::push_coroutine_impl::~push_coroutine_impl()
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1635237"></a>

## boost::coroutines::detail::push_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 226 · function

```
bool boost::coroutines::detail::push_coroutine_impl::force_unwind() const
```

AST · строки 226–227

```
227 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635238"></a>

## boost::coroutines::detail::push_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 229 · function

```
bool boost::coroutines::detail::push_coroutine_impl::unwind_requested() const
```

AST · строки 229–230

```
230 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635239"></a>

## boost::coroutines::detail::push_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 232 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_started() const
```

AST · строки 232–233

```
233 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635240"></a>

## boost::coroutines::detail::push_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 235 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_running() const
```

AST · строки 235–236

```
236 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635241"></a>

## boost::coroutines::detail::push_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 238 · function

```
bool boost::coroutines::detail::push_coroutine_impl::is_complete() const
```

AST · строки 238–239

```
239 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635242"></a>

## boost::coroutines::detail::push_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 241 · function

```
void boost::coroutines::detail::push_coroutine_impl::unwind_stack()
```

AST · строки 241–254

```
243 Если ( is_started() && ! is_complete() && force_unwind() )
245   Обновляет flags_ операцией |= с flag_unwind_stack
246   Объявляет — param_type to( unwind_t::force_unwind);
247   Вызывает caller_->jump( * callee_, & to)
250   Обновляет flags_ операцией &= с ~flag_unwind_stack
252   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635243"></a>

## boost::coroutines::detail::push_coroutine_impl::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 256 · function

```
void boost::coroutines::detail::push_coroutine_impl::push()
```

AST · строки 256–271

```
258 Вызывает BOOST_ASSERT( ! is_running() )
259 Вызывает BOOST_ASSERT( ! is_complete() )
261 Обновляет flags_ операцией |= с flag_running
262 Объявляет — param_type to( this);
263 Операция — param_type * from( static_cast< param_type * >( caller_->jump( * callee_, & to) ) )
268 Обновляет flags_ операцией &= с ~flag_running
269 Если ( from->do_unwind)
269   Выбрасывает исключение — throw forced_unwind();
270 Если ( except_)
270   Вызывает rethrow_exception( except_)
```

<a id="sym-1635244"></a>

## boost::coroutines::detail::push_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_impl.hpp, строка 273 · prototype

```
void boost::coroutines::detail::push_coroutine_impl::destroy()
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635245"></a>

## boost::coroutines::detail::push_coroutine_context::push_coroutine_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 46 · function

```
boost::coroutines::detail::push_coroutine_context::push_coroutine_context(preallocated const & palloc,Coro *)
```

AST · строки 46–49

```
46 Инициализирует — : caller(), callee( trampoline_push< Coro >, palloc)
49 Пустое тело функции.
```

<a id="sym-1635246"></a>

## boost::coroutines::detail::push_coroutine_context_void::push_coroutine_context_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 58 · function

```
boost::coroutines::detail::push_coroutine_context_void::push_coroutine_context_void(preallocated const & palloc,Coro *)
```

AST · строки 58–61

```
58 Инициализирует — : caller(), callee( trampoline_push_void< Coro >, palloc)
61 Пустое тело функции.
```

<a id="sym-1635247"></a>

## boost::coroutines::detail::push_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 77 · function

```
void boost::coroutines::detail::push_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 77–84

```
79 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
80 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
81 Вызывает obj->unwind_stack()
82 Вызывает obj->~obj_t()
83 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635248"></a>

## boost::coroutines::detail::push_coroutine_object::push_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 88 · function

```
boost::coroutines::detail::push_coroutine_object::push_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 88–98

```
90 Инициализирует — : ctx_t( palloc, this), base_t( & this->caller, & this->callee, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
98 Пустое тело функции.
```

<a id="sym-1635249"></a>

## boost::coroutines::detail::push_coroutine_object::push_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 101 · function

```
boost::coroutines::detail::push_coroutine_object::push_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 101–115

```
115 Пустое тело функции.
```

<a id="sym-1635250"></a>

## boost::coroutines::detail::push_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 117 · function

```
void boost::coroutines::detail::push_coroutine_object::run(R * result)
```

AST · строки 117–145

```
119 Вызывает BOOST_ASSERT( ! base_t::unwind_requested() )
121 Обновляет base_t::flags_ операцией |= с flag_started
122 Обновляет base_t::flags_ операцией |= с flag_running
125 Объявляет — typename PullCoro::synth_type b( & this->callee, & this->caller, false, result);
126 Объявляет — PullCoro pull_coro( synthesized_t::syntesized, b);
127 Защищённый блок — try
128   Вызывает fn_( pull_coro)
129   Обработчик исключения — catch ( forced_unwind const&)
131 Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
132   Вложенное определение — catch ( abi::__forced_unwind const&)
135 Вложенное определение — catch (...)
138 Обновляет base_t::flags_ операцией |= с flag_complete
139 Обновляет base_t::flags_ операцией &= с ~flag_running
140 Объявляет — typename base_t::param_type to;
141 Вызывает this->callee.jump( this->caller, & to)
144 Вызывает BOOST_ASSERT_MSG( false, "pull_coroutine is complete")
```

<a id="sym-1635251"></a>

## boost::coroutines::detail::push_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 147 · function

```
void boost::coroutines::detail::push_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 147–148

```
148 Вызывает deallocate_( this)
```

<a id="sym-1635252"></a>

## boost::coroutines::detail::push_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 164 · function

```
void boost::coroutines::detail::push_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 164–171

```
166 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
167 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
168 Вызывает obj->unwind_stack()
169 Вызывает obj->~obj_t()
170 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635253"></a>

## boost::coroutines::detail::push_coroutine_object::push_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 175 · function

```
boost::coroutines::detail::push_coroutine_object::push_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 175–185

```
177 Инициализирует — : ctx_t( palloc, this), base_t( & this->caller, & this->callee, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
185 Пустое тело функции.
```

<a id="sym-1635254"></a>

## boost::coroutines::detail::push_coroutine_object::push_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 188 · function

```
boost::coroutines::detail::push_coroutine_object::push_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 188–202

```
202 Пустое тело функции.
```

<a id="sym-1635255"></a>

## boost::coroutines::detail::push_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 204 · function

```
void boost::coroutines::detail::push_coroutine_object::run(R * result)
```

AST · строки 204–232

```
206 Вызывает BOOST_ASSERT( ! base_t::unwind_requested() )
208 Обновляет base_t::flags_ операцией |= с flag_started
209 Обновляет base_t::flags_ операцией |= с flag_running
212 Объявляет — typename PullCoro::synth_type b( & this->callee, & this->caller, false, result);
213 Объявляет — PullCoro push_coro( synthesized_t::syntesized, b);
214 Защищённый блок — try
215   Вызывает fn_( push_coro)
216   Обработчик исключения — catch ( forced_unwind const&)
218 Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
219   Вложенное определение — catch ( abi::__forced_unwind const&)
222 Вложенное определение — catch (...)
225 Обновляет base_t::flags_ операцией |= с flag_complete
226 Обновляет base_t::flags_ операцией &= с ~flag_running
227 Объявляет — typename base_t::param_type to;
228 Вызывает this->callee.jump( this->caller, & to)
231 Вызывает BOOST_ASSERT_MSG( false, "pull_coroutine is complete")
```

<a id="sym-1635256"></a>

## boost::coroutines::detail::push_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 234 · function

```
void boost::coroutines::detail::push_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 234–235

```
235 Вызывает deallocate_( this)
```

<a id="sym-1635257"></a>

## boost::coroutines::detail::push_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 251 · function

```
void boost::coroutines::detail::push_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 251–258

```
253 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
254 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
255 Вызывает obj->unwind_stack()
256 Вызывает obj->~obj_t()
257 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635258"></a>

## boost::coroutines::detail::push_coroutine_object::push_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 262 · function

```
boost::coroutines::detail::push_coroutine_object::push_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 262–272

```
264 Инициализирует — : ctx_t( palloc, this), base_t( & this->caller, & this->callee, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
272 Пустое тело функции.
```

<a id="sym-1635259"></a>

## boost::coroutines::detail::push_coroutine_object::push_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 275 · function

```
boost::coroutines::detail::push_coroutine_object::push_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 275–289

```
289 Пустое тело функции.
```

<a id="sym-1635260"></a>

## boost::coroutines::detail::push_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 291 · function

```
void boost::coroutines::detail::push_coroutine_object::run()
```

AST · строки 291–319

```
293 Вызывает BOOST_ASSERT( ! base_t::unwind_requested() )
295 Обновляет base_t::flags_ операцией |= с flag_started
296 Обновляет base_t::flags_ операцией |= с flag_running
299 Объявляет — typename PullCoro::synth_type b( & this->callee, & this->caller, false);
300 Объявляет — PullCoro push_coro( synthesized_t::syntesized, b);
301 Защищённый блок — try
302   Вызывает fn_( push_coro)
303   Обработчик исключения — catch ( forced_unwind const&)
305 Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
306   Вложенное определение — catch ( abi::__forced_unwind const&)
309 Вложенное определение — catch (...)
312 Обновляет base_t::flags_ операцией |= с flag_complete
313 Обновляет base_t::flags_ операцией &= с ~flag_running
314 Объявляет — typename base_t::param_type to;
315 Вызывает this->callee.jump( this->caller, & to)
318 Вызывает BOOST_ASSERT_MSG( false, "pull_coroutine is complete")
```

<a id="sym-1635261"></a>

## boost::coroutines::detail::push_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_object.hpp, строка 321 · function

```
void boost::coroutines::detail::push_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 321–322

```
322 Вызывает deallocate_( this)
```

<a id="sym-1635262"></a>

## boost::coroutines::detail::push_coroutine_synthesized::push_coroutine_synthesized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_synthesized.hpp, строка 31 · function

```
boost::coroutines::detail::push_coroutine_synthesized::push_coroutine_synthesized(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 31–35

```
33 Инициализирует — : impl_t( caller, callee, unwind)
35 Пустое тело функции.
```

<a id="sym-1635263"></a>

## boost::coroutines::detail::push_coroutine_synthesized::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_synthesized.hpp, строка 37 · function

```
void boost::coroutines::detail::push_coroutine_synthesized::destroy()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1635264"></a>

## boost::coroutines::detail::push_coroutine_synthesized::push_coroutine_synthesized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_synthesized.hpp, строка 47 · function

```
boost::coroutines::detail::push_coroutine_synthesized::push_coroutine_synthesized(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 47–51

```
49 Инициализирует — : impl_t( caller, callee, unwind)
51 Пустое тело функции.
```

<a id="sym-1635265"></a>

## boost::coroutines::detail::push_coroutine_synthesized::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_synthesized.hpp, строка 53 · function

```
void boost::coroutines::detail::push_coroutine_synthesized::destroy()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1635266"></a>

## boost::coroutines::detail::push_coroutine_synthesized::push_coroutine_synthesized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_synthesized.hpp, строка 63 · function

```
boost::coroutines::detail::push_coroutine_synthesized::push_coroutine_synthesized(coroutine_context * caller,coroutine_context * callee,bool unwind)
```

AST · строки 63–67

```
65 Инициализирует — : impl_t( caller, callee, unwind)
67 Пустое тело функции.
```

<a id="sym-1635267"></a>

## boost::coroutines::detail::push_coroutine_synthesized::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/push_coroutine_synthesized.hpp, строка 69 · function

```
void boost::coroutines::detail::push_coroutine_synthesized::destroy()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1635268"></a>

## boost::coroutines::detail::setup::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/setup.hpp, строка 40 · function

```
boost::coroutines::detail::setup::setup(Fn fn_,coroutine_context * caller_,coroutine_context * callee_,attributes const & attr_)
```

AST · строки 40–48

```
43 Инициализирует — : fn( boost::forward< Fn >( fn_) ), caller( caller_), callee( callee_), attr( attr_)
48 Пустое тело функции.
```

<a id="sym-1635269"></a>

## boost::coroutines::detail::setup::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/setup.hpp, строка 50 · function

```
boost::coroutines::detail::setup::setup(BOOST_RV_REF (Fn)fn_,coroutine_context * caller_,coroutine_context * callee_,attributes const & attr_,typename disable_if<is_same<typename decay<Fn>::type,setup>,dummy * >::type=0)
```

Границы Ctags · строки 50–66

```
66 Пустое тело функции.
```

<a id="sym-1635270"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 51 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call()
```

Границы Ctags · строки 51–53

```
53 Пустое тело функции.
```

<a id="sym-1635271"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 59 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(coroutine_fn fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 59–80

```
61 Инициализирует — : impl_( 0)
65 Объявляет — stack_context stack_ctx;
67 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
68 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
70 Операция — typedef symmetric_coroutine_object< Arg, coroutine_fn, stack_allocator > object_t;
72 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
73 Вызывает BOOST_ASSERT( 0 != size)
74 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
75 Вызывает BOOST_ASSERT( 0 != sp)
77 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
79 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635272"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 83 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 83–104

```
85 Инициализирует — : impl_( 0)
89 Объявляет — stack_context stack_ctx;
91 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
92 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
94 Операция — typedef symmetric_coroutine_object< Arg, coroutine_fn, StackAllocator > object_t;
96 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
97 Вызывает BOOST_ASSERT( 0 != size)
98 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
99 Вызывает BOOST_ASSERT( 0 != sp)
101 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
103 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635273"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 107 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 107–128

```
109 Инициализирует — : impl_( 0)
113 Объявляет — stack_context stack_ctx;
115 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
116 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
118 Операция — typedef symmetric_coroutine_object< Arg, Fn, stack_allocator > object_t;
120 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
121 Вызывает BOOST_ASSERT( 0 != size)
122 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
123 Вызывает BOOST_ASSERT( 0 != sp)
125 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
127 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635274"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 131 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 131–152

```
133 Инициализирует — : impl_( 0)
137 Объявляет — stack_context stack_ctx;
139 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
140 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
142 Операция — typedef symmetric_coroutine_object< Arg, Fn, StackAllocator > object_t;
144 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
145 Вызывает BOOST_ASSERT( 0 != size)
146 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
147 Вызывает BOOST_ASSERT( 0 != sp)
149 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
151 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635275"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 155 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(Fn fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 155–176

```
157 Инициализирует — : impl_( 0)
161 Объявляет — stack_context stack_ctx;
163 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
164 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
166 Операция — typedef symmetric_coroutine_object< Arg, Fn, stack_allocator > object_t;
168 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
169 Вызывает BOOST_ASSERT( 0 != size)
170 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
171 Вызывает BOOST_ASSERT( 0 != sp)
173 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
175 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635276"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 179 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 179–200

```
181 Инициализирует — : impl_( 0)
185 Объявляет — stack_context stack_ctx;
187 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
188 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
190 Операция — typedef symmetric_coroutine_object< Arg, Fn, StackAllocator > object_t;
192 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
193 Вызывает BOOST_ASSERT( 0 != size)
194 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
195 Вызывает BOOST_ASSERT( 0 != sp)
197 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
199 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635277"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 203 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 203–224

```
205 Инициализирует — : impl_( 0)
209 Объявляет — stack_context stack_ctx;
211 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
212 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
214 Операция — typedef symmetric_coroutine_object< Arg, Fn, stack_allocator > object_t;
216 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
217 Вызывает BOOST_ASSERT( 0 != size)
218 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
219 Вызывает BOOST_ASSERT( 0 != sp)
221 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
223 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635278"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 227 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 227–248

```
229 Инициализирует — : impl_( 0)
233 Объявляет — stack_context stack_ctx;
235 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
236 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
238 Операция — typedef symmetric_coroutine_object< Arg, Fn, StackAllocator > object_t;
240 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
241 Вызывает BOOST_ASSERT( 0 != size)
242 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
243 Вызывает BOOST_ASSERT( 0 != sp)
245 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
247 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635279"></a>

## boost::coroutines::detail::symmetric_coroutine_call::~symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 251 · function

```
boost::coroutines::detail::symmetric_coroutine_call::~symmetric_coroutine_call()
```

AST · строки 251–258

```
253 Если ( 0 != impl_)
255   Вызывает impl_->destroy()
256   Записывает в impl_ значение 0
```

<a id="sym-1635280"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 260 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (symmetric_coroutine_call)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 260–262

```
262 Вызывает swap( other)
```

<a id="sym-1635281"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 264 · function

```
symmetric_coroutine_call & boost::coroutines::detail::symmetric_coroutine_call::operator =(BOOST_RV_REF (symmetric_coroutine_call)other)
```

Границы Ctags · строки 264–269

```
266 Объявляет — symmetric_coroutine_call tmp( boost::move( other) );
267 Вызывает swap( tmp)
268 Возвращает * this
```

<a id="sym-1635282"></a>

## boost::coroutines::detail::symmetric_coroutine_call::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 271 · prototype

```
boost::coroutines::detail::symmetric_coroutine_call::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635283"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 273 · function

```
bool boost::coroutines::detail::symmetric_coroutine_call::operator !() const
```

AST · строки 273–274

```
274 Возвращает 0 == impl_ || impl_->is_complete() || impl_->is_running()
```

<a id="sym-1635284"></a>

## boost::coroutines::detail::symmetric_coroutine_call::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 276 · function

```
void boost::coroutines::detail::symmetric_coroutine_call::swap(symmetric_coroutine_call & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 276–277

```
277 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1635285"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 279 · function

```
symmetric_coroutine_call & boost::coroutines::detail::symmetric_coroutine_call::operator ()(Arg arg)
```

Границы Ctags · строки 279–285

```
281 Вызывает BOOST_ASSERT( * this)
283 Вызывает impl_->resume( arg)
284 Возвращает * this
```

<a id="sym-1635286"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 307 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call()
```

Границы Ctags · строки 307–309

```
309 Пустое тело функции.
```

<a id="sym-1635287"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 315 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(coroutine_fn fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 315–336

```
317 Инициализирует — : impl_( 0)
321 Объявляет — stack_context stack_ctx;
323 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
324 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
326 Операция — typedef symmetric_coroutine_object< Arg &, coroutine_fn, stack_allocator > object_t;
328 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
329 Вызывает BOOST_ASSERT( 0 != size)
330 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
331 Вызывает BOOST_ASSERT( 0 != sp)
333 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
335 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635288"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 339 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 339–360

```
341 Инициализирует — : impl_( 0)
345 Объявляет — stack_context stack_ctx;
347 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
348 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
350 Операция — typedef symmetric_coroutine_object< Arg &, coroutine_fn, StackAllocator > object_t;
352 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
353 Вызывает BOOST_ASSERT( 0 != size)
354 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
355 Вызывает BOOST_ASSERT( 0 != sp)
357 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
359 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635289"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 363 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 363–384

```
365 Инициализирует — : impl_( 0)
369 Объявляет — stack_context stack_ctx;
371 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
372 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
374 Операция — typedef symmetric_coroutine_object< Arg &, Fn, stack_allocator > object_t;
376 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
377 Вызывает BOOST_ASSERT( 0 != size)
378 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
379 Вызывает BOOST_ASSERT( 0 != sp)
381 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
383 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635290"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 387 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 387–408

```
389 Инициализирует — : impl_( 0)
393 Объявляет — stack_context stack_ctx;
395 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
396 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
398 Операция — typedef symmetric_coroutine_object< Arg &, Fn, StackAllocator > object_t;
400 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
401 Вызывает BOOST_ASSERT( 0 != size)
402 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
403 Вызывает BOOST_ASSERT( 0 != sp)
405 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
407 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635291"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 411 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(Fn fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 411–432

```
413 Инициализирует — : impl_( 0)
417 Объявляет — stack_context stack_ctx;
419 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
420 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
422 Операция — typedef symmetric_coroutine_object< Arg &, Fn, stack_allocator > object_t;
424 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
425 Вызывает BOOST_ASSERT( 0 != size)
426 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
427 Вызывает BOOST_ASSERT( 0 != sp)
429 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
431 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635292"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 435 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 435–456

```
437 Инициализирует — : impl_( 0)
441 Объявляет — stack_context stack_ctx;
443 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
444 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
446 Операция — typedef symmetric_coroutine_object< Arg &, Fn, StackAllocator > object_t;
448 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
449 Вызывает BOOST_ASSERT( 0 != size)
450 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
451 Вызывает BOOST_ASSERT( 0 != sp)
453 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
455 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635293"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 459 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 459–480

```
461 Инициализирует — : impl_( 0)
465 Объявляет — stack_context stack_ctx;
467 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
468 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
470 Операция — typedef symmetric_coroutine_object< Arg &, Fn, stack_allocator > object_t;
472 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
473 Вызывает BOOST_ASSERT( 0 != size)
474 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
475 Вызывает BOOST_ASSERT( 0 != sp)
477 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
479 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635294"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 483 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 483–504

```
485 Инициализирует — : impl_( 0)
489 Объявляет — stack_context stack_ctx;
491 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
492 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
494 Операция — typedef symmetric_coroutine_object< Arg &, Fn, StackAllocator > object_t;
496 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
497 Вызывает BOOST_ASSERT( 0 != size)
498 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
499 Вызывает BOOST_ASSERT( 0 != sp)
501 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
503 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635295"></a>

## boost::coroutines::detail::symmetric_coroutine_call::~symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 507 · function

```
boost::coroutines::detail::symmetric_coroutine_call::~symmetric_coroutine_call()
```

AST · строки 507–514

```
509 Если ( 0 != impl_)
511   Вызывает impl_->destroy()
512   Записывает в impl_ значение 0
```

<a id="sym-1635296"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 516 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (symmetric_coroutine_call)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 516–518

```
518 Вызывает swap( other)
```

<a id="sym-1635297"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 520 · function

```
symmetric_coroutine_call & boost::coroutines::detail::symmetric_coroutine_call::operator =(BOOST_RV_REF (symmetric_coroutine_call)other)
```

Границы Ctags · строки 520–525

```
522 Объявляет — symmetric_coroutine_call tmp( boost::move( other) );
523 Вызывает swap( tmp)
524 Возвращает * this
```

<a id="sym-1635298"></a>

## boost::coroutines::detail::symmetric_coroutine_call::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 527 · prototype

```
boost::coroutines::detail::symmetric_coroutine_call::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635299"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 529 · function

```
bool boost::coroutines::detail::symmetric_coroutine_call::operator !() const
```

AST · строки 529–530

```
530 Возвращает 0 == impl_ || impl_->is_complete() || impl_->is_running()
```

<a id="sym-1635300"></a>

## boost::coroutines::detail::symmetric_coroutine_call::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 532 · function

```
void boost::coroutines::detail::symmetric_coroutine_call::swap(symmetric_coroutine_call & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 532–533

```
533 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1635301"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 535 · function

```
symmetric_coroutine_call & boost::coroutines::detail::symmetric_coroutine_call::operator ()(Arg & arg)
```

Границы Ctags · строки 535–541

```
537 Вызывает BOOST_ASSERT( * this)
539 Вызывает impl_->resume( arg)
540 Возвращает * this
```

<a id="sym-1635302"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 563 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call()
```

Границы Ctags · строки 563–565

```
565 Пустое тело функции.
```

<a id="sym-1635303"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 571 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(coroutine_fn fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 571–592

```
573 Инициализирует — : impl_( 0)
577 Объявляет — stack_context stack_ctx;
579 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
580 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
582 Операция — typedef symmetric_coroutine_object< void, coroutine_fn, stack_allocator > object_t;
584 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
585 Вызывает BOOST_ASSERT( 0 != size)
586 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
587 Вызывает BOOST_ASSERT( 0 != sp)
589 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
591 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635304"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 595 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(coroutine_fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 595–616

```
597 Инициализирует — : impl_( 0)
601 Объявляет — stack_context stack_ctx;
603 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
604 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
606 Операция — typedef symmetric_coroutine_object< void, coroutine_fn, StackAllocator > object_t;
608 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
609 Вызывает BOOST_ASSERT( 0 != size)
610 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
611 Вызывает BOOST_ASSERT( 0 != sp)
613 Записывает в impl_ значение new ( sp) object_t( boost::forward< coroutine_fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
615 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635305"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 619 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 619–640

```
621 Инициализирует — : impl_( 0)
625 Объявляет — stack_context stack_ctx;
627 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
628 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
630 Операция — typedef symmetric_coroutine_object< void, Fn, stack_allocator > object_t;
632 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
633 Вызывает BOOST_ASSERT( 0 != size)
634 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
635 Вызывает BOOST_ASSERT( 0 != sp)
637 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
639 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635306"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 643 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 643–664

```
645 Инициализирует — : impl_( 0)
649 Объявляет — stack_context stack_ctx;
651 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
652 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
654 Операция — typedef symmetric_coroutine_object< void, Fn, StackAllocator > object_t;
656 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
657 Вызывает BOOST_ASSERT( 0 != size)
658 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
659 Вызывает BOOST_ASSERT( 0 != sp)
661 Записывает в impl_ значение new ( sp) object_t( boost::forward< Fn >( fn), attrs, preallocated( sp, size, stack_ctx), stack_alloc)
663 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635307"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 667 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(Fn fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 667–688

```
669 Инициализирует — : impl_( 0)
673 Объявляет — stack_context stack_ctx;
675 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
676 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
678 Операция — typedef symmetric_coroutine_object< void, Fn, stack_allocator > object_t;
680 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
681 Вызывает BOOST_ASSERT( 0 != size)
682 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
683 Вызывает BOOST_ASSERT( 0 != sp)
685 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
687 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635308"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 691 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(Fn fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 691–712

```
693 Инициализирует — : impl_( 0)
697 Объявляет — stack_context stack_ctx;
699 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
700 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
702 Операция — typedef symmetric_coroutine_object< void, Fn, StackAllocator > object_t;
704 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
705 Вызывает BOOST_ASSERT( 0 != size)
706 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
707 Вызывает BOOST_ASSERT( 0 != sp)
709 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
711 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635309"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 715 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs=attributes (),stack_allocator stack_alloc=stack_allocator ())
```

AST · строки 715–736

```
717 Инициализирует — : impl_( 0)
721 Объявляет — stack_context stack_ctx;
723 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
724 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
726 Операция — typedef symmetric_coroutine_object< void, Fn, stack_allocator > object_t;
728 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
729 Вызывает BOOST_ASSERT( 0 != size)
730 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
731 Вызывает BOOST_ASSERT( 0 != sp)
733 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
735 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635310"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 739 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (Fn)fn,attributes const & attrs,StackAllocator stack_alloc)
```

AST · строки 739–760

```
741 Инициализирует — : impl_( 0)
745 Объявляет — stack_context stack_ctx;
747 Вызывает stack_alloc.allocate( stack_ctx, attrs.size)
748 Вызывает BOOST_ASSERT( 0 != stack_ctx.sp)
750 Операция — typedef symmetric_coroutine_object< void, Fn, StackAllocator > object_t;
752 Объявляет — std::size_t size = stack_ctx.size - sizeof( object_t);
753 Вызывает BOOST_ASSERT( 0 != size)
754 Объявляет — void * sp = static_cast< char * >( stack_ctx.sp) - sizeof( object_t);
755 Вызывает BOOST_ASSERT( 0 != sp)
757 Записывает в impl_ значение new ( sp) object_t( fn, attrs, preallocated( sp, size, stack_ctx), stack_alloc)
759 Вызывает BOOST_ASSERT( impl_)
```

<a id="sym-1635311"></a>

## boost::coroutines::detail::symmetric_coroutine_call::~symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 763 · function

```
boost::coroutines::detail::symmetric_coroutine_call::~symmetric_coroutine_call()
```

AST · строки 763–770

```
765 Если ( 0 != impl_)
767   Вызывает impl_->destroy()
768   Записывает в impl_ значение 0
```

<a id="sym-1635312"></a>

## boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 772 · function

```
boost::coroutines::detail::symmetric_coroutine_call::symmetric_coroutine_call(BOOST_RV_REF (symmetric_coroutine_call)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 772–774

```
774 Вызывает swap( other)
```

<a id="sym-1635313"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 776 · function

```
symmetric_coroutine_call & boost::coroutines::detail::symmetric_coroutine_call::operator =(BOOST_RV_REF (symmetric_coroutine_call)other)
```

Границы Ctags · строки 776–781

```
778 Объявляет — symmetric_coroutine_call tmp( boost::move( other) );
779 Вызывает swap( tmp)
780 Возвращает * this
```

<a id="sym-1635314"></a>

## boost::coroutines::detail::symmetric_coroutine_call::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 783 · prototype

```
boost::coroutines::detail::symmetric_coroutine_call::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635315"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 785 · function

```
bool boost::coroutines::detail::symmetric_coroutine_call::operator !() const
```

AST · строки 785–786

```
786 Возвращает 0 == impl_ || impl_->is_complete() || impl_->is_running()
```

<a id="sym-1635316"></a>

## boost::coroutines::detail::symmetric_coroutine_call::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 788 · function

```
void boost::coroutines::detail::symmetric_coroutine_call::swap(symmetric_coroutine_call & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 788–789

```
789 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1635317"></a>

## boost::coroutines::detail::symmetric_coroutine_call::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 791 · function

```
symmetric_coroutine_call & boost::coroutines::detail::symmetric_coroutine_call::operator ()()
```

Границы Ctags · строки 791–797

```
793 Вызывает BOOST_ASSERT( * this)
795 Вызывает impl_->resume()
796 Возвращает * this
```

<a id="sym-1635318"></a>

## boost::coroutines::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_call.hpp, строка 801 · function

```
void boost::coroutines::detail::swap(symmetric_coroutine_call<Arg> & l,symmetric_coroutine_call<Arg> & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 801–803

```
803 Вызывает l.swap( r)
```

<a id="sym-1635319"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::symmetric_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 38 · function

```
boost::coroutines::detail::symmetric_coroutine_impl::symmetric_coroutine_impl(preallocated const & palloc,bool unwind)
```

AST · строки 38–45

```
39 Инициализирует — : flags_( 0), caller_(), callee_( trampoline< symmetric_coroutine_impl< R > >, palloc)
44 Если ( unwind)
44   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635320"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::~symmetric_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 47 · function

```
boost::coroutines::detail::symmetric_coroutine_impl::~symmetric_coroutine_impl()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1635321"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 49 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::force_unwind() const
```

AST · строки 49–50

```
50 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635322"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 52 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::unwind_requested() const
```

AST · строки 52–53

```
53 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635323"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 55 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_started() const
```

AST · строки 55–56

```
56 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635324"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 58 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_running() const
```

AST · строки 58–59

```
59 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635325"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 61 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_complete() const
```

AST · строки 61–62

```
62 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635326"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 64 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::unwind_stack()
```

AST · строки 64–79

```
66 Если ( is_started() && ! is_complete() && force_unwind() )
68   Обновляет flags_ операцией |= с flag_unwind_stack
69   Обновляет flags_ операцией |= с flag_running
70   Объявляет — param_type to( unwind_t::force_unwind);
71   Вызывает caller_.jump( callee_, & to)
74   Обновляет flags_ операцией &= с ~flag_running
75   Обновляет flags_ операцией &= с ~flag_unwind_stack
77   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635327"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 81 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::resume(R r)
```

Границы Ctags · строки 81–85

```
83 Объявляет — param_type to( const_cast< R * >( & r), this);
84 Вызывает resume_( & to)
```

<a id="sym-1635328"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 87 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield()
```

AST · строки 87–103

```
89 Вызывает BOOST_ASSERT( is_running() )
90 Вызывает BOOST_ASSERT( ! is_complete() )
92 Обновляет flags_ операцией &= с ~flag_running
93 Объявляет — param_type to;
94 Операция — param_type * from( static_cast< param_type * >( callee_.jump( caller_, & to) ) )
99 Обновляет flags_ операцией |= с flag_running
100 Если ( from->do_unwind)
100   Выбрасывает исключение — throw forced_unwind();
101 Вызывает BOOST_ASSERT( from->data)
102 Возвращает from->data
```

<a id="sym-1635329"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 106 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X> * other,X x)
```

AST · строки 106–110

```
108 Объявляет — typename symmetric_coroutine_impl< X >::param_type to( & x, other);
109 Возвращает yield_to_( other, & to)
```

<a id="sym-1635330"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 113 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X &> * other,X & x)
```

AST · строки 113–117

```
115 Объявляет — typename symmetric_coroutine_impl< X & >::param_type to( & x, other);
116 Возвращает yield_to_( other, & to)
```

<a id="sym-1635331"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 120 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X> * other)
```

AST · строки 120–124

```
122 Объявляет — typename symmetric_coroutine_impl< X >::param_type to( other);
123 Возвращает yield_to_( other, & to)
```

<a id="sym-1635332"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 126 · prototype

```
void boost::coroutines::detail::symmetric_coroutine_impl::run(R *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635333"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 128 · prototype

```
void boost::coroutines::detail::symmetric_coroutine_impl::destroy()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635334"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::resume_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 138 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::resume_(param_type * to)
```

AST · строки 138–148

```
140 Вызывает BOOST_ASSERT( ! is_running() )
141 Вызывает BOOST_ASSERT( ! is_complete() )
143 Обновляет flags_ операцией |= с flag_running
144 Вызывает caller_.jump( callee_, to)
147 Обновляет flags_ операцией &= с ~flag_running
```

<a id="sym-1635335"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 151 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield_to_(Other * other,typename Other::param_type * to)
```

AST · строки 151–169

```
153 Вызывает BOOST_ASSERT( is_running() )
154 Вызывает BOOST_ASSERT( ! is_complete() )
155 Вызывает BOOST_ASSERT( ! other->is_running() )
156 Вызывает BOOST_ASSERT( ! other->is_complete() )
158 Записывает в other->caller_ значение caller_
159 Обновляет flags_ операцией &= с ~flag_running
160 Операция — param_type * from( static_cast< param_type * >( callee_.jump( other->callee_, to) ) )
165 Обновляет flags_ операцией |= с flag_running
166 Если ( from->do_unwind)
166   Выбрасывает исключение — throw forced_unwind();
167 Вызывает BOOST_ASSERT( from->data)
168 Возвращает from->data
```

<a id="sym-1635336"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::symmetric_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 178 · function

```
boost::coroutines::detail::symmetric_coroutine_impl::symmetric_coroutine_impl(preallocated const & palloc,bool unwind)
```

AST · строки 178–185

```
179 Инициализирует — : flags_( 0), caller_(), callee_( trampoline< symmetric_coroutine_impl< R > >, palloc)
184 Если ( unwind)
184   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635337"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::~symmetric_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 187 · function

```
boost::coroutines::detail::symmetric_coroutine_impl::~symmetric_coroutine_impl()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1635338"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 189 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::force_unwind() const
```

AST · строки 189–190

```
190 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635339"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 192 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::unwind_requested() const
```

AST · строки 192–193

```
193 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635340"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 195 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_started() const
```

AST · строки 195–196

```
196 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635341"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 198 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_running() const
```

AST · строки 198–199

```
199 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635342"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 201 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_complete() const
```

AST · строки 201–202

```
202 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635343"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 204 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::unwind_stack()
```

AST · строки 204–219

```
206 Если ( is_started() && ! is_complete() && force_unwind() )
208   Обновляет flags_ операцией |= с flag_unwind_stack
209   Обновляет flags_ операцией |= с flag_running
210   Объявляет — param_type to( unwind_t::force_unwind);
211   Вызывает caller_.jump( callee_, & to)
214   Обновляет flags_ операцией &= с ~flag_running
215   Обновляет flags_ операцией &= с ~flag_unwind_stack
217   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635344"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 221 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::resume(R & arg)
```

AST · строки 221–225

```
223 Объявляет — param_type to( & arg, this);
224 Вызывает resume_( & to)
```

<a id="sym-1635345"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 227 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield()
```

AST · строки 227–243

```
229 Вызывает BOOST_ASSERT( is_running() )
230 Вызывает BOOST_ASSERT( ! is_complete() )
232 Обновляет flags_ операцией &= с ~flag_running
233 Объявляет — param_type to;
234 Операция — param_type * from( static_cast< param_type * >( callee_.jump( caller_, & to) ) )
239 Обновляет flags_ операцией |= с flag_running
240 Если ( from->do_unwind)
240   Выбрасывает исключение — throw forced_unwind();
241 Вызывает BOOST_ASSERT( from->data)
242 Возвращает from->data
```

<a id="sym-1635346"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 246 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X> * other,X x)
```

AST · строки 246–250

```
248 Объявляет — typename symmetric_coroutine_impl< X >::param_type to( & x, other);
249 Возвращает yield_to_( other, & to)
```

<a id="sym-1635347"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 253 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X &> * other,X & x)
```

AST · строки 253–257

```
255 Объявляет — typename symmetric_coroutine_impl< X & >::param_type to( & x, other);
256 Возвращает yield_to_( other, & to)
```

<a id="sym-1635348"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 260 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X> * other)
```

AST · строки 260–264

```
262 Объявляет — typename symmetric_coroutine_impl< X >::param_type to( other);
263 Возвращает yield_to_( other, & to)
```

<a id="sym-1635349"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 266 · prototype

```
void boost::coroutines::detail::symmetric_coroutine_impl::run(R *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635350"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 268 · prototype

```
void boost::coroutines::detail::symmetric_coroutine_impl::destroy()
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635351"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::resume_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 278 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::resume_(param_type * to)
```

AST · строки 278–288

```
280 Вызывает BOOST_ASSERT( ! is_running() )
281 Вызывает BOOST_ASSERT( ! is_complete() )
283 Обновляет flags_ операцией |= с flag_running
284 Вызывает caller_.jump( callee_, to)
287 Обновляет flags_ операцией &= с ~flag_running
```

<a id="sym-1635352"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 291 · function

```
R * boost::coroutines::detail::symmetric_coroutine_impl::yield_to_(Other * other,typename Other::param_type * to)
```

AST · строки 291–309

```
293 Вызывает BOOST_ASSERT( is_running() )
294 Вызывает BOOST_ASSERT( ! is_complete() )
295 Вызывает BOOST_ASSERT( ! other->is_running() )
296 Вызывает BOOST_ASSERT( ! other->is_complete() )
298 Записывает в other->caller_ значение caller_
299 Обновляет flags_ операцией &= с ~flag_running
300 Операция — param_type * from( static_cast< param_type * >( callee_.jump( other->callee_, to) ) )
305 Обновляет flags_ операцией |= с flag_running
306 Если ( from->do_unwind)
306   Выбрасывает исключение — throw forced_unwind();
307 Вызывает BOOST_ASSERT( from->data)
308 Возвращает from->data
```

<a id="sym-1635353"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::symmetric_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 318 · function

```
boost::coroutines::detail::symmetric_coroutine_impl::symmetric_coroutine_impl(preallocated const & palloc,bool unwind)
```

AST · строки 318–325

```
319 Инициализирует — : flags_( 0), caller_(), callee_( trampoline_void< symmetric_coroutine_impl< void > >, palloc)
324 Если ( unwind)
324   Обновляет flags_ операцией |= с flag_force_unwind
```

<a id="sym-1635354"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::~symmetric_coroutine_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 327 · function

```
boost::coroutines::detail::symmetric_coroutine_impl::~symmetric_coroutine_impl()
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1635355"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::force_unwind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 329 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::force_unwind() const
```

AST · строки 329–330

```
330 Возвращает 0 != ( flags_ & flag_force_unwind)
```

<a id="sym-1635356"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::unwind_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 332 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::unwind_requested() const
```

AST · строки 332–333

```
333 Возвращает 0 != ( flags_ & flag_unwind_stack)
```

<a id="sym-1635357"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 335 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_started() const
```

AST · строки 335–336

```
336 Возвращает 0 != ( flags_ & flag_started)
```

<a id="sym-1635358"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 338 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_running() const
```

AST · строки 338–339

```
339 Возвращает 0 != ( flags_ & flag_running)
```

<a id="sym-1635359"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 341 · function

```
bool boost::coroutines::detail::symmetric_coroutine_impl::is_complete() const
```

AST · строки 341–342

```
342 Возвращает 0 != ( flags_ & flag_complete)
```

<a id="sym-1635360"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::unwind_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 344 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::unwind_stack()
```

AST · строки 344–359

```
346 Если ( is_started() && ! is_complete() && force_unwind() )
348   Обновляет flags_ операцией |= с flag_unwind_stack
349   Обновляет flags_ операцией |= с flag_running
350   Объявляет — param_type to( unwind_t::force_unwind);
351   Вызывает caller_.jump( callee_, & to)
354   Обновляет flags_ операцией &= с ~flag_running
355   Обновляет flags_ операцией &= с ~flag_unwind_stack
357   Вызывает BOOST_ASSERT( is_complete() )
```

<a id="sym-1635361"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 361 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::resume()
```

Границы Ctags · строки 361–372

```
363 Вызывает BOOST_ASSERT( ! is_running() )
364 Вызывает BOOST_ASSERT( ! is_complete() )
366 Объявляет — param_type to( this);
367 Обновляет flags_ операцией |= с flag_running
368 Вызывает caller_.jump( callee_, & to)
371 Обновляет flags_ операцией &= с ~flag_running
```

<a id="sym-1635362"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 374 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::yield()
```

AST · строки 374–388

```
376 Вызывает BOOST_ASSERT( is_running() )
377 Вызывает BOOST_ASSERT( ! is_complete() )
379 Обновляет flags_ операцией &= с ~flag_running
380 Объявляет — param_type to;
381 Операция — param_type * from( static_cast< param_type * >( callee_.jump( caller_, & to) ) )
386 Обновляет flags_ операцией |= с flag_running
387 Если ( from->do_unwind)
387   Выбрасывает исключение — throw forced_unwind();
```

<a id="sym-1635363"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 391 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X> * other,X x)
```

AST · строки 391–395

```
393 Объявляет — typename symmetric_coroutine_impl< X >::param_type to( & x, other);
394 Вызывает yield_to_( other, & to)
```

<a id="sym-1635364"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 398 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X &> * other,X & x)
```

AST · строки 398–402

```
400 Объявляет — typename symmetric_coroutine_impl< X & >::param_type to( & x, other);
401 Вызывает yield_to_( other, & to)
```

<a id="sym-1635365"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 405 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::yield_to(symmetric_coroutine_impl<X> * other)
```

AST · строки 405–409

```
407 Объявляет — typename symmetric_coroutine_impl< X >::param_type to( other);
408 Вызывает yield_to_( other, & to)
```

<a id="sym-1635366"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 411 · prototype

```
void boost::coroutines::detail::symmetric_coroutine_impl::run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635367"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 413 · prototype

```
void boost::coroutines::detail::symmetric_coroutine_impl::destroy()
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1635368"></a>

## boost::coroutines::detail::symmetric_coroutine_impl::yield_to_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_impl.hpp, строка 424 · function

```
void boost::coroutines::detail::symmetric_coroutine_impl::yield_to_(Other * other,typename Other::param_type * to)
```

AST · строки 424–440

```
426 Вызывает BOOST_ASSERT( is_running() )
427 Вызывает BOOST_ASSERT( ! is_complete() )
428 Вызывает BOOST_ASSERT( ! other->is_running() )
429 Вызывает BOOST_ASSERT( ! other->is_complete() )
431 Записывает в other->caller_ значение caller_
432 Обновляет flags_ операцией &= с ~flag_running
433 Операция — param_type * from( static_cast< param_type * >( callee_.jump( other->callee_, to) ) )
438 Обновляет flags_ операцией |= с flag_running
439 Если ( from->do_unwind)
439   Выбрасывает исключение — throw forced_unwind();
```

<a id="sym-1635369"></a>

## boost::coroutines::detail::symmetric_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 44 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 44–51

```
46 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
47 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
48 Вызывает obj->unwind_stack()
49 Вызывает obj->~obj_t()
50 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635370"></a>

## boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 55 · function

```
boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 55–63

```
57 Инициализирует — : impl_t( palloc, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
63 Пустое тело функции.
```

<a id="sym-1635371"></a>

## boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 66 · function

```
boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 66–78

```
78 Пустое тело функции.
```

<a id="sym-1635372"></a>

## boost::coroutines::detail::symmetric_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 80 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::run(R * r)
```

Границы Ctags · строки 80–103

```
82 Вызывает BOOST_ASSERT( ! impl_t::unwind_requested() )
84 Обновляет impl_t::flags_ операцией |= с flag_started
85 Обновляет impl_t::flags_ операцией |= с flag_running
86 Защищённый блок — try
88   Объявляет — symmetric_coroutine_yield< R > yc( this, r);
89   Вызывает fn_( yc)
91   Обработчик исключения — catch ( forced_unwind const&)
93   Обработчик исключения — catch (...)
94     Вызывает std::terminate()
96 Обновляет impl_t::flags_ операцией |= с flag_complete
97 Обновляет impl_t::flags_ операцией &= с ~flag_running
98 Объявляет — typename impl_t::param_type to;
99 Вызывает impl_t::callee_.jump( impl_t::caller_, & to)
102 Вызывает BOOST_ASSERT_MSG( false, "coroutine is complete")
```

<a id="sym-1635373"></a>

## boost::coroutines::detail::symmetric_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 105 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 105–106

```
106 Вызывает deallocate_( this)
```

<a id="sym-1635374"></a>

## boost::coroutines::detail::symmetric_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 120 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 120–127

```
122 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
123 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
124 Вызывает obj->unwind_stack()
125 Вызывает obj->~obj_t()
126 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635375"></a>

## boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 131 · function

```
boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 131–139

```
133 Инициализирует — : impl_t( palloc, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
139 Пустое тело функции.
```

<a id="sym-1635376"></a>

## boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 142 · function

```
boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 142–154

```
154 Пустое тело функции.
```

<a id="sym-1635377"></a>

## boost::coroutines::detail::symmetric_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 156 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::run(R * r)
```

Границы Ctags · строки 156–179

```
158 Вызывает BOOST_ASSERT( ! impl_t::unwind_requested() )
160 Обновляет impl_t::flags_ операцией |= с flag_started
161 Обновляет impl_t::flags_ операцией |= с flag_running
162 Защищённый блок — try
164   Объявляет — symmetric_coroutine_yield< R & > yc( this, r);
165   Вызывает fn_( yc)
167   Обработчик исключения — catch ( forced_unwind const&)
169   Обработчик исключения — catch (...)
170     Вызывает std::terminate()
172 Обновляет impl_t::flags_ операцией |= с flag_complete
173 Обновляет impl_t::flags_ операцией &= с ~flag_running
174 Объявляет — typename impl_t::param_type to;
175 Вызывает impl_t::callee_.jump( impl_t::caller_, & to)
178 Вызывает BOOST_ASSERT_MSG( false, "coroutine is complete")
```

<a id="sym-1635378"></a>

## boost::coroutines::detail::symmetric_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 181 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 181–182

```
182 Вызывает deallocate_( this)
```

<a id="sym-1635379"></a>

## boost::coroutines::detail::symmetric_coroutine_object::deallocate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 196 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::deallocate_(obj_t * obj)
```

AST · строки 196–203

```
198 Объявляет — stack_context stack_ctx( obj->stack_ctx_);
199 Объявляет — StackAllocator stack_alloc( obj->stack_alloc_);
200 Вызывает obj->unwind_stack()
201 Вызывает obj->~obj_t()
202 Вызывает stack_alloc.deallocate( stack_ctx)
```

<a id="sym-1635380"></a>

## boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 207 · function

```
boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object(Fn fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

AST · строки 207–215

```
209 Инициализирует — : impl_t( palloc, stack_unwind == attrs.do_unwind), fn_( fn), stack_ctx_( palloc.sctx), stack_alloc_( stack_alloc)
215 Пустое тело функции.
```

<a id="sym-1635381"></a>

## boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 218 · function

```
boost::coroutines::detail::symmetric_coroutine_object::symmetric_coroutine_object(BOOST_RV_REF (Fn)fn,attributes const & attrs,preallocated const & palloc,StackAllocator const & stack_alloc)
```

Границы Ctags · строки 218–230

```
230 Пустое тело функции.
```

<a id="sym-1635382"></a>

## boost::coroutines::detail::symmetric_coroutine_object::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 232 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::run()
```

Границы Ctags · строки 232–255

```
234 Вызывает BOOST_ASSERT( ! impl_t::unwind_requested() )
236 Обновляет impl_t::flags_ операцией |= с flag_started
237 Обновляет impl_t::flags_ операцией |= с flag_running
238 Защищённый блок — try
240   Объявляет — symmetric_coroutine_yield< void > yc( this);
241   Вызывает fn_( yc)
243   Обработчик исключения — catch ( forced_unwind const&)
245   Обработчик исключения — catch (...)
246     Вызывает std::terminate()
248 Обновляет impl_t::flags_ операцией |= с flag_complete
249 Обновляет impl_t::flags_ операцией &= с ~flag_running
250 Объявляет — typename impl_t::param_type to;
251 Вызывает impl_t::callee_.jump( impl_t::caller_, & to)
254 Вызывает BOOST_ASSERT_MSG( false, "coroutine is complete")
```

<a id="sym-1635383"></a>

## boost::coroutines::detail::symmetric_coroutine_object::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_object.hpp, строка 257 · function

```
void boost::coroutines::detail::symmetric_coroutine_object::destroy()
```

Передаёт управление deallocate_ с аргументами  this. Сам вызов записан как отдельная инструкция.

AST · строки 257–258

```
258 Вызывает deallocate_( this)
```

<a id="sym-1635384"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::BOOST_MOVABLE_BUT_NOT_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 42 · prototype

```
boost::coroutines::detail::symmetric_coroutine_yield::BOOST_MOVABLE_BUT_NOT_COPYABLE(symmetric_coroutine_yield)
```

[Одноимённые определения макроса](macros.md#macro-105)

<a id="sym-1635385"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 47 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield(impl_type * impl,R * result)
```

AST · строки 47–53

```
47 Инициализирует — : impl_( impl), result_( result)
51 Вызывает BOOST_ASSERT( 0 != impl_)
52 Вызывает BOOST_ASSERT( 0 != result_)
```

<a id="sym-1635386"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 56 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield()
```

Границы Ctags · строки 56–59

```
59 Пустое тело функции.
```

<a id="sym-1635387"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 61 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield(BOOST_RV_REF (symmetric_coroutine_yield)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 61–64

```
64 Вызывает swap( other)
```

<a id="sym-1635388"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 66 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator =(BOOST_RV_REF (symmetric_coroutine_yield)other)
```

Границы Ctags · строки 66–71

```
68 Объявляет — symmetric_coroutine_yield tmp( boost::move( other) );
69 Вызывает swap( tmp)
70 Возвращает * this
```

<a id="sym-1635389"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 73 · prototype

```
boost::coroutines::detail::symmetric_coroutine_yield::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635390"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 75 · function

```
bool boost::coroutines::detail::symmetric_coroutine_yield::operator !() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда impl_.

AST · строки 75–76

```
76 Возвращает 0 == impl_
```

<a id="sym-1635391"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 78 · function

```
void boost::coroutines::detail::symmetric_coroutine_yield::swap(symmetric_coroutine_yield & other)
```

AST · строки 78–82

```
80 Вызывает std::swap( impl_, other.impl_)
81 Вызывает std::swap( result_, other.result_)
```

<a id="sym-1635392"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 84 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()()
```

Границы Ctags · строки 84–88

```
86 Записывает в result_ значение impl_->yield()
87 Возвращает * this
```

<a id="sym-1635393"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 91 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()(Coro & other,typename Coro::value_type x,typename disable_if<is_same<typename Coro::value_type,void>,dummy * >::type=0)
```

Границы Ctags · строки 91–101

```
97 Вызывает BOOST_ASSERT( other)
99 Записывает в result_ значение impl_->yield_to( other.impl_, x)
100 Возвращает * this
```

<a id="sym-1635394"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 104 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()(Coro & other,typename enable_if<is_same<typename Coro::value_type,void>,dummy * >::type=0)
```

Границы Ctags · строки 104–114

```
110 Вызывает BOOST_ASSERT( other)
112 Записывает в result_ значение impl_->yield_to( other.impl_)
113 Возвращает * this
```

<a id="sym-1635395"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 116 · function

```
R boost::coroutines::detail::symmetric_coroutine_yield::get() const
```

AST · строки 116–123

```
118 Если ( 0 == result_)
119   Вызывает boost::throw_exception( invalid_result() )
122 Возвращает * result_
```

<a id="sym-1635396"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::BOOST_MOVABLE_BUT_NOT_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 137 · prototype

```
boost::coroutines::detail::symmetric_coroutine_yield::BOOST_MOVABLE_BUT_NOT_COPYABLE(symmetric_coroutine_yield)
```

[Одноимённые определения макроса](macros.md#macro-105)

<a id="sym-1635397"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 142 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield(impl_type * impl,R * result)
```

AST · строки 142–148

```
142 Инициализирует — : impl_( impl), result_( result)
146 Вызывает BOOST_ASSERT( 0 != impl_)
147 Вызывает BOOST_ASSERT( 0 != result_)
```

<a id="sym-1635398"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 151 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield()
```

Границы Ctags · строки 151–154

```
154 Пустое тело функции.
```

<a id="sym-1635399"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 156 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield(BOOST_RV_REF (symmetric_coroutine_yield)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 156–159

```
159 Вызывает swap( other)
```

<a id="sym-1635400"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 161 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator =(BOOST_RV_REF (symmetric_coroutine_yield)other)
```

Границы Ctags · строки 161–166

```
163 Объявляет — symmetric_coroutine_yield tmp( boost::move( other) );
164 Вызывает swap( tmp)
165 Возвращает * this
```

<a id="sym-1635401"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 168 · prototype

```
boost::coroutines::detail::symmetric_coroutine_yield::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635402"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 170 · function

```
bool boost::coroutines::detail::symmetric_coroutine_yield::operator !() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда impl_.

AST · строки 170–171

```
171 Возвращает 0 == impl_
```

<a id="sym-1635403"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 173 · function

```
void boost::coroutines::detail::symmetric_coroutine_yield::swap(symmetric_coroutine_yield & other)
```

AST · строки 173–177

```
175 Вызывает std::swap( impl_, other.impl_)
176 Вызывает std::swap( result_, other.result_)
```

<a id="sym-1635404"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 179 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()()
```

Границы Ctags · строки 179–183

```
181 Записывает в result_ значение impl_->yield()
182 Возвращает * this
```

<a id="sym-1635405"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 186 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()(Coro & other,typename Coro::value_type & x,typename disable_if<is_same<typename Coro::value_type,void>,dummy * >::type=0)
```

Границы Ctags · строки 186–196

```
192 Вызывает BOOST_ASSERT( other)
194 Записывает в result_ значение impl_->yield_to( other.impl_, x)
195 Возвращает * this
```

<a id="sym-1635406"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 199 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()(Coro & other,typename enable_if<is_same<typename Coro::value_type,void>,dummy * >::type=0)
```

Границы Ctags · строки 199–209

```
205 Вызывает BOOST_ASSERT( other)
207 Записывает в result_ значение impl_->yield_to( other.impl_)
208 Возвращает * this
```

<a id="sym-1635407"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 211 · function

```
R & boost::coroutines::detail::symmetric_coroutine_yield::get() const
```

Границы Ctags · строки 211–218

```
213 Если ( 0 == result_)
214   Вызывает boost::throw_exception( invalid_result() )
217 Возвращает * result_
```

<a id="sym-1635408"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::BOOST_MOVABLE_BUT_NOT_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 232 · prototype

```
boost::coroutines::detail::symmetric_coroutine_yield::BOOST_MOVABLE_BUT_NOT_COPYABLE(symmetric_coroutine_yield)
```

[Одноимённые определения макроса](macros.md#macro-105)

<a id="sym-1635409"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 236 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield(impl_type * impl)
```

AST · строки 236–238

```
236 Инициализирует — : impl_( impl)
238 Вызывает BOOST_ASSERT( 0 != impl_)
```

<a id="sym-1635410"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 241 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield()
```

Границы Ctags · строки 241–243

```
243 Пустое тело функции.
```

<a id="sym-1635411"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 245 · function

```
boost::coroutines::detail::symmetric_coroutine_yield::symmetric_coroutine_yield(BOOST_RV_REF (symmetric_coroutine_yield)other)
```

Передаёт управление swap с аргументами  other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 245–247

```
247 Вызывает swap( other)
```

<a id="sym-1635412"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 249 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator =(BOOST_RV_REF (symmetric_coroutine_yield)other)
```

Границы Ctags · строки 249–254

```
251 Объявляет — symmetric_coroutine_yield tmp( boost::move( other) );
252 Вызывает swap( tmp)
253 Возвращает * this
```

<a id="sym-1635413"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::BOOST_EXPLICIT_OPERATOR_BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 256 · prototype

```
boost::coroutines::detail::symmetric_coroutine_yield::BOOST_EXPLICIT_OPERATOR_BOOL()
```

[Одноимённые определения макроса](macros.md#macro-69)

<a id="sym-1635414"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 258 · function

```
bool boost::coroutines::detail::symmetric_coroutine_yield::operator !() const
```

Результат определяет оператор == для левого операнда 0 и правого операнда impl_.

AST · строки 258–259

```
259 Возвращает 0 == impl_
```

<a id="sym-1635415"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 261 · function

```
void boost::coroutines::detail::symmetric_coroutine_yield::swap(symmetric_coroutine_yield & other)
```

Передаёт управление std::swap с аргументами  impl_, other.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 261–262

```
262 Вызывает std::swap( impl_, other.impl_)
```

<a id="sym-1635416"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 264 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()()
```

Границы Ctags · строки 264–268

```
266 Вызывает impl_->yield()
267 Возвращает * this
```

<a id="sym-1635417"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 271 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()(Coro & other,typename Coro::value_type & x,typename disable_if<is_same<typename Coro::value_type,void>,dummy * >::type=0)
```

Границы Ctags · строки 271–281

```
277 Вызывает BOOST_ASSERT( other)
279 Вызывает impl_->yield_to( other.impl_, x)
280 Возвращает * this
```

<a id="sym-1635418"></a>

## boost::coroutines::detail::symmetric_coroutine_yield::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 284 · function

```
symmetric_coroutine_yield & boost::coroutines::detail::symmetric_coroutine_yield::operator ()(Coro & other,typename enable_if<is_same<typename Coro::value_type,void>,dummy * >::type=0)
```

Границы Ctags · строки 284–294

```
290 Вызывает BOOST_ASSERT( other)
292 Вызывает impl_->yield_to( other.impl_)
293 Возвращает * this
```

<a id="sym-1635419"></a>

## boost::coroutines::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/symmetric_coroutine_yield.hpp, строка 298 · function

```
void boost::coroutines::detail::swap(symmetric_coroutine_yield<R> & l,symmetric_coroutine_yield<R> & r)
```

Передаёт управление l.swap с аргументами  r. Сам вызов записан как отдельная инструкция.

AST · строки 298–299

```
299 Вызывает l.swap( r)
```

<a id="sym-1635420"></a>

## boost::coroutines::detail::trampoline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/trampoline.hpp, строка 27 · function

```
void boost::coroutines::detail::trampoline(context::detail::transfer_t t)
```

AST · строки 27–43

```
29 Операция — typedef typename Coro::param_type param_type;
31 Объявляет — data_t * data = static_cast< data_t * >( t.data);
32 Записывает в data->from->ctx_ значение t.fctx
33 Операция — param_type * param( static_cast< param_type * >( data->data) )
35 Вызывает BOOST_ASSERT( 0 != param)
36 Вызывает BOOST_ASSERT( 0 != param->data)
38 Операция — Coro * coro( static_cast< Coro * >( param->coro) )
40 Вызывает BOOST_ASSERT( 0 != coro)
42 Вызывает coro->run( param->data)
```

<a id="sym-1635421"></a>

## boost::coroutines::detail::trampoline_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/trampoline.hpp, строка 46 · function

```
void boost::coroutines::detail::trampoline_void(context::detail::transfer_t t)
```

AST · строки 46–61

```
48 Операция — typedef typename Coro::param_type param_type;
50 Объявляет — data_t * data = static_cast< data_t * >( t.data);
51 Записывает в data->from->ctx_ значение t.fctx
52 Операция — param_type * param( static_cast< param_type * >( data->data) )
54 Вызывает BOOST_ASSERT( 0 != param)
56 Операция — Coro * coro( static_cast< Coro * >( param->coro) )
58 Вызывает BOOST_ASSERT( 0 != coro)
60 Вызывает coro->run()
```

<a id="sym-1635422"></a>

## boost::coroutines::detail::trampoline_pull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/trampoline_pull.hpp, строка 27 · function

```
void boost::coroutines::detail::trampoline_pull(context::detail::transfer_t t)
```

AST · строки 27–42

```
29 Операция — typedef typename Coro::param_type param_type;
31 Объявляет — data_t * data = static_cast< data_t * >( t.data);
32 Записывает в data->from->ctx_ значение t.fctx
33 Операция — param_type * param( static_cast< param_type * >( data->data) )
35 Вызывает BOOST_ASSERT( 0 != param)
37 Операция — Coro * coro( static_cast< Coro * >( param->coro) )
39 Вызывает BOOST_ASSERT( 0 != coro)
41 Вызывает coro->run()
```

<a id="sym-1635423"></a>

## boost::coroutines::detail::trampoline_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/trampoline_push.hpp, строка 37 · function

```
void boost::coroutines::detail::trampoline_push(context::detail::transfer_t t)
```

AST · строки 37–53

```
39 Операция — typedef typename Coro::param_type param_type;
41 Объявляет — data_t * data = static_cast< data_t * >( t.data);
42 Записывает в data->from->ctx_ значение t.fctx
43 Операция — param_type * param( static_cast< param_type * >( data->data) )
45 Вызывает BOOST_ASSERT( 0 != param)
46 Вызывает BOOST_ASSERT( 0 != param->data)
48 Операция — Coro * coro( static_cast< Coro * >( param->coro) )
50 Вызывает BOOST_ASSERT( 0 != coro)
52 Вызывает coro->run( param->data)
```

<a id="sym-1635424"></a>

## boost::coroutines::detail::trampoline_push_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/detail/trampoline_push.hpp, строка 56 · function

```
void boost::coroutines::detail::trampoline_push_void(context::detail::transfer_t t)
```

AST · строки 56–71

```
58 Операция — typedef typename Coro::param_type param_type;
60 Объявляет — data_t * data = static_cast< data_t * >( t.data);
61 Записывает в data->from->ctx_ значение t.fctx
62 Операция — param_type * param( static_cast< param_type * >( data->data) )
64 Вызывает BOOST_ASSERT( 0 != param)
66 Операция — Coro * coro( static_cast< Coro * >( param->coro) )
68 Вызывает BOOST_ASSERT( 0 != coro)
70 Вызывает coro->run()
```

<a id="sym-1635425"></a>

## boost::coroutines::BOOST_SCOPED_ENUM_DECLARE_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/exceptions.hpp, строка 33 · function

```
boost::coroutines::BOOST_SCOPED_ENUM_DECLARE_BEGIN(coroutine_errc)
```

Текст тела в диапазоне Ctags · строки 33–36

```
35 Строка реализации — no_data = 1
```

<a id="sym-1635426"></a>

## boost::coroutines::BOOST_SCOPED_ENUM_DECLARE_END

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/exceptions.hpp, строка 37 · prototype

```
boost::coroutines::BOOST_SCOPED_ENUM_DECLARE_END(coroutine_errc)
```

[Одноимённые определения макроса](macros.md#macro-133)

<a id="sym-1635427"></a>

## boost::system::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/exceptions.hpp, строка 57 · function

```
error_code boost::system::make_error_code(coroutines::coroutine_errc e)
```

AST · строки 57–60

```
59 Возвращает error_code( underlying_cast< int >( e), coroutines::coroutine_category() )
```

<a id="sym-1635428"></a>

## boost::system::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/exceptions.hpp, строка 63 · function

```
error_condition boost::system::make_error_condition(coroutines::coroutine_errc e)
```

AST · строки 63–66

```
65 Возвращает error_condition( underlying_cast< int >( e), coroutines::coroutine_category() )
```

<a id="sym-1635429"></a>

## boost::coroutines::coroutine_error::coroutine_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/exceptions.hpp, строка 78 · function

```
boost::coroutines::coroutine_error::coroutine_error(system::error_code ec)
```

AST · строки 78–81

```
78 Инициализирует — : logic_error( ec.message() ), ec_( ec)
81 Пустое тело функции.
```

<a id="sym-1635430"></a>

## boost::coroutines::coroutine_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/exceptions.hpp, строка 83 · function

```
system::error_code const & boost::coroutines::coroutine_error::code() const
```

Границы Ctags · строки 83–84

```
84 Возвращает ec_
```

<a id="sym-1635431"></a>

## boost::coroutines::invalid_result::invalid_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/exceptions.hpp, строка 90 · function

```
boost::coroutines::invalid_result::invalid_result()
```

AST · строки 90–94

```
90 Инициализирует — : coroutine_error( system::make_error_code( coroutine_errc::no_data) )
94 Пустое тело функции.
```

<a id="sym-1635432"></a>

## boost::coroutines::basic_protected_stack_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/posix/protected_stack_allocator.hpp, строка 44 · function

```
void boost::coroutines::basic_protected_stack_allocator::allocate(stack_context & ctx,std::size_t size=traits_type::minimum_size ())
```

AST · строки 44–75

```
46 Вызывает BOOST_ASSERT( traits_type::minimum_size() <= size)
47 Вызывает BOOST_ASSERT( traits_type::is_unbounded() || ( traits_type::maximum_size() >= size) )
50 Объявляет — const std::size_t pages( static_cast< std::size_t >( std::floor( static_cast< float >( size) / traits_type::page_size() ) ) );
54 Вызывает BOOST_ASSERT_MSG( 2 <= pages, "at least two pages must fit into stack (one page is guard-page)")
55 Объявляет — const std::size_t size_( pages * traits_type::page_size() );
56 Вызывает BOOST_ASSERT( 0 != size && 0 != size_)
57 Вызывает BOOST_ASSERT( size_ <= size)
60 Ветка препроцессора — #if defined(MAP_ANON)
61   Объявляет — void * limit = ::mmap( 0, size_, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
62   Ветка препроцессора — #else
63     Объявляет — void * limit = ::mmap( 0, size_, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
65 Если ( MAP_FAILED == limit)
65   Выбрасывает исключение — throw std::bad_alloc();
68 Вызывает BOOST_VERIFY( 0 == ::mprotect( limit, traits_type::page_size(), PROT_NONE))
70 Записывает в ctx.size значение size_
71 Записывает в ctx.sp значение static_cast< char * >( limit) + ctx.size
72 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
73   Записывает в ctx.valgrind_stack_id значение VALGRIND_STACK_REGISTER( ctx.sp, limit)
```

<a id="sym-1635433"></a>

## boost::coroutines::basic_protected_stack_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/posix/protected_stack_allocator.hpp, строка 77 · function

```
void boost::coroutines::basic_protected_stack_allocator::deallocate(stack_context & ctx)
```

AST · строки 77–89

```
79 Вызывает BOOST_ASSERT( ctx.sp)
80 Вызывает BOOST_ASSERT( traits_type::minimum_size() <= ctx.size)
81 Вызывает BOOST_ASSERT( traits_type::is_unbounded() || ( traits_type::maximum_size() >= ctx.size) )
83 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
84   Вызывает VALGRIND_STACK_DEREGISTER( ctx.valgrind_stack_id)
86 Объявляет — void * limit = static_cast< char * >( ctx.sp) - ctx.size;
88 Вызывает ::munmap( limit, ctx.size)
```

<a id="sym-1635434"></a>

## __splitstack_makecontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/posix/segmented_stack_allocator.hpp, строка 25 · prototype

```
void * __splitstack_makecontext(std::size_t,void * [BOOST_CONTEXT_SEGMENTS],std::size_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635435"></a>

## __splitstack_releasecontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/posix/segmented_stack_allocator.hpp, строка 29 · prototype

```
void __splitstack_releasecontext(void * [BOOST_CONTEXT_SEGMENTS])
```

Реализация для этой записи пока не установлена.

<a id="sym-1635436"></a>

## __splitstack_resetcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/posix/segmented_stack_allocator.hpp, строка 31 · prototype

```
void __splitstack_resetcontext(void * [BOOST_CONTEXT_SEGMENTS])
```

Реализация для этой записи пока не установлена.

<a id="sym-1635437"></a>

## __splitstack_block_signals_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/posix/segmented_stack_allocator.hpp, строка 33 · prototype

```
void __splitstack_block_signals_context(void * [BOOST_CONTEXT_SEGMENTS],int * new_value,int * old_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635438"></a>

## boost::coroutines::basic_segmented_stack_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/posix/segmented_stack_allocator.hpp, строка 45 · function

```
void boost::coroutines::basic_segmented_stack_allocator::allocate(stack_context & ctx,std::size_t size=traits_type::minimum_size ())
```

AST · строки 45–55

```
47 Объявляет — void * limit = __splitstack_makecontext( size, ctx.segments_ctx, & ctx.size);
48 Если ( ! limit)
48   Выбрасывает исключение — throw std::bad_alloc();
51 Записывает в ctx.sp значение static_cast< char * >( limit) + ctx.size
53 Объявляет — int off = 0;
54 Вызывает __splitstack_block_signals_context( ctx.segments_ctx, & off, 0)
```

<a id="sym-1635439"></a>

## boost::coroutines::basic_segmented_stack_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/posix/segmented_stack_allocator.hpp, строка 57 · function

```
void boost::coroutines::basic_segmented_stack_allocator::deallocate(stack_context & ctx)
```

Передаёт управление __splitstack_releasecontext с аргументами  ctx.segments_ctx. Сам вызов записан как отдельная инструкция.

AST · строки 57–58

```
58 Вызывает __splitstack_releasecontext( ctx.segments_ctx)
```

<a id="sym-1635440"></a>

## boost::coroutines::stack_context::stack_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/stack_context.hpp, строка 35 · function

```
boost::coroutines::stack_context::stack_context()
```

Границы Ctags · строки 35–40

```
40 Пустое тело функции.
```

<a id="sym-1635441"></a>

## boost::coroutines::stack_traits::is_unbounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/stack_traits.hpp, строка 25 · prototype

```
bool boost::coroutines::stack_traits::is_unbounded()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635442"></a>

## boost::coroutines::stack_traits::page_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/stack_traits.hpp, строка 27 · prototype

```
std::size_t boost::coroutines::stack_traits::page_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635443"></a>

## boost::coroutines::stack_traits::default_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/stack_traits.hpp, строка 29 · prototype

```
std::size_t boost::coroutines::stack_traits::default_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635444"></a>

## boost::coroutines::stack_traits::minimum_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/stack_traits.hpp, строка 31 · prototype

```
std::size_t boost::coroutines::stack_traits::minimum_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635445"></a>

## boost::coroutines::stack_traits::maximum_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/stack_traits.hpp, строка 33 · prototype

```
std::size_t boost::coroutines::stack_traits::maximum_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635446"></a>

## boost::coroutines::basic_standard_stack_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/standard_stack_allocator.hpp, строка 43 · function

```
void boost::coroutines::basic_standard_stack_allocator::allocate(stack_context & ctx,std::size_t size=traits_type::minimum_size ())
```

AST · строки 43–61

```
45 Вызывает BOOST_ASSERT( traits_type::minimum_size() <= size)
46 Вызывает BOOST_ASSERT( traits_type::is_unbounded() || ( traits_type::maximum_size() >= size) )
48 Ветка препроцессора — #if defined(BOOST_COROUTINES_USE_MAP_STACK)
49   Объявляет — void * limit = ::mmap(0, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_STACK, -1, 0);
50   Если ( limit == MAP_FAILED )
50     Выбрасывает исключение — throw std::bad_alloc();
51   Ветка препроцессора — #else
52     Объявляет — void * limit = std::malloc( size);
53     Если ( ! limit)
53       Выбрасывает исключение — throw std::bad_alloc();
56 Записывает в ctx.size значение size
57 Записывает в ctx.sp значение static_cast< char * >( limit) + ctx.size
58 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
59   Записывает в ctx.valgrind_stack_id значение VALGRIND_STACK_REGISTER( ctx.sp, limit)
```

<a id="sym-1635447"></a>

## boost::coroutines::basic_standard_stack_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/standard_stack_allocator.hpp, строка 63 · function

```
void boost::coroutines::basic_standard_stack_allocator::deallocate(stack_context & ctx)
```

AST · строки 63–79

```
65 Вызывает BOOST_ASSERT( ctx.sp)
66 Вызывает BOOST_ASSERT( traits_type::minimum_size() <= ctx.size)
67 Вызывает BOOST_ASSERT( traits_type::is_unbounded() || ( traits_type::maximum_size() >= ctx.size) )
69 Ветка препроцессора — #if defined(BOOST_USE_VALGRIND)
70   Вызывает VALGRIND_STACK_DEREGISTER( ctx.valgrind_stack_id)
73 Объявляет — void * limit = static_cast< char * >( ctx.sp) - ctx.size;
74 Ветка препроцессора — #if defined(BOOST_COROUTINES_USE_MAP_STACK)
75   Вызывает munmap(limit, ctx.size)
76   Ветка препроцессора — #else
77     Вызывает std::free( limit)
```

<a id="sym-1635448"></a>

## boost::coroutines::basic_protected_stack_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/windows/protected_stack_allocator.hpp, строка 37 · function

```
void boost::coroutines::basic_protected_stack_allocator::allocate(stack_context & ctx,std::size_t size)
```

AST · строки 37–60

```
39 Вызывает BOOST_ASSERT( traits_type::minimum_size() <= size)
40 Вызывает BOOST_ASSERT( traits_type::is_unbounded() || ( traits_type::maximum_size() >= size) )
43 Объявляет — const std::size_t pages( static_cast< std::size_t >( std::floor( static_cast< float >( size) / traits_type::page_size() ) ) );
47 Вызывает BOOST_ASSERT_MSG( 2 <= pages, "at least two pages must fit into stack (one page is guard-page)")
48 Объявляет — const std::size_t size_ = pages * traits_type::page_size();
49 Вызывает BOOST_ASSERT( 0 != size && 0 != size_)
51 Объявляет — void * limit = ::VirtualAlloc( 0, size_, MEM_COMMIT, PAGE_READWRITE);
52 Если ( ! limit)
52   Выбрасывает исключение — throw std::bad_alloc();
54 Объявляет — DWORD old_options;
55 Вызывает BOOST_VERIFY( FALSE != ::VirtualProtect( limit, traits_type::page_size(), PAGE_READWRITE | PAGE_GUARD /*PAGE_NOACCESS*/, & old_options))
58 Записывает в ctx.size значение size_
59 Записывает в ctx.sp значение static_cast< char * >( limit) + ctx.size
```

<a id="sym-1635449"></a>

## boost::coroutines::basic_protected_stack_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine/windows/protected_stack_allocator.hpp, строка 62 · function

```
void boost::coroutines::basic_protected_stack_allocator::deallocate(stack_context & ctx)
```

AST · строки 62–70

```
64 Вызывает BOOST_ASSERT( ctx.sp)
65 Вызывает BOOST_ASSERT( traits_type::minimum_size() <= ctx.size)
66 Вызывает BOOST_ASSERT( traits_type::is_unbounded() || ( traits_type::maximum_size() >= ctx.size) )
68 Объявляет — void * limit = static_cast< char * >( ctx.sp) - ctx.size;
69 Вызывает ::VirtualFree( limit, 0, MEM_RELEASE)
```

<a id="sym-1635450"></a>

## boost::coroutines2::detail::create_control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/create_control_block.ipp, строка 31 · function

```
ControlBlock * boost::coroutines2::detail::create_control_block(StackAllocator && salloc,Fn && fn)
```

AST · строки 31–52

```
32 Объявляет — auto sctx = salloc.allocate();
34 Ветка препроцессора — #if defined(BOOST_NO_CXX11_CONSTEXPR) || defined(BOOST_NO_CXX11_STD_ALIGN)
35   Объявляет — void * sp = static_cast< char * >( sctx.sp) - sizeof( ControlBlock);
36   Объявляет — const std::size_t size = sctx.size - sizeof( ControlBlock);
37   Ветка препроцессора — #else
38     Объявляет — constexpr std::size_t func_alignment = 64;
39     Объявляет — constexpr std::size_t func_size = sizeof( ControlBlock);
41     Объявляет — void * sp = static_cast< char * >( sctx.sp) - func_size - func_alignment;
43     Объявляет — std::size_t space = func_size + func_alignment;
44     Записывает в sp значение std::align( func_alignment, func_size, sp, space)
45     Вызывает BOOST_ASSERT( nullptr != sp)
47     Объявляет — const std::size_t size = sctx.size - ( static_cast< char * >( sctx.sp) - static_cast< char * >( sp) );
50 Возвращает new ( sp) ControlBlock{ context::preallocated( sp, size, sctx), std::forward< StackAllocator >( salloc), std::forward< Fn >( fn) }
```

<a id="sym-1635451"></a>

## boost::coroutines2::detail::decay_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/decay_copy.hpp, строка 26 · function

```
std::decay<T>::type boost::coroutines2::detail::decay_copy(T && t)
```

AST · строки 26–28

```
27 Возвращает std::forward< T >( t)
```

<a id="sym-1635452"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 35 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::destroy(control_block * cb)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635483) · [вариант 2](symbols-1636.md#sym-1635494) · [вариант 3](symbols-1636.md#sym-1635503)

Употребления имени в той же области · [строка 140](symbols-1636.md#sym-1635488) · [строка 288](symbols-1636.md#sym-1635498) · [строка 416](symbols-1636.md#sym-1635507)

<a id="sym-1635453"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 38 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(context::preallocated,StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635485) · [вариант 2](symbols-1636.md#sym-1635496) · [вариант 3](symbols-1636.md#sym-1635505)

<a id="sym-1635454"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 40 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(typename push_coroutine<T>::control_block *,boost::context::fiber &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635486)

<a id="sym-1635455"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::~control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 42 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::~control_block()
```

[Разбор связанной реализации](symbols-1636.md#sym-1635487)

<a id="sym-1635456"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 44 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(control_block &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635457"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 45 · prototype

```
control_block & boost::coroutines2::detail::pull_coroutine::control_block::operator =(control_block &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635458"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 47 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::deallocate()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635488) · [вариант 2](symbols-1636.md#sym-1635498) · [вариант 3](symbols-1636.md#sym-1635507)

<a id="sym-1635459"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 49 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::resume()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635489) · [вариант 2](symbols-1636.md#sym-1635499) · [вариант 3](symbols-1636.md#sym-1635508)

<a id="sym-1635460"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 51 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::set(T const &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635490)

<a id="sym-1635461"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 52 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::set(T &&)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635491)

<a id="sym-1635462"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 54 · prototype

```
T & boost::coroutines2::detail::pull_coroutine::control_block::get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635492) · [вариант 2](symbols-1636.md#sym-1635501)

<a id="sym-1635463"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 56 · prototype

```
bool boost::coroutines2::detail::pull_coroutine::control_block::valid() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635493) · [вариант 2](symbols-1636.md#sym-1635502) · [вариант 3](symbols-1636.md#sym-1635509)

<a id="sym-1635464"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::holder::holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 64 · function

```
boost::coroutines2::detail::pull_coroutine::control_block::holder::holder(T & t_)
```

AST · строки 64–66

```
64 Инициализирует — : t{ t_ }
65 Пустое тело функции.
```

<a id="sym-1635465"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 76 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::destroy(control_block * cb)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635483) · [вариант 2](symbols-1636.md#sym-1635494) · [вариант 3](symbols-1636.md#sym-1635503)

Употребления имени в той же области · [строка 140](symbols-1636.md#sym-1635488) · [строка 288](symbols-1636.md#sym-1635498) · [строка 416](symbols-1636.md#sym-1635507)

<a id="sym-1635466"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 79 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(context::preallocated,StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635485) · [вариант 2](symbols-1636.md#sym-1635496) · [вариант 3](symbols-1636.md#sym-1635505)

<a id="sym-1635467"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 81 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(typename push_coroutine<T &>::control_block *,boost::context::fiber &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635497)

<a id="sym-1635468"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 83 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(control_block &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635469"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 84 · prototype

```
control_block & boost::coroutines2::detail::pull_coroutine::control_block::operator =(control_block &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635470"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 86 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::deallocate()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635488) · [вариант 2](symbols-1636.md#sym-1635498) · [вариант 3](symbols-1636.md#sym-1635507)

<a id="sym-1635471"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 88 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::resume()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635489) · [вариант 2](symbols-1636.md#sym-1635499) · [вариант 3](symbols-1636.md#sym-1635508)

<a id="sym-1635472"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 90 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::set(T &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635500)

<a id="sym-1635473"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 92 · prototype

```
T & boost::coroutines2::detail::pull_coroutine::control_block::get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635492) · [вариант 2](symbols-1636.md#sym-1635501)

<a id="sym-1635474"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 94 · prototype

```
bool boost::coroutines2::detail::pull_coroutine::control_block::valid() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635493) · [вариант 2](symbols-1636.md#sym-1635502) · [вариант 3](symbols-1636.md#sym-1635509)

<a id="sym-1635475"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 103 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::destroy(control_block * cb)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635483) · [вариант 2](symbols-1636.md#sym-1635494) · [вариант 3](symbols-1636.md#sym-1635503)

Употребления имени в той же области · [строка 140](symbols-1636.md#sym-1635488) · [строка 288](symbols-1636.md#sym-1635498) · [строка 416](symbols-1636.md#sym-1635507)

<a id="sym-1635476"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 106 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(context::preallocated,StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635485) · [вариант 2](symbols-1636.md#sym-1635496) · [вариант 3](symbols-1636.md#sym-1635505)

<a id="sym-1635477"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 108 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(push_coroutine<void>::control_block *,boost::context::fiber &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635506)

<a id="sym-1635478"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 110 · prototype

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(control_block &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635479"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 111 · prototype

```
control_block & boost::coroutines2::detail::pull_coroutine::control_block::operator =(control_block &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635480"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 113 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::deallocate()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635488) · [вариант 2](symbols-1636.md#sym-1635498) · [вариант 3](symbols-1636.md#sym-1635507)

<a id="sym-1635481"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 115 · prototype

```
void boost::coroutines2::detail::pull_coroutine::control_block::resume()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635489) · [вариант 2](symbols-1636.md#sym-1635499) · [вариант 3](symbols-1636.md#sym-1635508)

<a id="sym-1635482"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.hpp, строка 117 · prototype

```
bool boost::coroutines2::detail::pull_coroutine::control_block::valid() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635493) · [вариант 2](symbols-1636.md#sym-1635502) · [вариант 3](symbols-1636.md#sym-1635509)

<a id="sym-1635483"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 36 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::destroy(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 36–42

```
37 Объявляет — boost::context::fiber c = std::move( cb->c);
39 Вызывает cb->~control_block()
41 Обновляет cb->state операцией |= с state_t::destroy
```

<a id="sym-1635484"></a>

## boost::coroutines2::detail::__anon806220280102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 50 · function

```
boost::coroutines2::detail::__anon806220280102()
```

Лямбда AST с фрагментами · строки 50–75

```
50 Захват лямбды — [this]
52 Объявляет — typename push_coroutine< T >::control_block synthesized_cb{ this, c };
53 Объявляет — push_coroutine< T > synthesized{ & synthesized_cb };
54 Записывает в other значение & synthesized_cb
55 Если ( state_t::none == ( state & state_t::destroy) )
56   Защищённый блок — try
57     Объявляет — auto fn = std::move( fn_);
59     Вызывает fn( synthesized)
60     Обработчик исключения — catch ( boost::context::detail::forced_unwind const&)
61       Выбрасывает исключение — throw;
62       Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
63     Обработчик исключения — catch ( abi::__forced_unwind const&)
64       Выбрасывает исключение — throw;
65       Операция — #endif
66     Обработчик исключения — catch (...)
68       Записывает в except значение std::current_exception()
72 Обновляет state операцией |= с state_t::complete
74 Возвращает std::move( other->c).resume()
```

<a id="sym-1635485"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 46 · function

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(context::preallocated palloc,StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 46–115

```
111 Записывает в c значение std::move( c).resume()
112 Если ( except)
113   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635486"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 118 · function

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(typename push_coroutine<T>::control_block * cb,boost::context::fiber & c_)
```

Границы Ctags · строки 118–126

```
125 Пустое тело функции.
```

<a id="sym-1635487"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::~control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 129 · function

```
boost::coroutines2::detail::pull_coroutine::control_block::~control_block()
```

Границы Ctags · строки 129–134

```
131 Если ( bvalid)
132   Вызывает reinterpret_cast< T * >( std::addressof( storage) )->~T()
```

<a id="sym-1635488"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 138 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::deallocate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 138–142

```
139 Если ( state_t::none != ( state & state_t::unwind) )
140   Вызывает destroy( this)
```

<a id="sym-1635489"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 146 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::resume()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 146–151

```
147 Записывает в c значение std::move( c).resume()
148 Если ( except)
149   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635490"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 155 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::set(T const & t)
```

Границы Ctags · строки 155–162

```
157 Если ( bvalid)
158   Вызывает reinterpret_cast< T * >( std::addressof( storage) )->~T()
160 Операция — ::new ( static_cast< void * >( std::addressof( storage) ) ) T( t)
161 Записывает в bvalid значение true
```

<a id="sym-1635491"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 166 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::set(T && t)
```

Границы Ctags · строки 166–173

```
168 Если ( bvalid)
169   Вызывает reinterpret_cast< T * >( std::addressof( storage) )->~T()
171 Операция — ::new ( static_cast< void * >( std::addressof( storage) ) ) T( std::move( t) )
172 Записывает в bvalid значение true
```

<a id="sym-1635492"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 177 · function

```
T & boost::coroutines2::detail::pull_coroutine::control_block::get()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 177–179

```
178 Возвращает * reinterpret_cast< T * >( std::addressof( storage) )
```

<a id="sym-1635493"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 183 · function

```
bool boost::coroutines2::detail::pull_coroutine::control_block::valid() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 183–185

```
184 Возвращает nullptr != other && state_t::none == ( state & state_t::complete) && bvalid
```

<a id="sym-1635494"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 192 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::destroy(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 192–198

```
193 Объявляет — boost::context::fiber c = std::move( cb->c);
195 Вызывает cb->~control_block()
197 Обновляет cb->state операцией |= с state_t::destroy
```

<a id="sym-1635495"></a>

## boost::coroutines2::detail::__anon806220280202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 206 · function

```
boost::coroutines2::detail::__anon806220280202()
```

Лямбда AST с фрагментами · строки 206–231

```
206 Захват лямбды — [this]
208 Объявляет — typename push_coroutine< T & >::control_block synthesized_cb{ this, c };
209 Объявляет — push_coroutine< T & > synthesized{ & synthesized_cb };
210 Записывает в other значение & synthesized_cb
211 Если ( state_t::none == ( state & state_t::destroy) )
212   Защищённый блок — try
213     Объявляет — auto fn = std::move( fn_);
215     Вызывает fn( synthesized)
216     Обработчик исключения — catch ( boost::context::detail::forced_unwind const&)
217       Выбрасывает исключение — throw;
218       Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
219     Обработчик исключения — catch ( abi::__forced_unwind const&)
220       Выбрасывает исключение — throw;
221       Операция — #endif
222     Обработчик исключения — catch (...)
224       Записывает в except значение std::current_exception()
228 Обновляет state операцией |= с state_t::complete
230 Возвращает std::move( other->c).resume()
```

<a id="sym-1635496"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 202 · function

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(context::preallocated palloc,StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 202–271

```
267 Записывает в c значение std::move( c).resume()
268 Если ( except)
269   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635497"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 274 · function

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(typename push_coroutine<T &>::control_block * cb,boost::context::fiber & c_)
```

Границы Ctags · строки 274–282

```
281 Пустое тело функции.
```

<a id="sym-1635498"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 286 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::deallocate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 286–290

```
287 Если ( state_t::none != ( state & state_t::unwind) )
288   Вызывает destroy( this)
```

<a id="sym-1635499"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 294 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::resume()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 294–299

```
295 Записывает в c значение std::move( c).resume()
296 Если ( except)
297   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635500"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 303 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::set(T & t)
```

Границы Ctags · строки 303–306

```
304 Операция — ::new ( static_cast< void * >( std::addressof( storage) ) ) holder{ t }
305 Записывает в bvalid значение true
```

<a id="sym-1635501"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 310 · function

```
T & boost::coroutines2::detail::pull_coroutine::control_block::get()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 310–312

```
311 Возвращает reinterpret_cast< holder * >( std::addressof( storage) )->t
```

<a id="sym-1635502"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 316 · function

```
bool boost::coroutines2::detail::pull_coroutine::control_block::valid() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 316–318

```
317 Возвращает nullptr != other && state_t::none == ( state & state_t::complete) && bvalid
```

<a id="sym-1635503"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 325 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::destroy(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 325–331

```
326 Объявляет — boost::context::fiber c = std::move( cb->c);
328 Вызывает cb->~control_block()
330 Обновляет cb->state операцией |= с state_t::destroy
```

<a id="sym-1635504"></a>

## boost::coroutines2::detail::__anon806220280302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 338 · function

```
boost::coroutines2::detail::__anon806220280302()
```

Лямбда AST с фрагментами · строки 338–363

```
338 Захват лямбды — [this]
340 Объявляет — typename push_coroutine< void >::control_block synthesized_cb{ this, c };
341 Объявляет — push_coroutine< void > synthesized{ & synthesized_cb };
342 Записывает в other значение & synthesized_cb
343 Если ( state_t::none == ( state & state_t::destroy) )
344   Защищённый блок — try
345     Объявляет — auto fn = std::move( fn_);
347     Вызывает fn( synthesized)
348     Обработчик исключения — catch ( boost::context::detail::forced_unwind const&)
349       Выбрасывает исключение — throw;
350       Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
351     Обработчик исключения — catch ( abi::__forced_unwind const&)
352       Выбрасывает исключение — throw;
353       Операция — #endif
354     Обработчик исключения — catch (...)
356       Записывает в except значение std::current_exception()
360 Обновляет state операцией |= с state_t::complete
362 Возвращает std::move( other->c).resume()
```

<a id="sym-1635505"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 334 · function

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(context::preallocated palloc,StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 334–401

```
397 Записывает в c значение std::move( c).resume()
398 Если ( except)
399   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635506"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 404 · function

```
boost::coroutines2::detail::pull_coroutine::control_block::control_block(push_coroutine<void>::control_block * cb,boost::context::fiber & c_)
```

Границы Ctags · строки 404–410

```
409 Пустое тело функции.
```

<a id="sym-1635507"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 414 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::deallocate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 414–418

```
415 Если ( state_t::none != ( state & state_t::unwind) )
416   Вызывает destroy( this)
```

<a id="sym-1635508"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 422 · function

```
void boost::coroutines2::detail::pull_coroutine::control_block::resume()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 422–427

```
423 Записывает в c значение std::move( c).resume()
424 Если ( except)
425   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635509"></a>

## boost::coroutines2::detail::pull_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_control_block_cc.ipp, строка 431 · function

```
bool boost::coroutines2::detail::pull_coroutine::control_block::valid() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 431–433

```
432 Возвращает nullptr != other && state_t::none == ( state & state_t::complete)
```

<a id="sym-1635510"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 37 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(control_block *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635573) · [вариант 2](symbols-1636.md#sym-1635583) · [вариант 3](symbols-1636.md#sym-1635593)

<a id="sym-1635511"></a>

## boost::coroutines2::detail::pull_coroutine::has_result_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 39 · prototype

```
bool boost::coroutines2::detail::pull_coroutine::has_result_() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635574) · [вариант 2](symbols-1636.md#sym-1635584)

<a id="sym-1635512"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 45 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635575) · [вариант 2](symbols-1636.md#sym-1635585) · [вариант 3](symbols-1636.md#sym-1635594)

<a id="sym-1635513"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 48 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635576) · [вариант 2](symbols-1636.md#sym-1635586) · [вариант 3](symbols-1636.md#sym-1635595)

<a id="sym-1635514"></a>

## boost::coroutines2::detail::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 50 · prototype

```
boost::coroutines2::detail::pull_coroutine::~pull_coroutine()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635577) · [вариант 2](symbols-1636.md#sym-1635587) · [вариант 3](symbols-1636.md#sym-1635596)

<a id="sym-1635515"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 52 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine const &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635516"></a>

## boost::coroutines2::detail::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 53 · prototype

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator =(pull_coroutine const &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635517"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 55 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635578) · [вариант 2](symbols-1636.md#sym-1635588) · [вариант 3](symbols-1636.md#sym-1635597)

<a id="sym-1635518"></a>

## boost::coroutines2::detail::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 57 · function

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator =(pull_coroutine && other)
```

Границы Ctags · строки 57–60

```
58 Вызывает std::swap( cb_, other.cb_)
59 Возвращает * this
```

<a id="sym-1635519"></a>

## boost::coroutines2::detail::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 62 · prototype

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635520"></a>

## boost::coroutines2::detail::pull_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 64 · prototype

```
boost::coroutines2::detail::pull_coroutine::operator bool() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635580) · [вариант 2](symbols-1636.md#sym-1635590) · [вариант 3](symbols-1636.md#sym-1635599)

<a id="sym-1635521"></a>

## boost::coroutines2::detail::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 66 · prototype

```
bool boost::coroutines2::detail::pull_coroutine::operator !() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635581) · [вариант 2](symbols-1636.md#sym-1635591) · [вариант 3](symbols-1636.md#sym-1635600)

<a id="sym-1635522"></a>

## boost::coroutines2::detail::pull_coroutine::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 68 · prototype

```
T boost::coroutines2::detail::pull_coroutine::get()
```

[Разбор связанной реализации](symbols-1636.md#sym-1635582)

<a id="sym-1635523"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::fetch_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 74 · function

```
void boost::coroutines2::detail::pull_coroutine::iterator::fetch_()
```

AST · строки 74–80

```
75 Вызывает BOOST_ASSERT( nullptr != c_)
76 Если ( ! ( * c_) )
77   Записывает в c_ значение nullptr
78   Завершает вызов без значения
```

<a id="sym-1635524"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::increment_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 82 · function

```
void boost::coroutines2::detail::pull_coroutine::iterator::increment_()
```

AST · строки 82–87

```
83 Вызывает BOOST_ASSERT( nullptr != c_)
84 Вызывает BOOST_ASSERT( * c_)
85 Вызывает ( * c_)()
86 Вызывает fetch_()
```

<a id="sym-1635525"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 99 · prototype

```
boost::coroutines2::detail::pull_coroutine::iterator::iterator()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1635526"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 101 · function

```
boost::coroutines2::detail::pull_coroutine::iterator::iterator(pull_coroutine<T> * c)
```

AST · строки 101–104

```
101 Инициализирует — : c_{ c }
103 Вызывает fetch_()
```

<a id="sym-1635527"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 106 · function

```
bool boost::coroutines2::detail::pull_coroutine::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда other.c_ и правого операнда c_.

AST · строки 106–108

```
107 Возвращает other.c_ == c_
```

<a id="sym-1635528"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 110 · function

```
bool boost::coroutines2::detail::pull_coroutine::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда other.c_ и правого операнда c_.

AST · строки 110–112

```
111 Возвращает other.c_ != c_
```

<a id="sym-1635529"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 114 · function

```
iterator & boost::coroutines2::detail::pull_coroutine::iterator::operator ++()
```

Границы Ctags · строки 114–117

```
115 Вызывает increment_()
116 Возвращает * this
```

<a id="sym-1635530"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 119 · function

```
void boost::coroutines2::detail::pull_coroutine::iterator::operator ++(int)
```

Передаёт управление increment_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
120 Вызывает increment_()
```

<a id="sym-1635531"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 123 · function

```
reference_t boost::coroutines2::detail::pull_coroutine::iterator::operator *() const
```

Возвращает результат c_->cb_->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–125

```
124 Возвращает c_->cb_->get()
```

<a id="sym-1635532"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 127 · function

```
pointer_t boost::coroutines2::detail::pull_coroutine::iterator::operator ->() const
```

AST · строки 127–129

```
128 Возвращает std::addressof( c_->cb_->get() )
```

<a id="sym-1635533"></a>

## boost::coroutines2::detail::pull_coroutine::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 134 · function

```
iterator boost::coroutines2::detail::pull_coroutine::begin()
```

AST · строки 134–134

```
134 Возвращает iterator (this)
```

<a id="sym-1635534"></a>

## boost::coroutines2::detail::pull_coroutine::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 135 · function

```
iterator boost::coroutines2::detail::pull_coroutine::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает iterator()
```

<a id="sym-1635535"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 148 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(control_block *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635573) · [вариант 2](symbols-1636.md#sym-1635583) · [вариант 3](symbols-1636.md#sym-1635593)

<a id="sym-1635536"></a>

## boost::coroutines2::detail::pull_coroutine::has_result_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 150 · prototype

```
bool boost::coroutines2::detail::pull_coroutine::has_result_() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635574) · [вариант 2](symbols-1636.md#sym-1635584)

<a id="sym-1635537"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 156 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635575) · [вариант 2](symbols-1636.md#sym-1635585) · [вариант 3](symbols-1636.md#sym-1635594)

<a id="sym-1635538"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 159 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635576) · [вариант 2](symbols-1636.md#sym-1635586) · [вариант 3](symbols-1636.md#sym-1635595)

<a id="sym-1635539"></a>

## boost::coroutines2::detail::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 161 · prototype

```
boost::coroutines2::detail::pull_coroutine::~pull_coroutine()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635577) · [вариант 2](symbols-1636.md#sym-1635587) · [вариант 3](symbols-1636.md#sym-1635596)

<a id="sym-1635540"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 163 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine const &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635541"></a>

## boost::coroutines2::detail::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 164 · prototype

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator =(pull_coroutine const &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635542"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 166 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635578) · [вариант 2](symbols-1636.md#sym-1635588) · [вариант 3](symbols-1636.md#sym-1635597)

<a id="sym-1635543"></a>

## boost::coroutines2::detail::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 168 · function

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator =(pull_coroutine && other)
```

Границы Ctags · строки 168–171

```
169 Вызывает std::swap( cb_, other.cb_)
170 Возвращает * this
```

<a id="sym-1635544"></a>

## boost::coroutines2::detail::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 173 · prototype

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635545"></a>

## boost::coroutines2::detail::pull_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 175 · prototype

```
boost::coroutines2::detail::pull_coroutine::operator bool() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635580) · [вариант 2](symbols-1636.md#sym-1635590) · [вариант 3](symbols-1636.md#sym-1635599)

<a id="sym-1635546"></a>

## boost::coroutines2::detail::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 177 · prototype

```
bool boost::coroutines2::detail::pull_coroutine::operator !() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635581) · [вариант 2](symbols-1636.md#sym-1635591) · [вариант 3](symbols-1636.md#sym-1635600)

<a id="sym-1635547"></a>

## boost::coroutines2::detail::pull_coroutine::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 179 · prototype

```
T & boost::coroutines2::detail::pull_coroutine::get()
```

[Разбор связанной реализации](symbols-1636.md#sym-1635592)

<a id="sym-1635548"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::fetch_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 185 · function

```
void boost::coroutines2::detail::pull_coroutine::iterator::fetch_()
```

AST · строки 185–191

```
186 Вызывает BOOST_ASSERT( nullptr != c_)
187 Если ( ! ( * c_) )
188   Записывает в c_ значение nullptr
189   Завершает вызов без значения
```

<a id="sym-1635549"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::increment_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 193 · function

```
void boost::coroutines2::detail::pull_coroutine::iterator::increment_()
```

AST · строки 193–198

```
194 Вызывает BOOST_ASSERT( nullptr != c_)
195 Вызывает BOOST_ASSERT( * c_)
196 Вызывает ( * c_)()
197 Вызывает fetch_()
```

<a id="sym-1635550"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 210 · prototype

```
boost::coroutines2::detail::pull_coroutine::iterator::iterator()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1635551"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 212 · function

```
boost::coroutines2::detail::pull_coroutine::iterator::iterator(pull_coroutine<T &> * c)
```

AST · строки 212–215

```
212 Инициализирует — : c_{ c }
214 Вызывает fetch_()
```

<a id="sym-1635552"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 217 · function

```
bool boost::coroutines2::detail::pull_coroutine::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда other.c_ и правого операнда c_.

AST · строки 217–219

```
218 Возвращает other.c_ == c_
```

<a id="sym-1635553"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 221 · function

```
bool boost::coroutines2::detail::pull_coroutine::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда other.c_ и правого операнда c_.

AST · строки 221–223

```
222 Возвращает other.c_ != c_
```

<a id="sym-1635554"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 225 · function

```
iterator & boost::coroutines2::detail::pull_coroutine::iterator::operator ++()
```

Границы Ctags · строки 225–228

```
226 Вызывает increment_()
227 Возвращает * this
```

<a id="sym-1635555"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 230 · function

```
void boost::coroutines2::detail::pull_coroutine::iterator::operator ++(int)
```

Передаёт управление increment_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–232

```
231 Вызывает increment_()
```

<a id="sym-1635556"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 234 · function

```
reference_t boost::coroutines2::detail::pull_coroutine::iterator::operator *() const
```

Возвращает результат c_->cb_->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–236

```
235 Возвращает c_->cb_->get()
```

<a id="sym-1635557"></a>

## boost::coroutines2::detail::pull_coroutine::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 238 · function

```
pointer_t boost::coroutines2::detail::pull_coroutine::iterator::operator ->() const
```

AST · строки 238–240

```
239 Возвращает std::addressof( c_->cb_->get() )
```

<a id="sym-1635558"></a>

## boost::coroutines2::detail::pull_coroutine::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 245 · function

```
iterator boost::coroutines2::detail::pull_coroutine::begin()
```

AST · строки 245–245

```
245 Возвращает iterator (this)
```

<a id="sym-1635559"></a>

## boost::coroutines2::detail::pull_coroutine::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 246 · function

```
iterator boost::coroutines2::detail::pull_coroutine::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает iterator()
```

<a id="sym-1635560"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 259 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(control_block *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635573) · [вариант 2](symbols-1636.md#sym-1635583) · [вариант 3](symbols-1636.md#sym-1635593)

<a id="sym-1635561"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 265 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635575) · [вариант 2](symbols-1636.md#sym-1635585) · [вариант 3](symbols-1636.md#sym-1635594)

<a id="sym-1635562"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 268 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635576) · [вариант 2](symbols-1636.md#sym-1635586) · [вариант 3](symbols-1636.md#sym-1635595)

<a id="sym-1635563"></a>

## boost::coroutines2::detail::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 270 · prototype

```
boost::coroutines2::detail::pull_coroutine::~pull_coroutine()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635577) · [вариант 2](symbols-1636.md#sym-1635587) · [вариант 3](symbols-1636.md#sym-1635596)

<a id="sym-1635564"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 272 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine const &)
```

Явное объявление · строки 272–272

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635565"></a>

## boost::coroutines2::detail::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 273 · prototype

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator =(pull_coroutine const &)
```

Явное объявление · строки 273–273

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635566"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 275 · prototype

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635578) · [вариант 2](symbols-1636.md#sym-1635588) · [вариант 3](symbols-1636.md#sym-1635597)

<a id="sym-1635567"></a>

## boost::coroutines2::detail::pull_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 277 · function

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator =(pull_coroutine && other)
```

Границы Ctags · строки 277–280

```
278 Вызывает std::swap( cb_, other.cb_)
279 Возвращает * this
```

<a id="sym-1635568"></a>

## boost::coroutines2::detail::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 282 · prototype

```
pull_coroutine & boost::coroutines2::detail::pull_coroutine::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635569"></a>

## boost::coroutines2::detail::pull_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 284 · prototype

```
boost::coroutines2::detail::pull_coroutine::operator bool() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635580) · [вариант 2](symbols-1636.md#sym-1635590) · [вариант 3](symbols-1636.md#sym-1635599)

<a id="sym-1635570"></a>

## boost::coroutines2::detail::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 286 · prototype

```
bool boost::coroutines2::detail::pull_coroutine::operator !() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635581) · [вариант 2](symbols-1636.md#sym-1635591) · [вариант 3](symbols-1636.md#sym-1635600)

<a id="sym-1635571"></a>

## boost::coroutines2::detail::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 293 · function

```
pull_coroutine<T>::iterator boost::coroutines2::detail::begin(pull_coroutine<T> & c)
```

AST с фрагментами · строки 293–295

```
294 Возвращает typename pull_coroutine< T >::iterator( & c)
```

<a id="sym-1635572"></a>

## boost::coroutines2::detail::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.hpp, строка 299 · function

```
pull_coroutine<T>::iterator boost::coroutines2::detail::end(pull_coroutine<T> &)
```

AST с фрагментами · строки 299–301

```
300 Возвращает typename pull_coroutine< T >::iterator()
```

<a id="sym-1635573"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 33 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 33–35

```
33 Инициализирует — : cb_{ cb }
34 Пустое тело функции.
```

<a id="sym-1635574"></a>

## boost::coroutines2::detail::pull_coroutine::has_result_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 39 · function

```
bool boost::coroutines2::detail::pull_coroutine::has_result_() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

Результат определяет оператор != для левого операнда nullptr и правого операнда cb_->other->t.

AST · строки 39–41

```
40 Возвращает nullptr != cb_->other->t
```

<a id="sym-1635575"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 47 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 47–49

```
47 Инициализирует — : pull_coroutine{ default_stack(), std::forward< Fn >( fn) }
48 Пустое тело функции.
```

<a id="sym-1635576"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 53 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 53–59

```
53 Инициализирует — : cb_{ create_control_block< control_block >( std::forward< StackAllocator >( salloc), std::forward< Fn >( fn) ) }
55 Если ( ! cb_->valid() )
56   Вызывает cb_->deallocate()
57   Записывает в cb_ значение nullptr
```

<a id="sym-1635577"></a>

## boost::coroutines2::detail::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 62 · function

```
boost::coroutines2::detail::pull_coroutine::~pull_coroutine()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 62–66

```
63 Если ( nullptr != cb_)
64   Вызывает cb_->deallocate()
```

<a id="sym-1635578"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 69 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 69–72

```
69 Инициализирует — : cb_{ nullptr }
71 Вызывает std::swap( cb_, other.cb_)
```

<a id="sym-1635579"></a>

## boost::coroutines2::detail::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 76 · function

```
pull_coroutine<T> & boost::coroutines2::detail::pull_coroutine::operator ()()
```

AST · строки 76–79

```
77 Вызывает cb_->resume()
78 Возвращает * this
```

<a id="sym-1635580"></a>

## boost::coroutines2::detail::pull_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 82 · function

```
boost::coroutines2::detail::pull_coroutine::operator bool() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

Границы Ctags · строки 82–84

```
83 Возвращает nullptr != cb_ && cb_->valid()
```

<a id="sym-1635581"></a>

## boost::coroutines2::detail::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 88 · function

```
bool boost::coroutines2::detail::pull_coroutine::operator !() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 88–90

```
89 Возвращает nullptr == cb_ || ! cb_->valid()
```

<a id="sym-1635582"></a>

## boost::coroutines2::detail::pull_coroutine::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 94 · function

```
T boost::coroutines2::detail::pull_coroutine::get()
```

AST · строки 94–96

```
95 Возвращает std::move( cb_->get() )
```

<a id="sym-1635583"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 102 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 102–104

```
102 Инициализирует — : cb_{ cb }
103 Пустое тело функции.
```

<a id="sym-1635584"></a>

## boost::coroutines2::detail::pull_coroutine::has_result_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 108 · function

```
bool boost::coroutines2::detail::pull_coroutine::has_result_() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

Результат определяет оператор != для левого операнда nullptr и правого операнда cb_->other->t.

AST · строки 108–110

```
109 Возвращает nullptr != cb_->other->t
```

<a id="sym-1635585"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 116 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 116–118

```
116 Инициализирует — : pull_coroutine{ default_stack(), std::forward< Fn >( fn) }
117 Пустое тело функции.
```

<a id="sym-1635586"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 122 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 122–128

```
122 Инициализирует — : cb_{ create_control_block< control_block >( std::forward< StackAllocator >( salloc), std::forward< Fn >( fn) ) }
124 Если ( ! cb_->valid() )
125   Вызывает cb_->deallocate()
126   Записывает в cb_ значение nullptr
```

<a id="sym-1635587"></a>

## boost::coroutines2::detail::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 131 · function

```
boost::coroutines2::detail::pull_coroutine::~pull_coroutine()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 131–135

```
132 Если ( nullptr != cb_)
133   Вызывает cb_->deallocate()
```

<a id="sym-1635588"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 138 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 138–141

```
138 Инициализирует — : cb_{ nullptr }
140 Вызывает std::swap( cb_, other.cb_)
```

<a id="sym-1635589"></a>

## boost::coroutines2::detail::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 145 · function

```
pull_coroutine<T &> & boost::coroutines2::detail::pull_coroutine::operator ()()
```

AST · строки 145–148

```
146 Вызывает cb_->resume()
147 Возвращает * this
```

<a id="sym-1635590"></a>

## boost::coroutines2::detail::pull_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 151 · function

```
boost::coroutines2::detail::pull_coroutine::operator bool() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

Границы Ctags · строки 151–153

```
152 Возвращает nullptr != cb_ && cb_->valid()
```

<a id="sym-1635591"></a>

## boost::coroutines2::detail::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 157 · function

```
bool boost::coroutines2::detail::pull_coroutine::operator !() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 157–159

```
158 Возвращает nullptr == cb_ || ! cb_->valid()
```

<a id="sym-1635592"></a>

## boost::coroutines2::detail::pull_coroutine::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 163 · function

```
T & boost::coroutines2::detail::pull_coroutine::get()
```

Возвращает результат cb_->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает cb_->get()
```

<a id="sym-1635593"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 171 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 171–173

```
171 Инициализирует — : cb_{ cb }
172 Пустое тело функции.
```

<a id="sym-1635594"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 178 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 178–180

```
178 Инициализирует — : pull_coroutine{ default_stack(), std::forward< Fn >( fn) }
179 Пустое тело функции.
```

<a id="sym-1635595"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 183 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 183–189

```
183 Инициализирует — : cb_{ create_control_block< control_block >( std::forward< StackAllocator >( salloc), std::forward< Fn >( fn) ) }
185 Если ( ! cb_->valid() )
186   Вызывает cb_->deallocate()
187   Записывает в cb_ значение nullptr
```

<a id="sym-1635596"></a>

## boost::coroutines2::detail::pull_coroutine::~pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 192 · function

```
boost::coroutines2::detail::pull_coroutine::~pull_coroutine()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 192–196

```
193 Если ( nullptr != cb_)
194   Вызывает cb_->deallocate()
```

<a id="sym-1635597"></a>

## boost::coroutines2::detail::pull_coroutine::pull_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 199 · function

```
boost::coroutines2::detail::pull_coroutine::pull_coroutine(pull_coroutine && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 199–202

```
199 Инициализирует — : cb_{ nullptr }
201 Вызывает std::swap( cb_, other.cb_)
```

<a id="sym-1635598"></a>

## boost::coroutines2::detail::pull_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 206 · function

```
pull_coroutine<void> & boost::coroutines2::detail::pull_coroutine::operator ()()
```

AST · строки 206–209

```
207 Вызывает cb_->resume()
208 Возвращает * this
```

<a id="sym-1635599"></a>

## boost::coroutines2::detail::pull_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 212 · function

```
boost::coroutines2::detail::pull_coroutine::operator bool() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

Границы Ctags · строки 212–214

```
213 Возвращает nullptr != cb_ && cb_->valid()
```

<a id="sym-1635600"></a>

## boost::coroutines2::detail::pull_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/pull_coroutine.ipp, строка 218 · function

```
bool boost::coroutines2::detail::pull_coroutine::operator !() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PULL_COROUTINE_IPP
```

AST · строки 218–220

```
219 Возвращает nullptr == cb_ || ! cb_->valid()
```

<a id="sym-1635601"></a>

## boost::coroutines2::detail::push_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 32 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::destroy(control_block * cb)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635626) · [вариант 2](symbols-1636.md#sym-1635634) · [вариант 3](symbols-1636.md#sym-1635641)

Употребления имени в той же области · [строка 127](symbols-1636.md#sym-1635630) · [строка 259](symbols-1636.md#sym-1635638) · [строка 377](symbols-1636.md#sym-1635645)

<a id="sym-1635602"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 35 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(context::preallocated,StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635628) · [вариант 2](symbols-1636.md#sym-1635636) · [вариант 3](symbols-1636.md#sym-1635643)

<a id="sym-1635603"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 37 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(typename pull_coroutine<T>::control_block *,boost::context::fiber &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635629)

<a id="sym-1635604"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 39 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(control_block &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635605"></a>

## boost::coroutines2::detail::push_coroutine::control_block::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 40 · prototype

```
control_block & boost::coroutines2::detail::push_coroutine::control_block::operator =(control_block &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635606"></a>

## boost::coroutines2::detail::push_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 42 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::deallocate()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635630) · [вариант 2](symbols-1636.md#sym-1635638) · [вариант 3](symbols-1636.md#sym-1635645)

<a id="sym-1635607"></a>

## boost::coroutines2::detail::push_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 44 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::resume(T const &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635631)

<a id="sym-1635608"></a>

## boost::coroutines2::detail::push_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 46 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::resume(T &&)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635632)

<a id="sym-1635609"></a>

## boost::coroutines2::detail::push_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 48 · prototype

```
bool boost::coroutines2::detail::push_coroutine::control_block::valid() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635633) · [вариант 2](symbols-1636.md#sym-1635640) · [вариант 3](symbols-1636.md#sym-1635647)

<a id="sym-1635610"></a>

## boost::coroutines2::detail::push_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 58 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::destroy(control_block * cb)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635626) · [вариант 2](symbols-1636.md#sym-1635634) · [вариант 3](symbols-1636.md#sym-1635641)

Употребления имени в той же области · [строка 127](symbols-1636.md#sym-1635630) · [строка 259](symbols-1636.md#sym-1635638) · [строка 377](symbols-1636.md#sym-1635645)

<a id="sym-1635611"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 61 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(context::preallocated,StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635628) · [вариант 2](symbols-1636.md#sym-1635636) · [вариант 3](symbols-1636.md#sym-1635643)

<a id="sym-1635612"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 63 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(typename pull_coroutine<T &>::control_block *,boost::context::fiber &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635637)

<a id="sym-1635613"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 65 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(control_block &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635614"></a>

## boost::coroutines2::detail::push_coroutine::control_block::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 66 · prototype

```
control_block & boost::coroutines2::detail::push_coroutine::control_block::operator =(control_block &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635615"></a>

## boost::coroutines2::detail::push_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 68 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::deallocate()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635630) · [вариант 2](symbols-1636.md#sym-1635638) · [вариант 3](symbols-1636.md#sym-1635645)

<a id="sym-1635616"></a>

## boost::coroutines2::detail::push_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 70 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::resume(T &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635639)

<a id="sym-1635617"></a>

## boost::coroutines2::detail::push_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 72 · prototype

```
bool boost::coroutines2::detail::push_coroutine::control_block::valid() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635633) · [вариант 2](symbols-1636.md#sym-1635640) · [вариант 3](symbols-1636.md#sym-1635647)

<a id="sym-1635618"></a>

## boost::coroutines2::detail::push_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 81 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::destroy(control_block * cb)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635626) · [вариант 2](symbols-1636.md#sym-1635634) · [вариант 3](symbols-1636.md#sym-1635641)

Употребления имени в той же области · [строка 127](symbols-1636.md#sym-1635630) · [строка 259](symbols-1636.md#sym-1635638) · [строка 377](symbols-1636.md#sym-1635645)

<a id="sym-1635619"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 84 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(context::preallocated,StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635628) · [вариант 2](symbols-1636.md#sym-1635636) · [вариант 3](symbols-1636.md#sym-1635643)

<a id="sym-1635620"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 86 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(pull_coroutine<void>::control_block *,boost::context::fiber &)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635644)

<a id="sym-1635621"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 88 · prototype

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(control_block &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635622"></a>

## boost::coroutines2::detail::push_coroutine::control_block::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 89 · prototype

```
control_block & boost::coroutines2::detail::push_coroutine::control_block::operator =(control_block &)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635623"></a>

## boost::coroutines2::detail::push_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 91 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::deallocate()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635630) · [вариант 2](symbols-1636.md#sym-1635638) · [вариант 3](symbols-1636.md#sym-1635645)

<a id="sym-1635624"></a>

## boost::coroutines2::detail::push_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 93 · prototype

```
void boost::coroutines2::detail::push_coroutine::control_block::resume()
```

[Разбор связанной реализации](symbols-1636.md#sym-1635646)

<a id="sym-1635625"></a>

## boost::coroutines2::detail::push_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.hpp, строка 95 · prototype

```
bool boost::coroutines2::detail::push_coroutine::control_block::valid() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635633) · [вариант 2](symbols-1636.md#sym-1635640) · [вариант 3](symbols-1636.md#sym-1635647)

<a id="sym-1635626"></a>

## boost::coroutines2::detail::push_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 35 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::destroy(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 35–41

```
36 Объявляет — boost::context::fiber c = std::move( cb->c);
38 Вызывает cb->~control_block()
40 Обновляет cb->state операцией |= с state_t::destroy
```

<a id="sym-1635627"></a>

## boost::coroutines2::detail::__anon2f284ceb0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 49 · function

```
boost::coroutines2::detail::__anon2f284ceb0102()
```

Лямбда AST с фрагментами · строки 49–76

```
49 Захват лямбды — [this]
51 Объявляет — typename pull_coroutine< T >::control_block synthesized_cb{ this, c };
52 Объявляет — pull_coroutine< T > synthesized{ & synthesized_cb };
53 Записывает в other значение & synthesized_cb
54 Записывает в other->c значение std::move( other->c).resume()
55 Если ( state_t::none == ( state & state_t::destroy) )
56   Защищённый блок — try
57     Объявляет — auto fn = std::move( fn_);
59     Вызывает fn( synthesized)
60     Обработчик исключения — catch ( boost::context::detail::forced_unwind const&)
61       Выбрасывает исключение — throw;
62       Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
63     Обработчик исключения — catch ( abi::__forced_unwind const&)
64       Выбрасывает исключение — throw;
65       Операция — #endif
66     Обработчик исключения — catch (...)
68       Записывает в except значение std::current_exception()
72 Обновляет state операцией |= с state_t::complete
74 Записывает в other->c значение std::move( other->c).resume()
75 Возвращает std::move( other->c)
```

<a id="sym-1635628"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 45 · function

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(context::preallocated palloc,StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 45–112

```
111 Записывает в c значение std::move( c).resume()
```

<a id="sym-1635629"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 115 · function

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(typename pull_coroutine<T>::control_block * cb,boost::context::fiber & c_)
```

Границы Ctags · строки 115–121

```
120 Пустое тело функции.
```

<a id="sym-1635630"></a>

## boost::coroutines2::detail::push_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 125 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::deallocate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 125–129

```
126 Если ( state_t::none != ( state & state_t::unwind) )
127   Вызывает destroy( this)
```

<a id="sym-1635631"></a>

## boost::coroutines2::detail::push_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 133 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::resume(T const & data)
```

Границы Ctags · строки 133–141

```
135 Вызывает other->set( data)
137 Записывает в c значение std::move( c).resume()
138 Если ( except)
139   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635632"></a>

## boost::coroutines2::detail::push_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 145 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::resume(T && data)
```

Границы Ctags · строки 145–153

```
147 Вызывает other->set( std::move( data) )
149 Записывает в c значение std::move( c).resume()
150 Если ( except)
151   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635633"></a>

## boost::coroutines2::detail::push_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 157 · function

```
bool boost::coroutines2::detail::push_coroutine::control_block::valid() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 157–159

```
158 Возвращает state_t::none == ( state & state_t::complete )
```

<a id="sym-1635634"></a>

## boost::coroutines2::detail::push_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 166 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::destroy(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 166–172

```
167 Объявляет — boost::context::fiber c = std::move( cb->c);
169 Вызывает cb->~control_block()
171 Обновляет cb->state операцией |= с state_t::destroy
```

<a id="sym-1635635"></a>

## boost::coroutines2::detail::__anon2f284ceb0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 180 · function

```
boost::coroutines2::detail::__anon2f284ceb0202()
```

Лямбда AST с фрагментами · строки 180–207

```
180 Захват лямбды — [this]
182 Объявляет — typename pull_coroutine< T & >::control_block synthesized_cb{ this, c };
183 Объявляет — pull_coroutine< T & > synthesized{ & synthesized_cb };
184 Записывает в other значение & synthesized_cb
185 Записывает в other->c значение std::move( other->c).resume()
186 Если ( state_t::none == ( state & state_t::destroy) )
187   Защищённый блок — try
188     Объявляет — auto fn = std::move( fn_);
190     Вызывает fn( synthesized)
191     Обработчик исключения — catch ( boost::context::detail::forced_unwind const&)
192       Выбрасывает исключение — throw;
193       Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
194     Обработчик исключения — catch ( abi::__forced_unwind const&)
195       Выбрасывает исключение — throw;
196       Операция — #endif
197     Обработчик исключения — catch (...)
199       Записывает в except значение std::current_exception()
203 Обновляет state операцией |= с state_t::complete
205 Записывает в other->c значение std::move( other->c).resume()
206 Возвращает std::move( other->c)
```

<a id="sym-1635636"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 176 · function

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(context::preallocated palloc,StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 176–244

```
243 Записывает в c значение std::move( c).resume()
```

<a id="sym-1635637"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 247 · function

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(typename pull_coroutine<T &>::control_block * cb,boost::context::fiber & c_)
```

Границы Ctags · строки 247–253

```
252 Пустое тело функции.
```

<a id="sym-1635638"></a>

## boost::coroutines2::detail::push_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 257 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::deallocate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 257–261

```
258 Если ( state_t::none != ( state & state_t::unwind) )
259   Вызывает destroy( this)
```

<a id="sym-1635639"></a>

## boost::coroutines2::detail::push_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 265 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::resume(T & data)
```

Границы Ctags · строки 265–273

```
267 Вызывает other->set( data)
269 Записывает в c значение std::move( c).resume()
270 Если ( except)
271   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635640"></a>

## boost::coroutines2::detail::push_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 277 · function

```
bool boost::coroutines2::detail::push_coroutine::control_block::valid() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 277–279

```
278 Возвращает state_t::none == ( state & state_t::complete )
```

<a id="sym-1635641"></a>

## boost::coroutines2::detail::push_coroutine::control_block::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 286 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::destroy(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 286–292

```
287 Объявляет — boost::context::fiber c = std::move( cb->c);
289 Вызывает cb->~control_block()
291 Обновляет cb->state операцией |= с state_t::destroy
```

<a id="sym-1635642"></a>

## boost::coroutines2::detail::__anon2f284ceb0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 298 · function

```
boost::coroutines2::detail::__anon2f284ceb0302()
```

Лямбда AST с фрагментами · строки 298–325

```
298 Захват лямбды — [this]
300 Объявляет — typename pull_coroutine< void >::control_block synthesized_cb{ this, c };
301 Объявляет — pull_coroutine< void > synthesized{ & synthesized_cb };
302 Записывает в other значение & synthesized_cb
303 Записывает в other->c значение std::move( other->c).resume()
304 Если ( state_t::none == ( state & state_t::destroy) )
305   Защищённый блок — try
306     Объявляет — auto fn = std::move( fn_);
308     Вызывает fn( synthesized)
309     Обработчик исключения — catch ( boost::context::detail::forced_unwind const&)
310       Выбрасывает исключение — throw;
311       Ветка препроцессора — #if defined( BOOST_CONTEXT_HAS_CXXABI_H )
312     Обработчик исключения — catch ( abi::__forced_unwind const&)
313       Выбрасывает исключение — throw;
314       Операция — #endif
315     Обработчик исключения — catch (...)
317       Записывает в except значение std::current_exception()
321 Обновляет state операцией |= с state_t::complete
323 Записывает в other->c значение std::move( other->c).resume()
324 Возвращает std::move( other->c)
```

<a id="sym-1635643"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 295 · function

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(context::preallocated palloc,StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 295–362

```
361 Записывает в c значение std::move( c).resume()
```

<a id="sym-1635644"></a>

## boost::coroutines2::detail::push_coroutine::control_block::control_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 365 · function

```
boost::coroutines2::detail::push_coroutine::control_block::control_block(pull_coroutine<void>::control_block * cb,boost::context::fiber & c_)
```

Границы Ctags · строки 365–371

```
370 Пустое тело функции.
```

<a id="sym-1635645"></a>

## boost::coroutines2::detail::push_coroutine::control_block::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 375 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::deallocate()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 375–379

```
376 Если ( state_t::none != ( state & state_t::unwind) )
377   Вызывает destroy( this)
```

<a id="sym-1635646"></a>

## boost::coroutines2::detail::push_coroutine::control_block::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 383 · function

```
void boost::coroutines2::detail::push_coroutine::control_block::resume()
```

Границы Ctags · строки 383–388

```
384 Записывает в c значение std::move( c).resume()
385 Если ( except)
386   Вызывает std::rethrow_exception( except)
```

<a id="sym-1635647"></a>

## boost::coroutines2::detail::push_coroutine::control_block::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_control_block_cc.ipp, строка 392 · function

```
bool boost::coroutines2::detail::push_coroutine::control_block::valid() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_CONTROL_BLOCK_IPP
```

Границы Ctags · строки 392–394

```
393 Возвращает state_t::none == ( state & state_t::complete )
```

<a id="sym-1635648"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 37 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(control_block *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635698) · [вариант 2](symbols-1636.md#sym-1635707) · [вариант 3](symbols-1636.md#sym-1635715)

<a id="sym-1635649"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 43 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635699) · [вариант 2](symbols-1636.md#sym-1635708) · [вариант 3](symbols-1636.md#sym-1635716)

<a id="sym-1635650"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 46 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635700) · [вариант 2](symbols-1636.md#sym-1635709) · [вариант 3](symbols-1636.md#sym-1635717)

<a id="sym-1635651"></a>

## boost::coroutines2::detail::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 48 · prototype

```
boost::coroutines2::detail::push_coroutine::~push_coroutine()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635701) · [вариант 2](symbols-1636.md#sym-1635710) · [вариант 3](symbols-1636.md#sym-1635718)

<a id="sym-1635652"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 50 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine const &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635653"></a>

## boost::coroutines2::detail::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 51 · prototype

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator =(push_coroutine const &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635654"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 53 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635702) · [вариант 2](symbols-1636.md#sym-1635711) · [вариант 3](symbols-1636.md#sym-1635719)

<a id="sym-1635655"></a>

## boost::coroutines2::detail::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 55 · function

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator =(push_coroutine && other)
```

Границы Ctags · строки 55–59

```
56 Если ( this == & other)
56   Возвращает * this
57 Вызывает std::swap( cb_, other.cb_)
58 Возвращает * this
```

<a id="sym-1635656"></a>

## boost::coroutines2::detail::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 61 · prototype

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator ()(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635657"></a>

## boost::coroutines2::detail::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 63 · prototype

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator ()(T &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635658"></a>

## boost::coroutines2::detail::push_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 65 · prototype

```
boost::coroutines2::detail::push_coroutine::operator bool() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635705) · [вариант 2](symbols-1636.md#sym-1635713) · [вариант 3](symbols-1636.md#sym-1635721)

<a id="sym-1635659"></a>

## boost::coroutines2::detail::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 67 · prototype

```
bool boost::coroutines2::detail::push_coroutine::operator !() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635706) · [вариант 2](symbols-1636.md#sym-1635714) · [вариант 3](symbols-1636.md#sym-1635722)

<a id="sym-1635660"></a>

## boost::coroutines2::detail::push_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 80 · prototype

```
boost::coroutines2::detail::push_coroutine::iterator::iterator()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1635661"></a>

## boost::coroutines2::detail::push_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 82 · function

```
boost::coroutines2::detail::push_coroutine::iterator::iterator(push_coroutine<T> * c)
```

AST · строки 82–84

```
82 Инициализирует — : c_{ c }
83 Пустое тело функции.
```

<a id="sym-1635662"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 86 · function

```
iterator & boost::coroutines2::detail::push_coroutine::iterator::operator =(T t)
```

Границы Ctags · строки 86–92

```
87 Вызывает BOOST_ASSERT( nullptr != c_)
88 Если ( ! ( * c_)( t) )
89   Записывает в c_ значение nullptr
91 Возвращает * this
```

<a id="sym-1635663"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 94 · function

```
bool boost::coroutines2::detail::push_coroutine::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда other.c_ и правого операнда c_.

AST · строки 94–96

```
95 Возвращает other.c_ == c_
```

<a id="sym-1635664"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 98 · function

```
bool boost::coroutines2::detail::push_coroutine::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда other.c_ и правого операнда c_.

AST · строки 98–100

```
99 Возвращает other.c_ != c_
```

<a id="sym-1635665"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 102 · function

```
iterator & boost::coroutines2::detail::push_coroutine::iterator::operator *()
```

Границы Ctags · строки 102–104

```
103 Возвращает * this
```

<a id="sym-1635666"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 106 · function

```
iterator & boost::coroutines2::detail::push_coroutine::iterator::operator ++()
```

Границы Ctags · строки 106–108

```
107 Возвращает * this
```

<a id="sym-1635667"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 122 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(control_block *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635698) · [вариант 2](symbols-1636.md#sym-1635707) · [вариант 3](symbols-1636.md#sym-1635715)

<a id="sym-1635668"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 128 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635699) · [вариант 2](symbols-1636.md#sym-1635708) · [вариант 3](symbols-1636.md#sym-1635716)

<a id="sym-1635669"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 131 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635700) · [вариант 2](symbols-1636.md#sym-1635709) · [вариант 3](symbols-1636.md#sym-1635717)

<a id="sym-1635670"></a>

## boost::coroutines2::detail::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 133 · prototype

```
boost::coroutines2::detail::push_coroutine::~push_coroutine()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635701) · [вариант 2](symbols-1636.md#sym-1635710) · [вариант 3](symbols-1636.md#sym-1635718)

<a id="sym-1635671"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 135 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine const &)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635672"></a>

## boost::coroutines2::detail::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 136 · prototype

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator =(push_coroutine const &)
```

Явное объявление · строки 136–136

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635673"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 138 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635702) · [вариант 2](symbols-1636.md#sym-1635711) · [вариант 3](symbols-1636.md#sym-1635719)

<a id="sym-1635674"></a>

## boost::coroutines2::detail::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 140 · function

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator =(push_coroutine && other)
```

Границы Ctags · строки 140–144

```
141 Если ( this == & other)
141   Возвращает * this
142 Вызывает std::swap( cb_, other.cb_)
143 Возвращает * this
```

<a id="sym-1635675"></a>

## boost::coroutines2::detail::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 146 · prototype

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator ()(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1635676"></a>

## boost::coroutines2::detail::push_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 148 · prototype

```
boost::coroutines2::detail::push_coroutine::operator bool() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635705) · [вариант 2](symbols-1636.md#sym-1635713) · [вариант 3](symbols-1636.md#sym-1635721)

<a id="sym-1635677"></a>

## boost::coroutines2::detail::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 150 · prototype

```
bool boost::coroutines2::detail::push_coroutine::operator !() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635706) · [вариант 2](symbols-1636.md#sym-1635714) · [вариант 3](symbols-1636.md#sym-1635722)

<a id="sym-1635678"></a>

## boost::coroutines2::detail::push_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 163 · prototype

```
boost::coroutines2::detail::push_coroutine::iterator::iterator()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1635679"></a>

## boost::coroutines2::detail::push_coroutine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 165 · function

```
boost::coroutines2::detail::push_coroutine::iterator::iterator(push_coroutine<T &> * c)
```

AST · строки 165–167

```
165 Инициализирует — : c_{ c }
166 Пустое тело функции.
```

<a id="sym-1635680"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 169 · function

```
iterator & boost::coroutines2::detail::push_coroutine::iterator::operator =(T & t)
```

Границы Ctags · строки 169–175

```
170 Вызывает BOOST_ASSERT( nullptr != c_)
171 Если ( ! ( * c_)( t) )
172   Записывает в c_ значение nullptr
174 Возвращает * this
```

<a id="sym-1635681"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 177 · function

```
bool boost::coroutines2::detail::push_coroutine::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда other.c_ и правого операнда c_.

AST · строки 177–179

```
178 Возвращает other.c_ == c_
```

<a id="sym-1635682"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 181 · function

```
bool boost::coroutines2::detail::push_coroutine::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда other.c_ и правого операнда c_.

AST · строки 181–183

```
182 Возвращает other.c_ != c_
```

<a id="sym-1635683"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 185 · function

```
iterator & boost::coroutines2::detail::push_coroutine::iterator::operator *()
```

Границы Ctags · строки 185–187

```
186 Возвращает * this
```

<a id="sym-1635684"></a>

## boost::coroutines2::detail::push_coroutine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 189 · function

```
iterator & boost::coroutines2::detail::push_coroutine::iterator::operator ++()
```

Границы Ctags · строки 189–191

```
190 Возвращает * this
```

<a id="sym-1635685"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 205 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(control_block *)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635698) · [вариант 2](symbols-1636.md#sym-1635707) · [вариант 3](symbols-1636.md#sym-1635715)

<a id="sym-1635686"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 211 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635699) · [вариант 2](symbols-1636.md#sym-1635708) · [вариант 3](symbols-1636.md#sym-1635716)

<a id="sym-1635687"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 214 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(StackAllocator &&,Fn &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635700) · [вариант 2](symbols-1636.md#sym-1635709) · [вариант 3](symbols-1636.md#sym-1635717)

<a id="sym-1635688"></a>

## boost::coroutines2::detail::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 216 · prototype

```
boost::coroutines2::detail::push_coroutine::~push_coroutine()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635701) · [вариант 2](symbols-1636.md#sym-1635710) · [вариант 3](symbols-1636.md#sym-1635718)

<a id="sym-1635689"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 218 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine const &)
```

Явное объявление · строки 218–218

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635690"></a>

## boost::coroutines2::detail::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 219 · prototype

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator =(push_coroutine const &)
```

Явное объявление · строки 219–219

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635691"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 221 · prototype

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine &&)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635702) · [вариант 2](symbols-1636.md#sym-1635711) · [вариант 3](symbols-1636.md#sym-1635719)

<a id="sym-1635692"></a>

## boost::coroutines2::detail::push_coroutine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 223 · function

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator =(push_coroutine && other)
```

Границы Ctags · строки 223–227

```
224 Если ( this == & other)
224   Возвращает * this
225 Вызывает std::swap( cb_, other.cb_)
226 Возвращает * this
```

<a id="sym-1635693"></a>

## boost::coroutines2::detail::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 229 · prototype

```
push_coroutine & boost::coroutines2::detail::push_coroutine::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-1635694"></a>

## boost::coroutines2::detail::push_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 231 · prototype

```
boost::coroutines2::detail::push_coroutine::operator bool() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635705) · [вариант 2](symbols-1636.md#sym-1635713) · [вариант 3](symbols-1636.md#sym-1635721)

<a id="sym-1635695"></a>

## boost::coroutines2::detail::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 233 · prototype

```
bool boost::coroutines2::detail::push_coroutine::operator !() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1636.md#sym-1635706) · [вариант 2](symbols-1636.md#sym-1635714) · [вариант 3](symbols-1636.md#sym-1635722)

<a id="sym-1635696"></a>

## boost::coroutines2::detail::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 238 · function

```
push_coroutine<T>::iterator boost::coroutines2::detail::begin(push_coroutine<T> & c)
```

AST с фрагментами · строки 238–240

```
239 Возвращает typename push_coroutine< T >::iterator( & c)
```

<a id="sym-1635697"></a>

## boost::coroutines2::detail::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.hpp, строка 244 · function

```
push_coroutine<T>::iterator boost::coroutines2::detail::end(push_coroutine<T> &)
```

AST с фрагментами · строки 244–246

```
245 Возвращает typename push_coroutine< T >::iterator()
```

<a id="sym-1635698"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 32 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 32–34

```
32 Инициализирует — : cb_{ cb }
33 Пустое тело функции.
```

<a id="sym-1635699"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 40 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 40–42

```
40 Инициализирует — : push_coroutine{ default_stack(), std::forward< Fn >( fn) }
41 Пустое тело функции.
```

<a id="sym-1635700"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 46 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 46–48

```
46 Инициализирует — : cb_{ create_control_block< control_block >( std::forward< StackAllocator >( salloc), std::forward< Fn >( fn) ) }
47 Пустое тело функции.
```

<a id="sym-1635701"></a>

## boost::coroutines2::detail::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 51 · function

```
boost::coroutines2::detail::push_coroutine::~push_coroutine()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 51–55

```
52 Если ( nullptr != cb_)
53   Вызывает cb_->deallocate()
```

<a id="sym-1635702"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 58 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 58–61

```
58 Инициализирует — : cb_{ nullptr }
60 Вызывает std::swap( cb_, other.cb_)
```

<a id="sym-1635703"></a>

## boost::coroutines2::detail::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 65 · function

```
push_coroutine<T> & boost::coroutines2::detail::push_coroutine::operator ()(T const & t)
```

AST · строки 65–68

```
66 Вызывает cb_->resume( t)
67 Возвращает * this
```

<a id="sym-1635704"></a>

## boost::coroutines2::detail::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 72 · function

```
push_coroutine<T> & boost::coroutines2::detail::push_coroutine::operator ()(T && t)
```

AST · строки 72–75

```
73 Вызывает cb_->resume( std::forward< T >( t) )
74 Возвращает * this
```

<a id="sym-1635705"></a>

## boost::coroutines2::detail::push_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 78 · function

```
boost::coroutines2::detail::push_coroutine::operator bool() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

Границы Ctags · строки 78–80

```
79 Возвращает nullptr != cb_ && cb_->valid()
```

<a id="sym-1635706"></a>

## boost::coroutines2::detail::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 84 · function

```
bool boost::coroutines2::detail::push_coroutine::operator !() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 84–86

```
85 Возвращает nullptr == cb_ || ! cb_->valid()
```

<a id="sym-1635707"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 92 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 92–94

```
92 Инициализирует — : cb_{ cb }
93 Пустое тело функции.
```

<a id="sym-1635708"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 100 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 100–102

```
100 Инициализирует — : push_coroutine{ default_stack(), std::forward< Fn >( fn) }
101 Пустое тело функции.
```

<a id="sym-1635709"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 106 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 106–108

```
106 Инициализирует — : cb_{ create_control_block< control_block >( std::forward< StackAllocator >( salloc), std::forward< Fn >( fn) ) }
107 Пустое тело функции.
```

<a id="sym-1635710"></a>

## boost::coroutines2::detail::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 111 · function

```
boost::coroutines2::detail::push_coroutine::~push_coroutine()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 111–115

```
112 Если ( nullptr != cb_)
113   Вызывает cb_->deallocate()
```

<a id="sym-1635711"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 118 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 118–121

```
118 Инициализирует — : cb_{ nullptr }
120 Вызывает std::swap( cb_, other.cb_)
```

<a id="sym-1635712"></a>

## boost::coroutines2::detail::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 125 · function

```
push_coroutine<T &> & boost::coroutines2::detail::push_coroutine::operator ()(T & t)
```

AST · строки 125–128

```
126 Вызывает cb_->resume( t)
127 Возвращает * this
```

<a id="sym-1635713"></a>

## boost::coroutines2::detail::push_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 131 · function

```
boost::coroutines2::detail::push_coroutine::operator bool() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

Границы Ctags · строки 131–133

```
132 Возвращает nullptr != cb_ && cb_->valid()
```

<a id="sym-1635714"></a>

## boost::coroutines2::detail::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 137 · function

```
bool boost::coroutines2::detail::push_coroutine::operator !() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 137–139

```
138 Возвращает nullptr == cb_ || ! cb_->valid()
```

<a id="sym-1635715"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 145 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(control_block * cb)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 145–147

```
145 Инициализирует — : cb_{ cb }
146 Пустое тело функции.
```

<a id="sym-1635716"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 152 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 152–154

```
152 Инициализирует — : push_coroutine{ default_stack(), std::forward< Fn >( fn) }
153 Пустое тело функции.
```

<a id="sym-1635717"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 157 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(StackAllocator && salloc,Fn && fn)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 157–159

```
157 Инициализирует — : cb_{ create_control_block< control_block >( std::forward< StackAllocator >( salloc), std::forward< Fn >( fn) ) }
158 Пустое тело функции.
```

<a id="sym-1635718"></a>

## boost::coroutines2::detail::push_coroutine::~push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 162 · function

```
boost::coroutines2::detail::push_coroutine::~push_coroutine()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 162–166

```
163 Если ( nullptr != cb_)
164   Вызывает cb_->deallocate()
```

<a id="sym-1635719"></a>

## boost::coroutines2::detail::push_coroutine::push_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 169 · function

```
boost::coroutines2::detail::push_coroutine::push_coroutine(push_coroutine && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 169–172

```
169 Инициализирует — : cb_{ nullptr }
171 Вызывает std::swap( cb_, other.cb_)
```

<a id="sym-1635720"></a>

## boost::coroutines2::detail::push_coroutine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 176 · function

```
push_coroutine<void> & boost::coroutines2::detail::push_coroutine::operator ()()
```

AST · строки 176–179

```
177 Вызывает cb_->resume()
178 Возвращает * this
```

<a id="sym-1635721"></a>

## boost::coroutines2::detail::push_coroutine::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 182 · function

```
boost::coroutines2::detail::push_coroutine::operator bool() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

Границы Ctags · строки 182–184

```
183 Возвращает nullptr != cb_ && cb_->valid()
```

<a id="sym-1635722"></a>

## boost::coroutines2::detail::push_coroutine::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/push_coroutine.ipp, строка 188 · function

```
bool boost::coroutines2::detail::push_coroutine::operator !() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_COROUTINES2_DETAIL_PUSH_COROUTINE_IPP
```

AST · строки 188–190

```
189 Возвращает nullptr == cb_ || ! cb_->valid()
```

<a id="sym-1635723"></a>

## boost::coroutines2::detail::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/state.hpp, строка 35 · function

```
state_t boost::coroutines2::detail::operator &(state_t l,state_t r)
```

AST · строки 35–38

```
36 Возвращает static_cast< state_t >( static_cast< unsigned int >( l) & static_cast< unsigned int >( r) )
```

<a id="sym-1635724"></a>

## boost::coroutines2::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/state.hpp, строка 42 · function

```
state_t boost::coroutines2::detail::operator |(state_t l,state_t r)
```

AST · строки 42–45

```
43 Возвращает static_cast< state_t >( static_cast< unsigned int >( l) | static_cast< unsigned int >( r) )
```

<a id="sym-1635725"></a>

## boost::coroutines2::detail::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/state.hpp, строка 49 · function

```
state_t boost::coroutines2::detail::operator ^(state_t l,state_t r)
```

AST · строки 49–52

```
50 Возвращает static_cast< state_t >( static_cast< unsigned int >( l) ^ static_cast< unsigned int >( r) )
```

<a id="sym-1635726"></a>

## boost::coroutines2::detail::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/state.hpp, строка 56 · function

```
state_t boost::coroutines2::detail::operator ~(state_t l)
```

AST · строки 56–58

```
57 Возвращает static_cast< state_t >( ~static_cast< unsigned int >( l) )
```

<a id="sym-1635727"></a>

## boost::coroutines2::detail::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/state.hpp, строка 62 · function

```
state_t & boost::coroutines2::detail::operator &=(state_t & l,state_t r)
```

AST · строки 62–65

```
63 Записывает в l значение l & r
64 Возвращает l
```

<a id="sym-1635728"></a>

## boost::coroutines2::detail::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/state.hpp, строка 69 · function

```
state_t & boost::coroutines2::detail::operator |=(state_t & l,state_t r)
```

AST · строки 69–72

```
70 Записывает в l значение l | r
71 Возвращает l
```

<a id="sym-1635729"></a>

## boost::coroutines2::detail::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/state.hpp, строка 76 · function

```
state_t & boost::coroutines2::detail::operator ^=(state_t & l,state_t r)
```

AST · строки 76–79

```
77 Записывает в l значение l ^ r
78 Возвращает l
```

<a id="sym-1635730"></a>

## boost::coroutines2::detail::wrapper::wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/wrap.hpp, строка 36 · function

```
boost::coroutines2::detail::wrapper::wrapper(Fn1 && fn1,Fn2 && fn2)
```

AST · строки 36–39

```
36 Инициализирует — : fn1_( std::move( fn1) ), fn2_( std::move( fn2) )
38 Пустое тело функции.
```

<a id="sym-1635731"></a>

## boost::coroutines2::detail::wrapper::wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/wrap.hpp, строка 41 · prototype

```
boost::coroutines2::detail::wrapper::wrapper(wrapper const &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1635732"></a>

## boost::coroutines2::detail::wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/wrap.hpp, строка 42 · prototype

```
wrapper & boost::coroutines2::detail::wrapper::operator =(wrapper const &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1635733"></a>

## boost::coroutines2::detail::wrapper::wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/wrap.hpp, строка 44 · prototype

```
boost::coroutines2::detail::wrapper::wrapper(wrapper && other)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1635734"></a>

## boost::coroutines2::detail::wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/wrap.hpp, строка 45 · prototype

```
wrapper & boost::coroutines2::detail::wrapper::operator =(wrapper && other)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1635735"></a>

## boost::coroutines2::detail::wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/wrap.hpp, строка 48 · function

```
boost::context::fiber boost::coroutines2::detail::wrapper::operator ()(boost::context::fiber && c)
```

AST · строки 48–60

```
49 Ветка препроцессора — #if defined(BOOST_NO_CXX17_STD_INVOKE)
50   Возвращает boost::context::detail::invoke( std::move( fn1_), fn2_, std::forward< boost::context::fiber >( c) )
54   Ветка препроцессора — #else
55     Возвращает std::invoke( std::move( fn1_), fn2_, std::forward< boost::context::fiber >( c) )
```

<a id="sym-1635736"></a>

## boost::coroutines2::detail::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/coroutine2/detail/wrap.hpp, строка 65 · function

```
wrapper<Fn1,Fn2> boost::coroutines2::detail::wrap(Fn1 && fn1,Fn2 && fn2)
```

AST · строки 65–69

```
66 Возвращает wrapper< Fn1, Fn2 >( std::forward< Fn1 >( fn1), std::forward< Fn2 >( fn2) )
```

<a id="sym-1635737"></a>

## boost::crc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 127 · prototype

```
crc_detail::uint_t<Bits>::fast boost::crc(void const * buffer,std::size_t byte_count)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635820)

<a id="sym-1635738"></a>

## boost::augmented_crc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 132 · prototype

```
crc_detail::uint_t<Bits>::fast boost::augmented_crc(void const * buffer,std::size_t byte_count,typename crc_detail::uint_t<Bits>::fast initial_remainder=0u)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635821)

Комментарий исходника

```
! Compute the CRC of a memory block, with any augmentation provided by user
```

<a id="sym-1635739"></a>

## boost::crc_basic::crc_basic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 207 · prototype

```
boost::crc_basic::crc_basic(value_type truncated_polynomial,value_type initial_remainder=0,value_type final_xor_value=0,bool reflect_input=false,bool reflect_remainder=false)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635791)

Комментарий исходника

```
Constructor (use the automatic copy-ctr, move-ctr, and dtr)
! Create a computer, separately listing each needed parameter
```

<a id="sym-1635740"></a>

## boost::crc_basic::get_truncated_polynominal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 213 · prototype

```
value_type boost::crc_basic::get_truncated_polynominal() const
```

[Разбор связанной реализации](symbols-1636.md#sym-1635792)

Комментарий исходника

```
Internal Operations
! Return the (truncated) polynomial divisor
```

<a id="sym-1635741"></a>

## boost::crc_basic::get_initial_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 215 · prototype

```
value_type boost::crc_basic::get_initial_remainder() const
```

[Разбор связанной реализации](symbols-1636.md#sym-1635793)

Комментарий исходника

```
! Return what the polynomial remainder was set to during construction
```

<a id="sym-1635742"></a>

## boost::crc_basic::get_final_xor_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 217 · prototype

```
value_type boost::crc_basic::get_final_xor_value() const
```

[Разбор связанной реализации](symbols-1636.md#sym-1635794)

Комментарий исходника

```
! Return the XOR-mask used during output processing
```

<a id="sym-1635743"></a>

## boost::crc_basic::get_reflect_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 219 · prototype

```
bool boost::crc_basic::get_reflect_input() const
```

[Разбор связанной реализации](symbols-1636.md#sym-1635795)

Комментарий исходника

```
! Check if input-bytes will be reflected before processing
```

<a id="sym-1635744"></a>

## boost::crc_basic::get_reflect_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 221 · prototype

```
bool boost::crc_basic::get_reflect_remainder() const
```

[Разбор связанной реализации](symbols-1636.md#sym-1635796)

Комментарий исходника

```
! Check if the remainder will be reflected during output processing
```

<a id="sym-1635745"></a>

## boost::crc_basic::get_interim_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 224 · prototype

```
value_type boost::crc_basic::get_interim_remainder() const
```

[Разбор связанной реализации](symbols-1636.md#sym-1635797)

Комментарий исходника

```
! Return the remainder based from already-processed bits
```

<a id="sym-1635746"></a>

## boost::crc_basic::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 226 · prototype

```
void boost::crc_basic::reset(value_type new_rem)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635798)

Комментарий исходника

```
! Change the interim remainder to a new value
```

<a id="sym-1635747"></a>

## boost::crc_basic::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 228 · prototype

```
void boost::crc_basic::reset()
```

[Разбор связанной реализации](symbols-1636.md#sym-1635799)

Комментарий исходника

```
! Change the interim remainder back to the initial value
```

<a id="sym-1635748"></a>

## boost::crc_basic::process_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 232 · prototype

```
void boost::crc_basic::process_bit(bool bit)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635800)

Комментарий исходника

```
External Operations
! Submit a single bit for input processing
```

<a id="sym-1635749"></a>

## boost::crc_basic::process_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 234 · prototype

```
void boost::crc_basic::process_bits(unsigned char bits,std::size_t bit_length)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635801)

Комментарий исходника

```
! Submit the lowest \a bit_length bits of a byte for input processing
```

<a id="sym-1635750"></a>

## boost::crc_basic::process_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 236 · prototype

```
void boost::crc_basic::process_byte(unsigned char byte)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635802)

Комментарий исходника

```
! Submit a single byte for input processing
```

<a id="sym-1635751"></a>

## boost::crc_basic::process_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 238 · prototype

```
void boost::crc_basic::process_block(void const * bytes_begin,void const * bytes_end)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635803)

Комментарий исходника

```
! Submit a memory block for input processing, iterator-pair style
```

<a id="sym-1635752"></a>

## boost::crc_basic::process_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 240 · prototype

```
void boost::crc_basic::process_bytes(void const * buffer,std::size_t byte_count)
```

[Разбор связанной реализации](symbols-1636.md#sym-1635804)

Комментарий исходника

```
! Submit a memory block for input processing, pointer-and-size style
```

<a id="sym-1635753"></a>

## boost::crc_basic::checksum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 243 · prototype

```
value_type boost::crc_basic::checksum() const
```

[Разбор связанной реализации](symbols-1636.md#sym-1635805)

Комментарий исходника

```
! Return the checksum of the already-processed bits
```

<a id="sym-1635754"></a>

## boost::crc_optimal::crc_optimal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 311 · prototype

```
boost::crc_optimal::crc_optimal(value_type init_rem=initial_remainder)
```

Комментарий исходника

```
Constructor (use the automatic copy-ctr, move-ctr, and dtr)
! Create a computer, giving an initial remainder if desired
```

<a id="sym-1635755"></a>

## boost::crc_optimal::get_truncated_polynominal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 315 · prototype

```
value_type boost::crc_optimal::get_truncated_polynominal() const
```

Комментарий исходника

```
Internal Operations
! \copybrief  boost::crc_basic::get_truncated_polynominal
```

<a id="sym-1635756"></a>

## boost::crc_optimal::get_initial_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 317 · prototype

```
value_type boost::crc_optimal::get_initial_remainder() const
```

Комментарий исходника

```
! \copybrief  boost::crc_basic::get_initial_remainder
```

<a id="sym-1635757"></a>

## boost::crc_optimal::get_final_xor_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 319 · prototype

```
value_type boost::crc_optimal::get_final_xor_value() const
```

Комментарий исходника

```
! \copybrief  boost::crc_basic::get_final_xor_value
```

<a id="sym-1635758"></a>

## boost::crc_optimal::get_reflect_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 321 · prototype

```
bool boost::crc_optimal::get_reflect_input() const
```

Комментарий исходника

```
! \copybrief  boost::crc_basic::get_reflect_input
```

<a id="sym-1635759"></a>

## boost::crc_optimal::get_reflect_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 323 · prototype

```
bool boost::crc_optimal::get_reflect_remainder() const
```

Комментарий исходника

```
! \copybrief  boost::crc_basic::get_reflect_remainder
```

<a id="sym-1635760"></a>

## boost::crc_optimal::get_interim_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 326 · prototype

```
value_type boost::crc_optimal::get_interim_remainder() const
```

Комментарий исходника

```
! \copybrief  boost::crc_basic::get_interim_remainder
```

<a id="sym-1635761"></a>

## boost::crc_optimal::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 328 · prototype

```
void boost::crc_optimal::reset(value_type new_rem=initial_remainder)
```

Комментарий исходника

```
! Change the interim remainder to either a given value or the initial one
```

<a id="sym-1635762"></a>

## boost::crc_optimal::process_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 332 · prototype

```
void boost::crc_optimal::process_byte(unsigned char byte)
```

Комментарий исходника

```
External Operations
! \copybrief  boost::crc_basic::process_byte
```

<a id="sym-1635763"></a>

## boost::crc_optimal::process_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 334 · prototype

```
void boost::crc_optimal::process_block(void const * bytes_begin,void const * bytes_end)
```

Комментарий исходника

```
! \copybrief  boost::crc_basic::process_block
```

<a id="sym-1635764"></a>

## boost::crc_optimal::process_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 336 · prototype

```
void boost::crc_optimal::process_bytes(void const * buffer,std::size_t byte_count)
```

Комментарий исходника

```
! \copybrief  boost::crc_basic::process_bytes
```

<a id="sym-1635765"></a>

## boost::crc_optimal::checksum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 339 · prototype

```
value_type boost::crc_optimal::checksum() const
```

Комментарий исходника

```
! \copybrief  boost::crc_basic::checksum
```

<a id="sym-1635766"></a>

## boost::crc_optimal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 343 · prototype

```
void boost::crc_optimal::operator ()(unsigned char byte)
```

Комментарий исходника

```
Operators
! Submit a single byte for input processing, suitable for the STL
```

<a id="sym-1635767"></a>

## boost::crc_optimal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 345 · prototype

```
value_type boost::crc_optimal::operator ()() const
```

Комментарий исходника

```
! Return the checksum of the already-processed bits, suitable for the STL
```

<a id="sym-1635768"></a>

## boost::detail::reflect_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 428 · function

```
Unsigned boost::detail::reflect_unsigned(Unsigned x,int word_length=std::numeric_limits<Unsigned>::digits)
```

AST · строки 428–441

```
431 Цикл — for ( Unsigned l = 1u, h = static_cast<Unsigned>(l << (word_length - 1)) ; h > l ; h >>= 1, l <<= 1 )
434   Объявляет — Unsigned const m = h | l, t = x & m;
436   Если ( (t == h) || (t == l) )
437     Обновляет x операцией ^= с m
440 Возвращает x
```

<a id="sym-1635769"></a>

## boost::detail::make_byte_reflection_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 453 · function

```
std::array<unsigned char,(UINTMAX_C (1)<<CHAR_BIT)> boost::detail::make_byte_reflection_table()
```

AST · строки 453–462

```
455 Объявляет — std::array<unsigned char, ( UINTMAX_C(1) << CHAR_BIT )> result;
456 Объявляет — unsigned char i = 0u;
458 Тело цикла — do
459   Записывает в result[ i ] значение reflect_unsigned( i )
458 Условие продолжения — ( ++i )
461 Возвращает result
```

<a id="sym-1635770"></a>

## boost::detail::reflect_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 479 · function

```
unsigned char boost::detail::reflect_byte(unsigned char x)
```

AST · строки 479–485

```
481 Объявляет — static std::array<unsigned char, ( UINTMAX_C(1) << CHAR_BIT )> const table = make_byte_reflection_table();
484 Возвращает table[ x ]
```

<a id="sym-1635771"></a>

## boost::detail::reflect_sub_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 499 · function

```
unsigned char boost::detail::reflect_sub_byte(unsigned char x,int word_length)
```

AST · строки 499–500

```
500 Возвращает reflect_byte(x) >> (CHAR_BIT - word_length)
```

<a id="sym-1635772"></a>

## boost::detail::reflect_optionally

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 527 · function

```
Unsigned boost::detail::reflect_optionally(Unsigned x,bool reflect,int word_length=std::numeric_limits<Unsigned>::digits)
```

AST · строки 527–529

```
529 Возвращает reflect ? reflect_unsigned(x, word_length) : x
```

<a id="sym-1635773"></a>

## boost::detail::reflect_byte_optionally

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 542 · function

```
unsigned char boost::detail::reflect_byte_optionally(unsigned char x,bool reflect)
```

AST · строки 542–543

```
543 Возвращает reflect ? reflect_byte(x) : x
```

<a id="sym-1635774"></a>

## boost::detail::crc_modulo_word_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 593 · function

```
void boost::detail::crc_modulo_word_update(int register_length,Register & remainder,Word new_dividend_bits,Register truncated_divisor,int word_length,bool reflect)
```

AST · строки 593–623

```
598 Объявляет — Register const high_bit_mask = UINTMAX_C(1) << (register_length - 1);
603 Записывает в new_dividend_bits значение reflect_optionally( new_dividend_bits, !reflect, word_length )
607 Цикл — for ( int i = word_length ; i ; --i, new_dividend_bits >>= 1 )
610   Обновляет remainder операцией ^= с ( new_dividend_bits & 1u ) ? high_bit_mask : 0u
613   Объявляет — bool const quotient = (remainder & high_bit_mask) != 0;
615   Обновляет remainder операцией <<= с 1
616   Обновляет remainder операцией ^= с quotient ? truncated_divisor : 0u
622 Обновляет remainder операцией &= с (std::numeric_limits<Register>::max)() >> (std::numeric_limits<Register>::digits - register_length)
```

<a id="sym-1635775"></a>

## boost::detail::crc_modulo_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 662 · function

```
void boost::detail::crc_modulo_update(int register_length,Register & remainder,bool new_dividend_bit,Register truncated_divisor)
```

AST · строки 662–667

```
665 Вызывает crc_modulo_word_update( register_length, remainder, static_cast<unsigned>(new_dividend_bit), truncated_divisor, 1, false )
```

<a id="sym-1635776"></a>

## boost::detail::augmented_crc_modulo_word_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 715 · function

```
void boost::detail::augmented_crc_modulo_word_update(int register_length,Register & remainder,Word new_dividend_bits,Register truncated_divisor,int word_length,bool reflect)
```

AST · строки 715–739

```
720 Объявляет — Register const high_bit_mask = UINTMAX_C(1) << (register_length - 1);
725 Записывает в new_dividend_bits значение reflect_optionally( new_dividend_bits, !reflect, word_length )
729 Цикл — for ( int i = word_length ; i ; --i, new_dividend_bits >>= 1 )
731   Объявляет — bool const quotient = (remainder & high_bit_mask) != 0;
733   Обновляет remainder операцией <<= с 1
734   Обновляет remainder операцией |= с new_dividend_bits & 1u
735   Обновляет remainder операцией ^= с quotient ? truncated_divisor : 0u
```

<a id="sym-1635777"></a>

## boost::detail::augmented_crc_modulo_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 776 · function

```
void boost::detail::augmented_crc_modulo_update(int register_length,Register & remainder,bool new_dividend_bit,Register truncated_divisor)
```

AST · строки 776–781

```
779 Вызывает augmented_crc_modulo_word_update( register_length, remainder, static_cast<unsigned>(new_dividend_bit), truncated_divisor, 1, false )
```

<a id="sym-1635778"></a>

## boost::detail::non_reflector::reflect_q

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 824 · function

```
value_type boost::detail::non_reflector::reflect_q(value_type x)
```

AST · строки 824–825

```
825 Возвращает x
```

<a id="sym-1635779"></a>

## boost::detail::super_byte_reflector::reflect_q

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 874 · function

```
value_type boost::detail::super_byte_reflector::reflect_q(value_type x)
```

Возвращает результат reflect_unsigned с аргументами x, width_c::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–875

```
875 Возвращает reflect_unsigned(x, width_c::value)
```

<a id="sym-1635780"></a>

## boost::detail::sub_type_reflector::reflect_q

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 923 · function

```
value_type boost::detail::sub_type_reflector::reflect_q(value_type x)
```

Возвращает результат reflect_sub_byte с аргументами x, width_c::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–924

```
924 Возвращает reflect_sub_byte(x, width_c::value)
```

<a id="sym-1635781"></a>

## boost::detail::make_partial_xor_products_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1015 · function

```
std::array<Register,(UINTMAX_C (1)<<SubOrder)> boost::detail::make_partial_xor_products_table(int register_length,Register truncated_divisor,bool reflect)
```

AST · строки 1015–1032

```
1018 Объявляет — std::array<Register, ( UINTMAX_C(1) << SubOrder )> result = { 0 };
1021 Цикл — for ( typename boost::crc_detail::uint_t<SubOrder + 1>::fast dividend = 0u; dividend < result.size() ; ++dividend )
1024   Объявляет — Register remainder = 0u;
1026   Вызывает crc_modulo_word_update( register_length, remainder, dividend, truncated_divisor, SubOrder, false )
1028   Записывает в result[ reflect_optionally(dividend, reflect, SubOrder) ] значение reflect_optionally( remainder, reflect, register_length )
1031 Возвращает result
```

<a id="sym-1635782"></a>

## boost::detail::crc_table_t::get_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1109 · function

```
array_type const & boost::detail::crc_table_t::get_table()
```

Границы Ctags · строки 1109–1116

```
1111 Объявляет — static array_type const table = make_partial_xor_products_table<unit_width_c::value>( width_c::value, poly_c::value, refin_c::value );
1115 Возвращает table
```

<a id="sym-1635783"></a>

## boost::detail::direct_byte_table_driven_crcs::augmented_crc_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1157 · function

```
value_type boost::detail::direct_byte_table_driven_crcs::augmented_crc_update(value_type remainder,unsigned char const * new_dividend_bytes,std::size_t new_dividend_byte_count)
```

AST · строки 1157–1175

```
1160 Объявляет — static array_type const & table = base_type::get_table();
1162 Цикл с условием — while ( new_dividend_byte_count-- )
1165   Объявляет — unsigned char const index = ( remainder >> (Order - CHAR_BIT) ) & UCHAR_MAX;
1169   Обновляет remainder операцией <<= с CHAR_BIT
1170   Обновляет remainder операцией |= с *new_dividend_bytes++
1171   Обновляет remainder операцией ^= с table[ index ]
1174 Возвращает remainder
```

<a id="sym-1635784"></a>

## boost::detail::direct_byte_table_driven_crcs::crc_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1188 · function

```
value_type boost::detail::direct_byte_table_driven_crcs::crc_update(value_type remainder,unsigned char const * new_dividend_bytes,std::size_t new_dividend_byte_count)
```

AST · строки 1188–1206

```
1191 Объявляет — static array_type const & table = base_type::get_table();
1193 Цикл с условием — while ( new_dividend_byte_count-- )
1197   Объявляет — unsigned char const index = ( (remainder >> ( Order - CHAR_BIT )) & UCHAR_MAX ) ^ *new_dividend_bytes++;
1201   Обновляет remainder операцией <<= с CHAR_BIT
1202   Обновляет remainder операцией ^= с table[ index ]
1205 Возвращает remainder
```

<a id="sym-1635785"></a>

## boost::detail::reflected_byte_table_driven_crcs::augmented_crc_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1248 · function

```
value_type boost::detail::reflected_byte_table_driven_crcs::augmented_crc_update(value_type remainder,unsigned char const * new_dividend_bytes,std::size_t new_dividend_byte_count)
```

AST · строки 1248–1267

```
1251 Объявляет — static array_type const & table = base_type::get_table();
1253 Цикл с условием — while ( new_dividend_byte_count-- )
1257   Объявляет — unsigned char const index = remainder & UCHAR_MAX;
1260   Обновляет remainder операцией >>= с CHAR_BIT
1261   Обновляет remainder операцией |= с static_cast<value_type>( *new_dividend_bytes++ ) << ( Order - CHAR_BIT )
1263   Обновляет remainder операцией ^= с table[ index ]
1266 Возвращает remainder
```

<a id="sym-1635786"></a>

## boost::detail::reflected_byte_table_driven_crcs::crc_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1281 · function

```
value_type boost::detail::reflected_byte_table_driven_crcs::crc_update(value_type remainder,unsigned char const * new_dividend_bytes,std::size_t new_dividend_byte_count)
```

AST · строки 1281–1300

```
1284 Объявляет — static array_type const & table = base_type::get_table();
1286 Цикл с условием — while ( new_dividend_byte_count-- )
1290   Объявляет — unsigned char const index = ( remainder & UCHAR_MAX ) ^ *new_dividend_bytes++;
1295   Обновляет remainder операцией >>= с CHAR_BIT
1296   Обновляет remainder операцией ^= с table[ index ]
1299 Возвращает remainder
```

<a id="sym-1635787"></a>

## boost::detail::direct_sub_byte_crcs::augmented_crc_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1370 · function

```
value_type boost::detail::direct_sub_byte_crcs::augmented_crc_update(value_type remainder,unsigned char const * new_dividend_bytes,std::size_t new_dividend_byte_count)
```

AST · строки 1370–1383

```
1375 Цикл с условием — while ( new_dividend_byte_count-- )
1378   Вызывает augmented_crc_modulo_word_update( width_c::value, remainder, *new_dividend_bytes++, poly_c::value, CHAR_BIT, false )
1382 Возвращает remainder
```

<a id="sym-1635788"></a>

## boost::detail::direct_sub_byte_crcs::crc_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1396 · function

```
value_type boost::detail::direct_sub_byte_crcs::crc_update(value_type remainder,unsigned char const * new_dividend_bytes,std::size_t new_dividend_byte_count)
```

AST · строки 1396–1409

```
1401 Цикл с условием — while ( new_dividend_byte_count-- )
1404   Вызывает crc_modulo_word_update( width_c::value, remainder, *new_dividend_bytes++, poly_c::value, CHAR_BIT, false )
1408 Возвращает remainder
```

<a id="sym-1635789"></a>

## boost::detail::reflected_sub_byte_crcs::augmented_crc_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1454 · function

```
value_type boost::detail::reflected_sub_byte_crcs::augmented_crc_update(value_type remainder,unsigned char const * new_dividend_bytes,std::size_t new_dividend_byte_count)
```

AST · строки 1454–1469

```
1459 Записывает в remainder значение reflect_sub_byte( remainder, width_c::value )
1460 Цикл с условием — while ( new_dividend_byte_count-- )
1463   Вызывает augmented_crc_modulo_word_update( width_c::value, remainder, *new_dividend_bytes++, poly_c::value, CHAR_BIT, true )
1466 Записывает в remainder значение reflect_sub_byte( remainder, width_c::value )
1468 Возвращает remainder
```

<a id="sym-1635790"></a>

## boost::detail::reflected_sub_byte_crcs::crc_update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1483 · function

```
value_type boost::detail::reflected_sub_byte_crcs::crc_update(value_type remainder,unsigned char const * new_dividend_bytes,std::size_t new_dividend_byte_count)
```

AST · строки 1483–1498

```
1488 Записывает в remainder значение reflect_sub_byte( remainder, width_c::value )
1489 Цикл с условием — while ( new_dividend_byte_count-- )
1492   Вызывает crc_modulo_word_update( width_c::value, remainder, *new_dividend_bytes++, poly_c::value, CHAR_BIT, true )
1495 Записывает в remainder значение reflect_sub_byte( remainder, width_c::value )
1497 Возвращает remainder
```

<a id="sym-1635791"></a>

## boost::crc_basic::crc_basic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1603 · function

```
boost::crc_basic::crc_basic(value_type truncated_polynomial,value_type initial_remainder,value_type final_xor_value,bool reflect_input,bool reflect_remainder)
```

AST · строки 1603–1615

```
1611 Инициализирует — : rem_( initial_remainder ), poly_( truncated_polynomial ) , init_( initial_remainder ), final_( final_xor_value ) , rft_in_( reflect_input ), rft_out_( reflect_remainder )
1614 Пустое тело функции.
```

<a id="sym-1635792"></a>

## boost::crc_basic::get_truncated_polynominal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1629 · function

```
crc_basic<Bits>::value_type boost::crc_basic::get_truncated_polynominal() const
```

AST · строки 1629–1634

```
1633 Возвращает poly_
```

<a id="sym-1635793"></a>

## boost::crc_basic::get_initial_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1647 · function

```
crc_basic<Bits>::value_type boost::crc_basic::get_initial_remainder() const
```

AST · строки 1647–1652

```
1651 Возвращает init_
```

<a id="sym-1635794"></a>

## boost::crc_basic::get_final_xor_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1666 · function

```
crc_basic<Bits>::value_type boost::crc_basic::get_final_xor_value() const
```

AST · строки 1666–1671

```
1670 Возвращает final_
```

<a id="sym-1635795"></a>

## boost::crc_basic::get_reflect_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1683 · function

```
bool boost::crc_basic::get_reflect_input() const
```

AST · строки 1683–1688

```
1687 Возвращает rft_in_
```

<a id="sym-1635796"></a>

## boost::crc_basic::get_reflect_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1699 · function

```
bool boost::crc_basic::get_reflect_remainder() const
```

AST · строки 1699–1704

```
1703 Возвращает rft_out_
```

<a id="sym-1635797"></a>

## boost::crc_basic::get_interim_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1722 · function

```
crc_basic<Bits>::value_type boost::crc_basic::get_interim_remainder() const
```

AST · строки 1722–1727

```
1726 Возвращает rem_ & detail::low_bits_mask_c<bit_count>::value
```

<a id="sym-1635798"></a>

## boost::crc_basic::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1745 · function

```
void boost::crc_basic::reset(value_type new_rem)
```

Выполняет присваивание rem_ из new_rem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1745–1751

```
1750 Записывает в rem_ значение new_rem
```

<a id="sym-1635799"></a>

## boost::crc_basic::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1768 · function

```
void boost::crc_basic::reset()
```

AST · строки 1768–1773

```
1772 Вызывает this->reset( this->get_initial_remainder() )
```

<a id="sym-1635800"></a>

## boost::crc_basic::process_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1785 · function

```
void boost::crc_basic::process_bit(bool bit)
```

Передаёт управление detail::crc_modulo_update с аргументами  bit_count, rem_, bit, poly_ . Сам вызов записан как отдельная инструкция.

AST · строки 1785–1791

```
1790 Вызывает detail::crc_modulo_update( bit_count, rem_, bit, poly_ )
```

<a id="sym-1635801"></a>

## boost::crc_basic::process_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1810 · function

```
void boost::crc_basic::process_bits(unsigned char bits,std::size_t bit_length)
```

AST · строки 1810–1825

```
1817 Обновляет bits операцией <<= с CHAR_BIT - bit_length
1820 Объявляет — unsigned char const high_bit_mask = 1u << ( CHAR_BIT - 1u );
1821 Цикл — for ( std::size_t i = bit_length ; i > 0u ; --i, bits <<= 1u )
1823   Вызывает process_bit( (bits & high_bit_mask) != 0 )
```

<a id="sym-1635802"></a>

## boost::crc_basic::process_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1841 · function

```
void boost::crc_basic::process_byte(unsigned char byte)
```

AST · строки 1841–1847

```
1846 Вызывает process_bits( (rft_in_ ? detail::reflect_byte( byte ) : byte), CHAR_BIT )
```

<a id="sym-1635803"></a>

## boost::crc_basic::process_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1875 · function

```
void boost::crc_basic::process_block(void const * bytes_begin,void const * bytes_end)
```

AST · строки 1875–1886

```
1881 Цикл — for ( unsigned char const * p = static_cast<unsigned char const *>(bytes_begin) ; p < bytes_end ; ++p )
1884   Вызывает process_byte( *p )
```

<a id="sym-1635804"></a>

## boost::crc_basic::process_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1911 · function

```
void boost::crc_basic::process_bytes(void const * buffer,std::size_t byte_count)
```

AST · строки 1911–1921

```
1917 Объявляет — unsigned char const * const b = static_cast<unsigned char const *>( buffer );
1920 Вызывает process_block( b, b + byte_count )
```

<a id="sym-1635805"></a>

## boost::crc_basic::checksum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1938 · function

```
crc_basic<Bits>::value_type boost::crc_basic::checksum() const
```

AST · строки 1938–1944

```
1942 Возвращает ( (rft_out_ ? detail::reflect_unsigned( rem_, bit_count ) : rem_) ^ final_ ) & detail::low_bits_mask_c<bit_count>::value
```

<a id="sym-1635806"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::crc_optimal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1973 · function

```
boost::BOOST_CRC_OPTIMAL_NAME::crc_optimal(value_type init_rem)
```

AST · строки 1973–1979

```
1977 Инициализирует — : rem_( reflect_i_type::reflect_q(init_rem) )
1978 Пустое тело функции.
```

<a id="sym-1635807"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::get_truncated_polynominal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 1987 · function

```
BOOST_CRC_OPTIMAL_NAME::value_type boost::BOOST_CRC_OPTIMAL_NAME::get_truncated_polynominal() const
```

AST · строки 1987–1992

```
1991 Возвращает truncated_polynominal
```

<a id="sym-1635808"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::get_initial_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2000 · function

```
BOOST_CRC_OPTIMAL_NAME::value_type boost::BOOST_CRC_OPTIMAL_NAME::get_initial_remainder() const
```

AST · строки 2000–2005

```
2004 Возвращает initial_remainder
```

<a id="sym-1635809"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::get_final_xor_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2013 · function

```
BOOST_CRC_OPTIMAL_NAME::value_type boost::BOOST_CRC_OPTIMAL_NAME::get_final_xor_value() const
```

AST · строки 2013–2018

```
2017 Возвращает final_xor_value
```

<a id="sym-1635810"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::get_reflect_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2026 · function

```
bool boost::BOOST_CRC_OPTIMAL_NAME::get_reflect_input() const
```

AST · строки 2026–2031

```
2030 Возвращает reflect_input
```

<a id="sym-1635811"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::get_reflect_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2039 · function

```
bool boost::BOOST_CRC_OPTIMAL_NAME::get_reflect_remainder() const
```

AST · строки 2039–2044

```
2043 Возвращает reflect_remainder
```

<a id="sym-1635812"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::get_interim_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2052 · function

```
BOOST_CRC_OPTIMAL_NAME::value_type boost::BOOST_CRC_OPTIMAL_NAME::get_interim_remainder() const
```

AST · строки 2052–2059

```
2057 Возвращает reflect_i_type::reflect_q( rem_ ) & detail::low_bits_mask_c<bit_count>::value
```

<a id="sym-1635813"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2080 · function

```
void boost::BOOST_CRC_OPTIMAL_NAME::reset(value_type new_rem)
```

AST · строки 2080–2086

```
2085 Записывает в rem_ значение reflect_i_type::reflect_q( new_rem )
```

<a id="sym-1635814"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::process_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2099 · function

```
void boost::BOOST_CRC_OPTIMAL_NAME::process_byte(unsigned char byte)
```

AST · строки 2099–2105

```
2104 Вызывает process_bytes( &byte, sizeof(byte) )
```

<a id="sym-1635815"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::process_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2118 · function

```
void boost::BOOST_CRC_OPTIMAL_NAME::process_block(void const * bytes_begin,void const * bytes_end)
```

AST · строки 2118–2126

```
2124 Вызывает process_bytes( bytes_begin, static_cast<unsigned char const *>(bytes_end) - static_cast<unsigned char const *>(bytes_begin) )
```

<a id="sym-1635816"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::process_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2139 · function

```
void boost::BOOST_CRC_OPTIMAL_NAME::process_bytes(void const * buffer,std::size_t byte_count)
```

AST · строки 2139–2147

```
2145 Записывает в rem_ значение crc_table_type::crc_update( rem_, static_cast<unsigned char const *>(buffer), byte_count )
```

<a id="sym-1635817"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::checksum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2155 · function

```
BOOST_CRC_OPTIMAL_NAME::value_type boost::BOOST_CRC_OPTIMAL_NAME::checksum() const
```

AST · строки 2155–2161

```
2159 Возвращает ( reflect_o_type::reflect_q(rem_) ^ get_final_xor_value() ) & detail::low_bits_mask_c<bit_count>::value
```

<a id="sym-1635818"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2187 · function

```
void boost::BOOST_CRC_OPTIMAL_NAME::operator () (unsigned char byte)
```

Передаёт управление process_byte с аргументами  byte . Сам вызов записан как отдельная инструкция.

AST · строки 2187–2193

```
2192 Вызывает process_byte( byte )
```

<a id="sym-1635819"></a>

## boost::BOOST_CRC_OPTIMAL_NAME::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2216 · function

```
BOOST_CRC_OPTIMAL_NAME::value_type boost::BOOST_CRC_OPTIMAL_NAME::operator () () const
```

Возвращает результат checksum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2216–2221

```
2220 Возвращает checksum()
```

<a id="sym-1635820"></a>

## boost::crc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2268 · function

```
crc_detail::uint_t<Bits>::fast boost::crc(void const * buffer,std::size_t byte_count)
```

AST · строки 2268–2277

```
2274 Объявляет — BOOST_CRC_OPTIMAL_NAME computer;
2275 Вызывает computer.process_bytes( buffer, byte_count )
2276 Возвращает computer.checksum()
```

<a id="sym-1635821"></a>

## boost::augmented_crc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/crc.hpp, строка 2330 · function

```
crc_detail::uint_t<Bits>::fast boost::augmented_crc(void const * buffer,std::size_t byte_count,typename crc_detail::uint_t<Bits>::fast initial_remainder)
```

AST · строки 2330–2341

```
2337 Возвращает detail::low_bits_mask_c<Bits>::value & detail::byte_table_driven_crcs<Bits, TruncPoly, false>:: augmented_crc_update( initial_remainder, static_cast<unsigned char const *>(buffer), byte_count )
```

<a id="sym-1635822"></a>

## boost::detail::current_function_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/current_function.hpp, строка 28 · function

```
void boost::detail::current_function_helper()
```

AST · строки 28–69

```
31 Ветка препроцессора — #if defined( BOOST_DISABLE_CURRENT_FUNCTION )
33   Операция — # define BOOST_CURRENT_FUNCTION "(unknown)"
35   Ветка препроцессора — #elif defined(__GNUC__) || (defined(__MWERKS__) && (__MWERKS__ >= 0x3000)) || (defined(__ICC) && (__ICC >= 600)) || defined(__ghs__) || defined(__clang__)
37     Операция — # define BOOST_CURRENT_FUNCTION __PRETTY_FUNCTION__
39     Ветка препроцессора — #elif defined(__DMC__) && (__DMC__ >= 0x810)
41       Операция — # define BOOST_CURRENT_FUNCTION __PRETTY_FUNCTION__
43       Ветка препроцессора — #elif defined(__FUNCSIG__)
45         Операция — # define BOOST_CURRENT_FUNCTION __FUNCSIG__
47         Ветка препроцессора — #elif (defined(__INTEL_COMPILER) && (__INTEL_COMPILER >= 600)) || (defined(__IBMCPP__) && (__IBMCPP__ >= 500))
49           Операция — # define BOOST_CURRENT_FUNCTION __FUNCTION__
51           Ветка препроцессора — #elif defined(__BORLANDC__) && (__BORLANDC__ >= 0x550)
53             Операция — # define BOOST_CURRENT_FUNCTION __FUNC__
55             Ветка препроцессора — #elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 199901)
57               Операция — # define BOOST_CURRENT_FUNCTION __func__
59               Ветка препроцессора — #elif defined(__cplusplus) && (__cplusplus >= 201103)
61                 Операция — # define BOOST_CURRENT_FUNCTION __func__
63                 Ветка препроцессора — #else
65                   Операция — # define BOOST_CURRENT_FUNCTION "(unknown)"
```

<a id="sym-1635823"></a>

## boost::date_time::day_functor::day_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 25 · function

```
boost::date_time::day_functor::day_functor(int f)
```

AST · строки 25–25

```
25 Инициализирует — : f_(f)
25 Пустое тело функции.
```

<a id="sym-1635824"></a>

## boost::date_time::day_functor::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 26 · function

```
duration_type boost::date_time::day_functor::get_offset(const date_type &) const
```

Возвращает результат duration_type с аргументами f_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает duration_type(f_)
```

<a id="sym-1635825"></a>

## boost::date_time::day_functor::get_neg_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 30 · function

```
duration_type boost::date_time::day_functor::get_neg_offset(const date_type &) const
```

Возвращает результат duration_type с аргументами -f_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает duration_type(-f_)
```

<a id="sym-1635826"></a>

## boost::date_time::month_functor::month_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 57 · function

```
boost::date_time::month_functor::month_functor(int f)
```

AST · строки 57–57

```
57 Инициализирует — : f_(f), origDayOfMonth_(0)
57 Пустое тело функции.
```

<a id="sym-1635827"></a>

## boost::date_time::month_functor::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 58 · function

```
duration_type boost::date_time::month_functor::get_offset(const date_type & d) const
```

AST · строки 58–85

```
60 Объявляет — ymd_type ymd(d.year_month_day());
61 Если (origDayOfMonth_ == 0)
62   Записывает в origDayOfMonth_ значение ymd.day
63   Объявляет — day_type endOfMonthDay(cal_type::end_of_month_day(ymd.year,ymd.month));
64   Если (endOfMonthDay == ymd.day)
65     Записывает в origDayOfMonth_ значение -1
68 Операция — typedef date_time::wrapping_int2<short,1,12> wrap_int2;
69 Объявляет — wrap_int2 wi(ymd.month);
71 Объявляет — const typename ymd_type::year_type year(static_cast<typename ymd_type::year_type::value_type>(ymd.year + wi.add(f_)));
75 Объявляет — day_type resultingEndOfMonthDay(cal_type::end_of_month_day(year, wi.as_int()));
77 Если (origDayOfMonth_ == -1)
78   Возвращает date_type(year, wi.as_int(), resultingEndOfMonthDay) - d
80 Объявляет — day_type dayOfMonth = origDayOfMonth_;
81 Если (dayOfMonth > resultingEndOfMonthDay)
82   Записывает в dayOfMonth значение resultingEndOfMonthDay
84 Возвращает date_type(year, wi.as_int(), dayOfMonth) - d
```

<a id="sym-1635828"></a>

## boost::date_time::month_functor::get_neg_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 87 · function

```
duration_type boost::date_time::month_functor::get_neg_offset(const date_type & d) const
```

AST · строки 87–112

```
89 Объявляет — ymd_type ymd(d.year_month_day());
90 Если (origDayOfMonth_ == 0)
91   Записывает в origDayOfMonth_ значение ymd.day
92   Объявляет — day_type endOfMonthDay(cal_type::end_of_month_day(ymd.year,ymd.month));
93   Если (endOfMonthDay == ymd.day)
94     Записывает в origDayOfMonth_ значение -1
97 Операция — typedef date_time::wrapping_int2<short,1,12> wrap_int2;
98 Объявляет — wrap_int2 wi(ymd.month);
100 Объявляет — const typename ymd_type::year_type year(static_cast<typename ymd_type::year_type::value_type>(ymd.year + wi.subtract(f_)));
102 Объявляет — day_type resultingEndOfMonthDay(cal_type::end_of_month_day(year, wi.as_int()));
104 Если (origDayOfMonth_ == -1)
105   Возвращает date_type(year, wi.as_int(), resultingEndOfMonthDay) - d
107 Объявляет — day_type dayOfMonth = origDayOfMonth_;
108 Если (dayOfMonth > resultingEndOfMonthDay)
109   Записывает в dayOfMonth значение resultingEndOfMonthDay
111 Возвращает date_type(year, wi.as_int(), dayOfMonth) - d
```

<a id="sym-1635829"></a>

## boost::date_time::week_functor::week_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 126 · function

```
boost::date_time::week_functor::week_functor(int f)
```

AST · строки 126–126

```
126 Инициализирует — : f_(f)
126 Пустое тело функции.
```

<a id="sym-1635830"></a>

## boost::date_time::week_functor::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 127 · function

```
duration_type boost::date_time::week_functor::get_offset(const date_type &) const
```

AST · строки 127–130

```
129 Возвращает duration_type(f_*static_cast<int>(calendar_type::days_in_week()))
```

<a id="sym-1635831"></a>

## boost::date_time::week_functor::get_neg_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 131 · function

```
duration_type boost::date_time::week_functor::get_neg_offset(const date_type &) const
```

AST · строки 131–134

```
133 Возвращает duration_type(-f_*static_cast<int>(calendar_type::days_in_week()))
```

<a id="sym-1635832"></a>

## boost::date_time::year_functor::year_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 146 · function

```
boost::date_time::year_functor::year_functor(int f)
```

AST · строки 146–146

```
146 Инициализирует — : _mf(f * 12)
146 Пустое тело функции.
```

<a id="sym-1635833"></a>

## boost::date_time::year_functor::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 147 · function

```
duration_type boost::date_time::year_functor::get_offset(const date_type & d) const
```

Возвращает результат _mf.get_offset с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает _mf.get_offset(d)
```

<a id="sym-1635834"></a>

## boost::date_time::year_functor::get_neg_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/adjust_functors.hpp, строка 151 · function

```
duration_type boost::date_time::year_functor::get_neg_offset(const date_type & d) const
```

Возвращает результат _mf.get_neg_offset с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает _mf.get_neg_offset(d)
```

<a id="sym-1635835"></a>

## boost::date_time::c_local_adjustor::utc_to_local

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/c_local_time_adjustor.hpp, строка 36 · function

```
time_type boost::date_time::c_local_adjustor::utc_to_local(const time_type & t)
```

AST с фрагментами · строки 36–63

```
38 Объявляет — date_type time_t_start_day(1970,1,1);
39 Объявляет — time_type time_t_start_time(time_t_start_day,time_duration_type(0,0,0));
40 Если (t < time_t_start_time)
41   Вызывает boost::throw_exception(std::out_of_range("Cannot convert dates prior to Jan 1, 1970"))
42   Фрагмент с неоднозначным синтаксисом — BOOST_DATE_TIME_UNREACHABLE_EXPRESSION(return time_t_start_time)
42   Операция — ;
44 Объявляет — date_duration_type dd = t.date() - time_t_start_day;
45 Объявляет — time_duration_type td = t.time_of_day();
46 Объявляет — uint64_t t2 = static_cast<uint64_t>(dd.days())*86400 + static_cast<uint64_t>(td.hours())*3600 + static_cast<uint64_t>(td.minutes())*60 + td.seconds();
51 Объявляет — std::time_t tv = boost::numeric_cast<std::time_t>(t2);
52 Объявляет — std::tm tms, *tms_ptr;
53 Записывает в tms_ptr значение c_time::localtime(&tv, &tms)
54 Объявляет — date_type d(static_cast<unsigned short>(tms_ptr->tm_year + 1900), static_cast<unsigned short>(tms_ptr->tm_mon + 1), static_cast<unsigned short>(tms_ptr->tm_mday));
57 Объявляет — time_duration_type td2(tms_ptr->tm_hour, tms_ptr->tm_min, tms_ptr->tm_sec, t.time_of_day().fractional_seconds());
62 Возвращает time_type(d,td2)
```

<a id="sym-1635836"></a>

## boost::date_time::c_time::localtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/c_time.hpp, строка 57 · function

```
std::tm * boost::date_time::c_time::localtime(const std::time_t * t,std::tm * result)
```

AST · строки 57–72

```
60 Ветка препроцессора — #if defined(__VMS) && __INITIAL_POINTER_SIZE == 64
61   Объявляет — std::tm tmp;
62   Если (!localtime_r(t,&tmp))
63     Записывает в result значение 0
64   Иначе
65     Записывает в *result значение tmp
66   Ветка препроцессора — #else
67     Записывает в result значение localtime_r(t, result)
69 Если (!result)
70   Вызывает boost::throw_exception(std::runtime_error("could not convert calendar time to local time"))
71 Возвращает result
```

<a id="sym-1635837"></a>

## boost::date_time::c_time::gmtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/c_time.hpp, строка 75 · function

```
std::tm * boost::date_time::c_time::gmtime(const std::time_t * t,std::tm * result)
```

AST · строки 75–90

```
78 Ветка препроцессора — #if defined(__VMS) && __INITIAL_POINTER_SIZE == 64
79   Объявляет — std::tm tmp;
80   Если (!gmtime_r(t,&tmp))
81     Записывает в result значение 0
82   Иначе
83     Записывает в *result значение tmp
84   Ветка препроцессора — #else
85     Записывает в result значение gmtime_r(t, result)
87 Если (!result)
88   Вызывает boost::throw_exception(std::runtime_error("could not convert calendar time to UTC time"))
89 Возвращает result
```

<a id="sym-1635838"></a>

## boost::CV::constrained_value::constrained_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 46 · function

```
BOOST_CXX14_CONSTEXPR boost::CV::constrained_value::constrained_value(value_type value)
```

Передаёт управление assign с аргументами value. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 46–49

```
48 Вызывает assign(value)
```

<a id="sym-1635839"></a>

## boost::CV::constrained_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 50 · function

```
BOOST_CXX14_CONSTEXPR constrained_value & boost::CV::constrained_value::operator =(value_type v)
```

Границы Ctags · строки 50–54

```
52 Вызывает assign(v)
53 Возвращает *this
```

<a id="sym-1635840"></a>

## boost::CV::constrained_value::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 57 · function

```
BOOST_CONSTEXPR value_type max boost::CV::constrained_value::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 57–57

```
57 Возвращает (value_policies::max)()
```

<a id="sym-1635841"></a>

## boost::CV::constrained_value::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 61 · function

```
BOOST_CONSTEXPR value_type min boost::CV::constrained_value::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 61–61

```
61 Возвращает (value_policies::min)()
```

<a id="sym-1635842"></a>

## boost::CV::constrained_value::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 64 · function

```
BOOST_CXX14_CONSTEXPR boost::CV::constrained_value::operator value_type() const
```

Границы Ctags · строки 64–64

```
64 Возвращает value_
```

<a id="sym-1635843"></a>

## boost::CV::constrained_value::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 68 · function

```
BOOST_CXX14_CONSTEXPR void boost::CV::constrained_value::assign(value_type value)
```

AST · строки 68–81

```
72 Если (value+1 < (min)()+1)
73   Вызывает value_policies::on_error(value_, value, min_violation)
74   Завершает вызов без значения
76 Если (value > (max)())
77   Вызывает value_policies::on_error(value_, value, max_violation)
78   Завершает вызов без значения
80 Записывает в value_ значение value
```

<a id="sym-1635844"></a>

## boost::CV::simple_exception_policy::exception_wrapper::operator std::out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 95 · function

```
boost::CV::simple_exception_policy::exception_wrapper::operator std::out_of_range() const
```

Возвращает результат std::out_of_range с аргументами "constrained value boundary has been violated". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–99

```
98 Возвращает std::out_of_range("constrained value boundary has been violated")
```

<a id="sym-1635845"></a>

## boost::CV::simple_exception_policy::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 111 · function

```
BOOST_CONSTEXPR rep_type min boost::CV::simple_exception_policy::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 111–111

```
111 Возвращает min_value
```

<a id="sym-1635846"></a>

## boost::CV::simple_exception_policy::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 114 · function

```
BOOST_CONSTEXPR rep_type max boost::CV::simple_exception_policy::BOOST_PREVENT_MACRO_SUBSTITUTION()
```

AST · строки 114–114

```
114 Возвращает max_value
```

<a id="sym-1635847"></a>

## boost::CV::simple_exception_policy::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/constrained_value.hpp, строка 116 · function

```
void boost::CV::simple_exception_policy::on_error(rep_type,rep_type,violation_enum)
```

AST · строки 116–119

```
118 Вызывает boost::throw_exception(actual_exception_type())
```

<a id="sym-1635848"></a>

## boost::date_time::date::date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 71 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::date::date(year_type y,month_type m,day_type d)
```

Границы Ctags · строки 71–73

```
73 Пустое тело функции.
```

<a id="sym-1635849"></a>

## boost::date_time::date::date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 74 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::date::date(const ymd_type & ymd)
```

Границы Ctags · строки 74–76

```
76 Пустое тело функции.
```

<a id="sym-1635850"></a>

## boost::date_time::date::year

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 78 · function

```
BOOST_CXX14_CONSTEXPR year_type boost::date_time::date::year() const
```

AST · строки 78–82

```
80 Объявляет — ymd_type ymd = calendar::from_day_number(days_);
81 Возвращает ymd.year
```

<a id="sym-1635851"></a>

## boost::date_time::date::month

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 83 · function

```
BOOST_CXX14_CONSTEXPR month_type boost::date_time::date::month() const
```

AST · строки 83–87

```
85 Объявляет — ymd_type ymd = calendar::from_day_number(days_);
86 Возвращает ymd.month
```

<a id="sym-1635852"></a>

## boost::date_time::date::day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 88 · function

```
BOOST_CXX14_CONSTEXPR day_type boost::date_time::date::day() const
```

AST · строки 88–92

```
90 Объявляет — ymd_type ymd = calendar::from_day_number(days_);
91 Возвращает ymd.day
```

<a id="sym-1635853"></a>

## boost::date_time::date::day_of_week

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 93 · function

```
BOOST_CXX14_CONSTEXPR day_of_week_type boost::date_time::date::day_of_week() const
```

AST · строки 93–97

```
95 Объявляет — ymd_type ymd = calendar::from_day_number(days_);
96 Возвращает calendar::day_of_week(ymd)
```

<a id="sym-1635854"></a>

## boost::date_time::date::year_month_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 98 · function

```
BOOST_CXX14_CONSTEXPR ymd_type boost::date_time::date::year_month_day() const
```

Возвращает результат calendar::from_day_number с аргументами days_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает calendar::from_day_number(days_)
```

<a id="sym-1635855"></a>

## boost::date_time::date::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 102 · function

```
BOOST_CONSTEXPR bool boost::date_time::date::operator <(const date_type & rhs) const
```

Результат определяет оператор < для левого операнда days_ и правого операнда rhs.days_.

AST · строки 102–105

```
104 Возвращает days_ < rhs.days_
```

<a id="sym-1635856"></a>

## boost::date_time::date::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 106 · function

```
BOOST_CONSTEXPR bool boost::date_time::date::operator ==(const date_type & rhs) const
```

Результат определяет оператор == для левого операнда days_ и правого операнда rhs.days_.

AST · строки 106–109

```
108 Возвращает days_ == rhs.days_
```

<a id="sym-1635857"></a>

## boost::date_time::date::is_special

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 111 · function

```
BOOST_CONSTEXPR bool boost::date_time::date::is_special() const
```

AST · строки 111–114

```
113 Возвращает (is_not_a_date() || is_infinity())
```

<a id="sym-1635858"></a>

## boost::date_time::date::is_not_a_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 116 · function

```
BOOST_CONSTEXPR bool boost::date_time::date::is_not_a_date() const
```

Возвращает результат traits_type::is_not_a_number с аргументами days_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает traits_type::is_not_a_number(days_)
```

<a id="sym-1635859"></a>

## boost::date_time::date::is_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 121 · function

```
BOOST_CONSTEXPR bool boost::date_time::date::is_infinity() const
```

Возвращает результат traits_type::is_inf с аргументами days_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает traits_type::is_inf(days_)
```

<a id="sym-1635860"></a>

## boost::date_time::date::is_pos_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 126 · function

```
BOOST_CONSTEXPR bool boost::date_time::date::is_pos_infinity() const
```

Возвращает результат traits_type::is_pos_inf с аргументами days_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает traits_type::is_pos_inf(days_)
```

<a id="sym-1635861"></a>

## boost::date_time::date::is_neg_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 131 · function

```
BOOST_CONSTEXPR bool boost::date_time::date::is_neg_infinity() const
```

Возвращает результат traits_type::is_neg_inf с аргументами days_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает traits_type::is_neg_inf(days_)
```

<a id="sym-1635862"></a>

## boost::date_time::date::as_special

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 136 · function

```
BOOST_CXX14_CONSTEXPR special_values boost::date_time::date::as_special() const
```

Возвращает результат traits_type::to_special с аргументами days_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает traits_type::to_special(days_)
```

<a id="sym-1635863"></a>

## boost::date_time::date::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 140 · function

```
BOOST_CXX14_CONSTEXPR duration_type boost::date_time::date::operator -(const date_type & d) const
```

AST · строки 140–155

```
142 Если (!this->is_special() && !d.is_special())
146   Операция — typedef typename duration_type::duration_rep_type duration_rep_type;
147   Возвращает duration_type(static_cast< duration_rep_type >(days_) - static_cast< duration_rep_type >(d.days_))
149 Иначе
152   Объявляет — date_rep_type val = date_rep_type(days_) - date_rep_type(d.days_);
153   Возвращает duration_type(val.as_special())
```

<a id="sym-1635864"></a>

## boost::date_time::date::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 157 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::date::operator -(const duration_type & dd) const
```

AST · строки 157–164

```
159 Если (dd.is_special())
161   Возвращает date_type(date_rep_type(days_) - dd.get_rep())
163 Возвращает date_type(date_rep_type(days_) - static_cast<date_int_type>(dd.days()))
```

<a id="sym-1635865"></a>

## boost::date_time::date::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 165 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::date::operator -=(const duration_type & dd)
```

AST · строки 165–169

```
167 Записывает в *this значение *this - dd
168 Возвращает date_type(days_)
```

<a id="sym-1635866"></a>

## boost::date_time::date::day_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 170 · function

```
BOOST_CONSTEXPR date_rep_type boost::date_time::date::day_count() const
```

AST · строки 170–173

```
172 Возвращает days_
```

<a id="sym-1635867"></a>

## boost::date_time::date::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 175 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::date::operator +(const duration_type & dd) const
```

AST · строки 175–182

```
177 Если (dd.is_special())
179   Возвращает date_type(date_rep_type(days_) + dd.get_rep())
181 Возвращает date_type(date_rep_type(days_) + static_cast<date_int_type>(dd.days()))
```

<a id="sym-1635868"></a>

## boost::date_time::date::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 183 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::date::operator +=(const duration_type & dd)
```

AST · строки 183–187

```
185 Записывает в *this значение *this + dd
186 Возвращает date_type(days_)
```

<a id="sym-1635869"></a>

## boost::date_time::date::date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 195 · function

```
BOOST_CONSTEXPR boost::date_time::date::date(date_int_type days)
```

Границы Ctags · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1635870"></a>

## boost::date_time::date::date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date.hpp, строка 196 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::date::date(date_rep_type days)
```

Границы Ctags · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1635871"></a>

## boost::date_time::day_clock::local_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_clock_device.hpp, строка 30 · function

```
date_type boost::date_time::day_clock::local_day()
```

AST · строки 30–33

```
32 Возвращает date_type(local_day_ymd())
```

<a id="sym-1635872"></a>

## boost::date_time::day_clock::local_day_ymd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_clock_device.hpp, строка 35 · function

```
date_type::ymd_type boost::date_time::day_clock::local_day_ymd()
```

AST · строки 35–42

```
37 Объявляет — ::std::tm result;
38 Объявляет — ::std::tm* curr = get_local_time(result);
39 Возвращает ymd_type(static_cast<unsigned short>(curr->tm_year + 1900), static_cast<unsigned short>(curr->tm_mon + 1), static_cast<unsigned short>(curr->tm_mday))
```

<a id="sym-1635873"></a>

## boost::date_time::day_clock::universal_day_ymd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_clock_device.hpp, строка 44 · function

```
date_type::ymd_type boost::date_time::day_clock::universal_day_ymd()
```

AST · строки 44–51

```
46 Объявляет — ::std::tm result;
47 Объявляет — ::std::tm* curr = get_universal_time(result);
48 Возвращает ymd_type(static_cast<unsigned short>(curr->tm_year + 1900), static_cast<unsigned short>(curr->tm_mon + 1), static_cast<unsigned short>(curr->tm_mday))
```

<a id="sym-1635874"></a>

## boost::date_time::day_clock::universal_day

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_clock_device.hpp, строка 53 · function

```
date_type boost::date_time::day_clock::universal_day()
```

AST · строки 53–56

```
55 Возвращает date_type(universal_day_ymd())
```

<a id="sym-1635875"></a>

## boost::date_time::day_clock::get_local_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_clock_device.hpp, строка 59 · function

```
::std::tm * boost::date_time::day_clock::get_local_time(std::tm & result)
```

AST · строки 59–64

```
61 Объявляет — ::std::time_t t;
62 Вызывает ::std::time(&t)
63 Возвращает c_time::localtime(&t, &result)
```

<a id="sym-1635876"></a>

## boost::date_time::day_clock::get_universal_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_clock_device.hpp, строка 65 · function

```
::std::tm * boost::date_time::day_clock::get_universal_time(std::tm & result)
```

AST · строки 65–70

```
67 Объявляет — ::std::time_t t;
68 Вызывает ::std::time(&t)
69 Возвращает c_time::gmtime(&t, &result)
```

<a id="sym-1635877"></a>

## boost::date_time::date_duration::date_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 37 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::date_duration::date_duration(duration_rep day_count)
```

Границы Ctags · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1635878"></a>

## boost::date_time::date_duration::date_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 41 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::date_duration::date_duration(special_values sv)
```

Границы Ctags · строки 41–43

```
43 Пустое тело функции.
```

<a id="sym-1635879"></a>

## boost::date_time::date_duration::get_rep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 46 · function

```
BOOST_CXX14_CONSTEXPR duration_rep boost::date_time::date_duration::get_rep() const
```

AST · строки 46–49

```
48 Возвращает days_
```

<a id="sym-1635880"></a>

## boost::date_time::date_duration::as_special

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 50 · function

```
BOOST_CXX14_CONSTEXPR special_values boost::date_time::date_duration::as_special() const
```

Возвращает результат days_.as_special без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает days_.as_special()
```

<a id="sym-1635881"></a>

## boost::date_time::date_duration::is_special

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 54 · function

```
BOOST_CXX14_CONSTEXPR bool boost::date_time::date_duration::is_special() const
```

Возвращает результат days_.is_special без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает days_.is_special()
```

<a id="sym-1635882"></a>

## boost::date_time::date_duration::days

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 59 · function

```
BOOST_CXX14_CONSTEXPR duration_rep_type boost::date_time::date_duration::days() const
```

Возвращает результат duration_rep_traits::as_number с аргументами days_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает duration_rep_traits::as_number(days_)
```

<a id="sym-1635883"></a>

## boost::date_time::date_duration::unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 64 · function

```
BOOST_CXX14_CONSTEXPR date_duration boost::date_time::date_duration::unit()
```

AST · строки 64–67

```
66 Возвращает date_duration<duration_rep_traits>(1)
```

<a id="sym-1635884"></a>

## boost::date_time::date_duration::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 69 · function

```
BOOST_CXX14_CONSTEXPR bool boost::date_time::date_duration::operator ==(const date_duration & rhs) const
```

Результат определяет оператор == для левого операнда days_ и правого операнда rhs.days_.

AST · строки 69–72

```
71 Возвращает days_ == rhs.days_
```

<a id="sym-1635885"></a>

## boost::date_time::date_duration::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 74 · function

```
BOOST_CXX14_CONSTEXPR bool boost::date_time::date_duration::operator <(const date_duration & rhs) const
```

Результат определяет оператор < для левого операнда days_ и правого операнда rhs.days_.

AST · строки 74–77

```
76 Возвращает days_ < rhs.days_
```

<a id="sym-1635886"></a>

## boost::date_time::date_duration::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 85 · function

```
BOOST_CXX14_CONSTEXPR date_duration & boost::date_time::date_duration::operator -=(const date_duration & rhs)
```

Границы Ctags · строки 85–90

```
88 Записывает в days_ значение days_ - rhs.days_
89 Возвращает *this
```

<a id="sym-1635887"></a>

## boost::date_time::date_duration::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 92 · function

```
BOOST_CXX14_CONSTEXPR date_duration & boost::date_time::date_duration::operator +=(const date_duration & rhs)
```

Границы Ctags · строки 92–96

```
94 Записывает в days_ значение days_ + rhs.days_
95 Возвращает *this
```

<a id="sym-1635888"></a>

## boost::date_time::date_duration::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 99 · function

```
BOOST_CXX14_CONSTEXPR date_duration boost::date_time::date_duration::operator -() const
```

AST · строки 99–102

```
101 Возвращает date_duration<duration_rep_traits>(get_rep() * (-1))
```

<a id="sym-1635889"></a>

## boost::date_time::date_duration::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 104 · function

```
BOOST_CXX14_CONSTEXPR date_duration & boost::date_time::date_duration::operator /=(int divisor)
```

Границы Ctags · строки 104–108

```
106 Записывает в days_ значение days_ / divisor
107 Возвращает *this
```

<a id="sym-1635890"></a>

## boost::date_time::date_duration::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 111 · function

```
BOOST_CXX14_CONSTEXPR bool boost::date_time::date_duration::is_negative() const
```

Результат определяет оператор < для левого операнда days_ и правого операнда 0.

AST · строки 111–114

```
113 Возвращает days_ < 0
```

<a id="sym-1635891"></a>

## boost::date_time::duration_traits_long::as_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 128 · function

```
BOOST_CXX14_CONSTEXPR int_type boost::date_time::duration_traits_long::as_number(impl_type i)
```

AST · строки 128–128

```
128 Возвращает i
```

<a id="sym-1635892"></a>

## boost::date_time::duration_traits_adapted::as_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration.hpp, строка 138 · function

```
BOOST_CXX14_CONSTEXPR int_type boost::date_time::duration_traits_adapted::as_number(impl_type i)
```

Возвращает результат i.as_number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает i.as_number()
```

<a id="sym-1635893"></a>

## boost::date_time::weeks_duration::weeks_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 25 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::weeks_duration::weeks_duration(typename duration_config::impl_type w)
```

Границы Ctags · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-1635894"></a>

## boost::date_time::weeks_duration::weeks_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 27 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::weeks_duration::weeks_duration(special_values sv)
```

Границы Ctags · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-1635895"></a>

## boost::date_time::months_duration::months_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 52 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::months_duration::months_duration(int_rep num)
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1635896"></a>

## boost::date_time::months_duration::months_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 53 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::months_duration::months_duration(special_values sv)
```

Границы Ctags · строки 53–56

```
55 Записывает в _m значение int_rep::from_special(sv)
```

<a id="sym-1635897"></a>

## boost::date_time::months_duration::number_of_months

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 57 · function

```
int_rep boost::date_time::months_duration::number_of_months() const
```

AST · строки 57–57

```
57 Возвращает _m
```

<a id="sym-1635898"></a>

## boost::date_time::months_duration::get_neg_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 59 · function

```
BOOST_CXX14_CONSTEXPR duration_type boost::date_time::months_duration::get_neg_offset(const date_type & d) const
```

AST · строки 59–63

```
61 Объявляет — month_adjustor_type m_adj(_m.as_number());
62 Возвращает duration_type(m_adj.get_neg_offset(d))
```

<a id="sym-1635899"></a>

## boost::date_time::months_duration::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 64 · function

```
BOOST_CXX14_CONSTEXPR duration_type boost::date_time::months_duration::get_offset(const date_type & d) const
```

AST · строки 64–68

```
66 Объявляет — month_adjustor_type m_adj(_m.as_number());
67 Возвращает duration_type(m_adj.get_offset(d))
```

<a id="sym-1635900"></a>

## boost::date_time::months_duration::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 69 · function

```
BOOST_CONSTEXPR bool boost::date_time::months_duration::operator ==(const months_type & rhs) const
```

AST · строки 69–72

```
71 Возвращает (_m == rhs._m)
```

<a id="sym-1635901"></a>

## boost::date_time::months_duration::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 73 · function

```
BOOST_CONSTEXPR bool boost::date_time::months_duration::operator !=(const months_type & rhs) const
```

AST · строки 73–76

```
75 Возвращает (_m != rhs._m)
```

<a id="sym-1635902"></a>

## boost::date_time::months_duration::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 77 · function

```
BOOST_CXX14_CONSTEXPR months_type boost::date_time::months_duration::operator +(const months_type & rhs) const
```

Возвращает результат months_type с аргументами _m + rhs._m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает months_type(_m + rhs._m)
```

<a id="sym-1635903"></a>

## boost::date_time::months_duration::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 81 · function

```
BOOST_CXX14_CONSTEXPR months_type & boost::date_time::months_duration::operator +=(const months_type & rhs)
```

Границы Ctags · строки 81–85

```
83 Записывает в _m значение _m + rhs._m
84 Возвращает *this
```

<a id="sym-1635904"></a>

## boost::date_time::months_duration::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 86 · function

```
BOOST_CXX14_CONSTEXPR months_type boost::date_time::months_duration::operator -(const months_type & rhs) const
```

Возвращает результат months_type с аргументами _m - rhs._m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает months_type(_m - rhs._m)
```

<a id="sym-1635905"></a>

## boost::date_time::months_duration::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 90 · function

```
BOOST_CXX14_CONSTEXPR months_type & boost::date_time::months_duration::operator -=(const months_type & rhs)
```

Границы Ctags · строки 90–94

```
92 Записывает в _m значение _m - rhs._m
93 Возвращает *this
```

<a id="sym-1635906"></a>

## boost::date_time::months_duration::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 95 · function

```
BOOST_CXX14_CONSTEXPR months_type boost::date_time::months_duration::operator *(const int_type rhs) const
```

Возвращает результат months_type с аргументами _m * rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает months_type(_m * rhs)
```

<a id="sym-1635907"></a>

## boost::date_time::months_duration::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 99 · function

```
BOOST_CXX14_CONSTEXPR months_type & boost::date_time::months_duration::operator *=(const int_type rhs)
```

Границы Ctags · строки 99–103

```
101 Записывает в _m значение _m * rhs
102 Возвращает *this
```

<a id="sym-1635908"></a>

## boost::date_time::months_duration::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 104 · function

```
BOOST_CXX14_CONSTEXPR months_type boost::date_time::months_duration::operator /(const int_type rhs) const
```

Возвращает результат months_type с аргументами _m / rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает months_type(_m / rhs)
```

<a id="sym-1635909"></a>

## boost::date_time::months_duration::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 108 · function

```
BOOST_CXX14_CONSTEXPR months_type & boost::date_time::months_duration::operator /=(const int_type rhs)
```

Границы Ctags · строки 108–112

```
110 Записывает в _m значение _m / rhs
111 Возвращает *this
```

<a id="sym-1635910"></a>

## boost::date_time::months_duration::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 113 · function

```
BOOST_CXX14_CONSTEXPR months_type boost::date_time::months_duration::operator +(const years_type & y) const
```

AST · строки 113–116

```
115 Возвращает months_type(y.number_of_years() * 12 + _m)
```

<a id="sym-1635911"></a>

## boost::date_time::months_duration::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 117 · function

```
BOOST_CXX14_CONSTEXPR months_type & boost::date_time::months_duration::operator +=(const years_type & y)
```

Границы Ctags · строки 117–121

```
119 Записывает в _m значение y.number_of_years() * 12 + _m
120 Возвращает *this
```

<a id="sym-1635912"></a>

## boost::date_time::months_duration::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 122 · function

```
BOOST_CXX14_CONSTEXPR months_type boost::date_time::months_duration::operator -(const years_type & y) const
```

AST · строки 122–125

```
124 Возвращает months_type(_m - y.number_of_years() * 12)
```

<a id="sym-1635913"></a>

## boost::date_time::months_duration::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 126 · function

```
BOOST_CXX14_CONSTEXPR months_type & boost::date_time::months_duration::operator -=(const years_type & y)
```

Границы Ctags · строки 126–130

```
128 Записывает в _m значение _m - y.number_of_years() * 12
129 Возвращает *this
```

<a id="sym-1635914"></a>

## boost::date_time::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 132 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::operator +(const date_type & d,const months_type & m)
```

AST · строки 132–135

```
134 Возвращает d + m.get_offset(d)
```

<a id="sym-1635915"></a>

## boost::date_time::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 136 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::operator +=(date_type & d,const months_type & m)
```

AST · строки 136–139

```
138 Возвращает d += m.get_offset(d)
```

<a id="sym-1635916"></a>

## boost::date_time::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 140 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::operator -(const date_type & d,const months_type & m)
```

AST · строки 140–144

```
143 Возвращает d + m.get_neg_offset(d)
```

<a id="sym-1635917"></a>

## boost::date_time::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 145 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::operator -=(date_type & d,const months_type & m)
```

AST · строки 145–149

```
148 Возвращает d += m.get_neg_offset(d)
```

<a id="sym-1635918"></a>

## boost::date_time::years_duration::years_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 172 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::years_duration::years_duration(int_rep num)
```

Границы Ctags · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1635919"></a>

## boost::date_time::years_duration::years_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 173 · function

```
BOOST_CXX14_CONSTEXPR boost::date_time::years_duration::years_duration(special_values sv)
```

Границы Ctags · строки 173–176

```
175 Записывает в _y значение int_rep::from_special(sv)
```

<a id="sym-1635920"></a>

## boost::date_time::years_duration::number_of_years

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 177 · function

```
BOOST_CXX14_CONSTEXPR int_rep boost::date_time::years_duration::number_of_years() const
```

AST · строки 177–177

```
177 Возвращает _y
```

<a id="sym-1635921"></a>

## boost::date_time::years_duration::get_neg_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 179 · function

```
BOOST_CXX14_CONSTEXPR duration_type boost::date_time::years_duration::get_neg_offset(const date_type & d) const
```

AST · строки 179–183

```
181 Объявляет — month_adjustor_type m_adj(_y.as_number() * 12);
182 Возвращает duration_type(m_adj.get_neg_offset(d))
```

<a id="sym-1635922"></a>

## boost::date_time::years_duration::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 184 · function

```
BOOST_CXX14_CONSTEXPR duration_type boost::date_time::years_duration::get_offset(const date_type & d) const
```

AST · строки 184–188

```
186 Объявляет — month_adjustor_type m_adj(_y.as_number() * 12);
187 Возвращает duration_type(m_adj.get_offset(d))
```

<a id="sym-1635923"></a>

## boost::date_time::years_duration::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 189 · function

```
BOOST_CXX14_CONSTEXPR bool boost::date_time::years_duration::operator ==(const years_type & rhs) const
```

AST · строки 189–192

```
191 Возвращает (_y == rhs._y)
```

<a id="sym-1635924"></a>

## boost::date_time::years_duration::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 193 · function

```
bool boost::date_time::years_duration::operator !=(const years_type & rhs) const
```

AST · строки 193–196

```
195 Возвращает (_y != rhs._y)
```

<a id="sym-1635925"></a>

## boost::date_time::years_duration::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 197 · function

```
BOOST_CXX14_CONSTEXPR years_type boost::date_time::years_duration::operator +(const years_type & rhs) const
```

Возвращает результат years_type с аргументами _y + rhs._y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает years_type(_y + rhs._y)
```

<a id="sym-1635926"></a>

## boost::date_time::years_duration::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 201 · function

```
BOOST_CXX14_CONSTEXPR years_type & boost::date_time::years_duration::operator +=(const years_type & rhs)
```

Границы Ctags · строки 201–205

```
203 Записывает в _y значение _y + rhs._y
204 Возвращает *this
```

<a id="sym-1635927"></a>

## boost::date_time::years_duration::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 206 · function

```
BOOST_CXX14_CONSTEXPR years_type boost::date_time::years_duration::operator -(const years_type & rhs) const
```

Возвращает результат years_type с аргументами _y - rhs._y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает years_type(_y - rhs._y)
```

<a id="sym-1635928"></a>

## boost::date_time::years_duration::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 210 · function

```
BOOST_CXX14_CONSTEXPR years_type & boost::date_time::years_duration::operator -=(const years_type & rhs)
```

Границы Ctags · строки 210–214

```
212 Записывает в _y значение _y - rhs._y
213 Возвращает *this
```

<a id="sym-1635929"></a>

## boost::date_time::years_duration::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 215 · function

```
BOOST_CXX14_CONSTEXPR years_type boost::date_time::years_duration::operator *(const int_type rhs) const
```

Возвращает результат years_type с аргументами _y * rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает years_type(_y * rhs)
```

<a id="sym-1635930"></a>

## boost::date_time::years_duration::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 219 · function

```
BOOST_CXX14_CONSTEXPR years_type & boost::date_time::years_duration::operator *=(const int_type rhs)
```

Границы Ctags · строки 219–223

```
221 Записывает в _y значение _y * rhs
222 Возвращает *this
```

<a id="sym-1635931"></a>

## boost::date_time::years_duration::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 224 · function

```
BOOST_CXX14_CONSTEXPR years_type boost::date_time::years_duration::operator /(const int_type rhs) const
```

Возвращает результат years_type с аргументами _y / rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает years_type(_y / rhs)
```

<a id="sym-1635932"></a>

## boost::date_time::years_duration::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 228 · function

```
BOOST_CXX14_CONSTEXPR years_type & boost::date_time::years_duration::operator /=(const int_type rhs)
```

Границы Ctags · строки 228–232

```
230 Записывает в _y значение _y / rhs
231 Возвращает *this
```

<a id="sym-1635933"></a>

## boost::date_time::years_duration::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 233 · function

```
BOOST_CXX14_CONSTEXPR months_type boost::date_time::years_duration::operator +(const months_type & m) const
```

AST · строки 233–236

```
235 Возвращает (months_type(_y * 12 + m.number_of_months()))
```

<a id="sym-1635934"></a>

## boost::date_time::years_duration::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 237 · function

```
BOOST_CXX14_CONSTEXPR months_type boost::date_time::years_duration::operator -(const months_type & m) const
```

AST · строки 237–240

```
239 Возвращает (months_type(_y * 12 - m.number_of_months()))
```

<a id="sym-1635935"></a>

## boost::date_time::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 242 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::operator +(const date_type & d,const years_type & y)
```

AST · строки 242–245

```
244 Возвращает d + y.get_offset(d)
```

<a id="sym-1635936"></a>

## boost::date_time::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 246 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::operator +=(date_type & d,const years_type & y)
```

AST · строки 246–249

```
248 Возвращает d += y.get_offset(d)
```

<a id="sym-1635937"></a>

## boost::date_time::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 250 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::operator -(const date_type & d,const years_type & y)
```

AST · строки 250–254

```
253 Возвращает d + y.get_neg_offset(d)
```

<a id="sym-1635938"></a>

## boost::date_time::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_duration_types.hpp, строка 255 · function

```
BOOST_CXX14_CONSTEXPR date_type boost::date_time::operator -=(date_type & d,const years_type & y)
```

AST · строки 255–259

```
258 Возвращает d += y.get_neg_offset(d)
```

<a id="sym-1635939"></a>

## boost::date_time::date_facet::__get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 82 · function

```
std::locale::id & boost::date_time::date_facet::__get_id(void) const
```

Границы Ctags · строки 82–82

```
82 Возвращает id
```

<a id="sym-1635940"></a>

## boost::date_time::date_facet::date_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 85 · function

```
boost::date_time::date_facet::date_facet(::size_t a_ref=0)
```

AST · строки 85–91

```
86 Инициализирует — : std::locale::facet(a_ref), //m_format(standard_format_specifier) m_format(default_date_format), m_month_format(short_month_format), m_weekday_format(short_weekday_format)
91 Пустое тело функции.
```

<a id="sym-1635941"></a>

## boost::date_time::date_facet::date_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 93 · function

```
boost::date_time::date_facet::date_facet(const char_type * format_str,const input_collection_type & short_names,::size_t ref_count=0)
```

AST · строки 93–101

```
96 Инициализирует — : std::locale::facet(ref_count), m_format(format_str), m_month_format(short_month_format), m_weekday_format(short_weekday_format), m_month_short_names(short_names)
101 Пустое тело функции.
```

<a id="sym-1635942"></a>

## boost::date_time::date_facet::date_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 104 · function

```
boost::date_time::date_facet::date_facet(const char_type * format_str,period_formatter_type per_formatter=period_formatter_type (),special_values_formatter_type sv_formatter=special_values_formatter_type (),date_gen_formatter_type dg_formatter=date_gen_formatter_type (),::size_t ref_count=0)
```

AST · строки 104–116

```
109 Инициализирует — : std::locale::facet(ref_count), m_format(format_str), m_month_format(short_month_format), m_weekday_format(short_weekday_format), m_period_formatter(per_formatter), m_date_gen_formatter(dg_formatter), m_special_values_formatter(sv_formatter)
116 Пустое тело функции.
```

<a id="sym-1635943"></a>

## boost::date_time::date_facet::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 117 · function

```
void boost::date_time::date_facet::format(const char_type * const format_str)
```

Выполняет присваивание m_format из format_str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–119

```
118 Записывает в m_format значение format_str
```

<a id="sym-1635944"></a>

## boost::date_time::date_facet::set_iso_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 120 · function

```
void boost::date_time::date_facet::set_iso_format()
```

Выполняет присваивание m_format из iso_format_specifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в m_format значение iso_format_specifier
```

<a id="sym-1635945"></a>

## boost::date_time::date_facet::set_iso_extended_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 124 · function

```
void boost::date_time::date_facet::set_iso_extended_format()
```

Выполняет присваивание m_format из iso_format_extended_specifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в m_format значение iso_format_extended_specifier
```

<a id="sym-1635946"></a>

## boost::date_time::date_facet::month_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 128 · function

```
void boost::date_time::date_facet::month_format(const char_type * const format_str)
```

Выполняет присваивание m_month_format из format_str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–130

```
129 Записывает в m_month_format значение format_str
```

<a id="sym-1635947"></a>

## boost::date_time::date_facet::weekday_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 131 · function

```
void boost::date_time::date_facet::weekday_format(const char_type * const format_str)
```

Выполняет присваивание m_weekday_format из format_str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–133

```
132 Записывает в m_weekday_format значение format_str
```

<a id="sym-1635948"></a>

## boost::date_time::date_facet::period_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 135 · function

```
void boost::date_time::date_facet::period_formatter(period_formatter_type per_formatter)
```

Выполняет присваивание m_period_formatter из per_formatter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–137

```
136 Записывает в m_period_formatter значение per_formatter
```

<a id="sym-1635949"></a>

## boost::date_time::date_facet::special_values_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 138 · function

```
void boost::date_time::date_facet::special_values_formatter(const special_values_formatter_type & svf)
```

Выполняет присваивание m_special_values_formatter из svf. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в m_special_values_formatter значение svf
```

<a id="sym-1635950"></a>

## boost::date_time::date_facet::short_weekday_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 142 · function

```
void boost::date_time::date_facet::short_weekday_names(const input_collection_type & short_names)
```

Выполняет присваивание m_weekday_short_names из short_names. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в m_weekday_short_names значение short_names
```

<a id="sym-1635951"></a>

## boost::date_time::date_facet::long_weekday_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 146 · function

```
void boost::date_time::date_facet::long_weekday_names(const input_collection_type & long_names)
```

Выполняет присваивание m_weekday_long_names из long_names. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в m_weekday_long_names значение long_names
```

<a id="sym-1635952"></a>

## boost::date_time::date_facet::short_month_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 151 · function

```
void boost::date_time::date_facet::short_month_names(const input_collection_type & short_names)
```

Выполняет присваивание m_month_short_names из short_names. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в m_month_short_names значение short_names
```

<a id="sym-1635953"></a>

## boost::date_time::date_facet::long_month_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 156 · function

```
void boost::date_time::date_facet::long_month_names(const input_collection_type & long_names)
```

Выполняет присваивание m_month_long_names из long_names. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в m_month_long_names значение long_names
```

<a id="sym-1635954"></a>

## boost::date_time::date_facet::date_gen_phrase_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 161 · function

```
void boost::date_time::date_facet::date_gen_phrase_strings(const input_collection_type & new_strings,typename date_gen_formatter_type::phrase_elements beg_pos=date_gen_formatter_type::first)
```

Передаёт управление m_date_gen_formatter.elements с аргументами new_strings, beg_pos. Сам вызов записан как отдельная инструкция.

AST · строки 161–165

```
164 Вызывает m_date_gen_formatter.elements(new_strings, beg_pos)
```

<a id="sym-1635955"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 167 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const date_type & d) const
```

AST · строки 167–177

```
172 Если (d.is_special())
173   Возвращает do_put_special(next, a_ios, fill_char, d.as_special())
176 Возвращает do_put_tm(next, a_ios, fill_char, to_tm(d), m_format)
```

<a id="sym-1635956"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 179 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const duration_type & dd) const
```

AST · строки 179–199

```
184 Если (dd.is_special())
185   Возвращает do_put_special(next, a_ios, fill_char, dd.get_rep().as_special())
188 Операция — typedef std::num_put<CharT, OutItrT> num_put;
189 Если (std::has_facet<num_put>(a_ios.getloc()))
190   Возвращает std::use_facet<num_put>(a_ios.getloc()).put(next, a_ios, fill_char, dd.get_rep().as_number())
192 Иначе
193   Объявляет — num_put* f = new num_put();
194   Объявляет — std::locale l = std::locale(a_ios.getloc(), f);
195   Вызывает a_ios.imbue(l)
196   Возвращает f->put(next, a_ios, fill_char, dd.get_rep().as_number())
```

<a id="sym-1635957"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 202 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const month_type & m) const
```

AST · строки 202–215

```
211 Объявляет — std::tm dtm;
212 Вызывает std::memset(&dtm, 0, sizeof(dtm))
213 Записывает в dtm.tm_mon значение m - 1
214 Возвращает do_put_tm(next, a_ios, fill_char, dtm, m_month_format)
```

<a id="sym-1635958"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 218 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const day_type & day) const
```

AST · строки 218–229

```
223 Объявляет — std::tm dtm;
224 Вызывает std::memset(&dtm, 0, sizeof(dtm))
225 Записывает в dtm.tm_mday значение day.as_number()
226 Объявляет — char_type tmp[3] = {'%','d'};
227 Объявляет — string_type temp_format(tmp);
228 Возвращает do_put_tm(next, a_ios, fill_char, dtm, temp_format)
```

<a id="sym-1635959"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 231 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const day_of_week_type & dow) const
```

AST · строки 231–244

```
240 Объявляет — std::tm dtm;
241 Вызывает std::memset(&dtm, 0, sizeof(dtm))
242 Записывает в dtm.tm_wday значение dow
243 Возвращает do_put_tm(next, a_ios, fill_char, dtm, m_weekday_format)
```

<a id="sym-1635960"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 247 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const period_type & p) const
```

Возвращает результат m_period_formatter.put_period с аргументами next, a_ios, fill_char, p, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–253

```
252 Возвращает m_period_formatter.put_period(next, a_ios, fill_char, p, *this)
```

<a id="sym-1635961"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 255 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const partial_date_type & pd) const
```

Возвращает результат m_date_gen_formatter.put_partial_date с аргументами next, a_ios, fill_char, pd, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–261

```
260 Возвращает m_date_gen_formatter.put_partial_date(next, a_ios, fill_char, pd, *this)
```

<a id="sym-1635962"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 263 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const nth_kday_type & nkd) const
```

Возвращает результат m_date_gen_formatter.put_nth_kday с аргументами next, a_ios, fill_char, nkd, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–269

```
268 Возвращает m_date_gen_formatter.put_nth_kday(next, a_ios, fill_char, nkd, *this)
```

<a id="sym-1635963"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 271 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const first_kday_type & fkd) const
```

Возвращает результат m_date_gen_formatter.put_first_kday с аргументами next, a_ios, fill_char, fkd, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–277

```
276 Возвращает m_date_gen_formatter.put_first_kday(next, a_ios, fill_char, fkd, *this)
```

<a id="sym-1635964"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 279 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const last_kday_type & lkd) const
```

Возвращает результат m_date_gen_formatter.put_last_kday с аргументами next, a_ios, fill_char, lkd, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–285

```
284 Возвращает m_date_gen_formatter.put_last_kday(next, a_ios, fill_char, lkd, *this)
```

<a id="sym-1635965"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 287 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const kday_before_type & fkb) const
```

Возвращает результат m_date_gen_formatter.put_kday_before с аргументами next, a_ios, fill_char, fkb, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–293

```
292 Возвращает m_date_gen_formatter.put_kday_before(next, a_ios, fill_char, fkb, *this)
```

<a id="sym-1635966"></a>

## boost::date_time::date_facet::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 295 · function

```
OutItrT boost::date_time::date_facet::put(OutItrT next,std::ios_base & a_ios,char_type fill_char,const kday_after_type & fka) const
```

Возвращает результат m_date_gen_formatter.put_kday_after с аргументами next, a_ios, fill_char, fka, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–301

```
300 Возвращает m_date_gen_formatter.put_kday_after(next, a_ios, fill_char, fka, *this)
```

<a id="sym-1635967"></a>

## boost::date_time::date_facet::do_put_special

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 304 · function

```
OutItrT boost::date_time::date_facet::do_put_special(OutItrT next,std::ios_base &,char_type,const boost::date_time::special_values sv) const
```

AST · строки 304–311

```
309 Вызывает m_special_values_formatter.put_special(next, sv)
310 Возвращает next
```

<a id="sym-1635968"></a>

## boost::date_time::date_facet::do_put_tm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 312 · function

```
OutItrT boost::date_time::date_facet::do_put_tm(OutItrT next,std::ios_base & a_ios,char_type fill_char,const tm & tm_value,string_type a_format) const
```

AST · строки 312–347

```
319 Если (!m_weekday_long_names.empty())
320   Вызывает boost::algorithm::replace_all(a_format, long_weekday_format, m_weekday_long_names[tm_value.tm_wday])
324 Если (!m_weekday_short_names.empty())
325   Вызывает boost::algorithm::replace_all(a_format, short_weekday_format, m_weekday_short_names[tm_value.tm_wday])
330 Если (!m_month_long_names.empty())
331   Вызывает boost::algorithm::replace_all(a_format, long_month_format, m_month_long_names[tm_value.tm_mon])
335 Если (!m_month_short_names.empty())
336   Вызывает boost::algorithm::replace_all(a_format, short_month_format, m_month_short_names[tm_value.tm_mon])
341 Объявляет — const char_type* p_format = a_format.c_str();
342 Возвращает std::use_facet<std::time_put<CharT> >(a_ios.getloc()).put(next, a_ios, fill_char, &tm_value, p_format, p_format + a_format.size())
```

<a id="sym-1635969"></a>

## boost::date_time::date_input_facet::date_input_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 448 · function

```
boost::date_time::date_input_facet::date_input_facet(::size_t a_ref=0)
```

AST · строки 448–456

```
449 Инициализирует — : std::locale::facet(a_ref), m_format(default_date_format), m_month_format(short_month_format), m_weekday_format(short_weekday_format), m_year_format(four_digit_year_format), m_parser(m_format, std::locale::classic())
456 Пустое тело функции.
```

<a id="sym-1635970"></a>

## boost::date_time::date_input_facet::date_input_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 458 · function

```
boost::date_time::date_input_facet::date_input_facet(const string_type & format_str,::size_t a_ref=0)
```

AST · строки 458–467

```
460 Инициализирует — : std::locale::facet(a_ref), m_format(format_str), m_month_format(short_month_format), m_weekday_format(short_weekday_format), m_year_format(four_digit_year_format), m_parser(m_format, std::locale::classic())
467 Пустое тело функции.
```

<a id="sym-1635971"></a>

## boost::date_time::date_input_facet::date_input_facet

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 469 · function

```
boost::date_time::date_input_facet::date_input_facet(const string_type & format_str,const format_date_parser_type & date_parser,const special_values_parser_type & sv_parser,const period_parser_type & per_parser,const date_gen_parser_type & date_gen_parser,::size_t ref_count=0)
```

AST · строки 469–484

```
475 Инициализирует — : std::locale::facet(ref_count), m_format(format_str), m_month_format(short_month_format), m_weekday_format(short_weekday_format), m_year_format(four_digit_year_format), m_parser(date_parser), m_date_gen_parser(date_gen_parser), m_period_parser(per_parser), m_sv_parser(sv_parser)
484 Пустое тело функции.
```

<a id="sym-1635972"></a>

## boost::date_time::date_input_facet::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 487 · function

```
void boost::date_time::date_input_facet::format(const char_type * const format_str)
```

Выполняет присваивание m_format из format_str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 487–489

```
488 Записывает в m_format значение format_str
```

<a id="sym-1635973"></a>

## boost::date_time::date_input_facet::set_iso_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 490 · function

```
void boost::date_time::date_input_facet::set_iso_format()
```

Выполняет присваивание m_format из iso_format_specifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 490–493

```
492 Записывает в m_format значение iso_format_specifier
```

<a id="sym-1635974"></a>

## boost::date_time::date_input_facet::set_iso_extended_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 494 · function

```
void boost::date_time::date_input_facet::set_iso_extended_format()
```

Выполняет присваивание m_format из iso_format_extended_specifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 494–497

```
496 Записывает в m_format значение iso_format_extended_specifier
```

<a id="sym-1635975"></a>

## boost::date_time::date_input_facet::month_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 498 · function

```
void boost::date_time::date_input_facet::month_format(const char_type * const format_str)
```

Выполняет присваивание m_month_format из format_str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–500

```
499 Записывает в m_month_format значение format_str
```

<a id="sym-1635976"></a>

## boost::date_time::date_input_facet::weekday_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 501 · function

```
void boost::date_time::date_input_facet::weekday_format(const char_type * const format_str)
```

Выполняет присваивание m_weekday_format из format_str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 501–503

```
502 Записывает в m_weekday_format значение format_str
```

<a id="sym-1635977"></a>

## boost::date_time::date_input_facet::year_format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 504 · function

```
void boost::date_time::date_input_facet::year_format(const char_type * const format_str)
```

Выполняет присваивание m_year_format из format_str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 504–506

```
505 Записывает в m_year_format значение format_str
```

<a id="sym-1635978"></a>

## boost::date_time::date_input_facet::period_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 508 · function

```
void boost::date_time::date_input_facet::period_parser(period_parser_type per_parser)
```

Выполняет присваивание m_period_parser из per_parser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 508–510

```
509 Записывает в m_period_parser значение per_parser
```

<a id="sym-1635979"></a>

## boost::date_time::date_input_facet::short_weekday_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 511 · function

```
void boost::date_time::date_input_facet::short_weekday_names(const input_collection_type & weekday_names)
```

Передаёт управление m_parser.short_weekday_names с аргументами weekday_names. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает m_parser.short_weekday_names(weekday_names)
```

<a id="sym-1635980"></a>

## boost::date_time::date_input_facet::long_weekday_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 515 · function

```
void boost::date_time::date_input_facet::long_weekday_names(const input_collection_type & weekday_names)
```

Передаёт управление m_parser.long_weekday_names с аргументами weekday_names. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает m_parser.long_weekday_names(weekday_names)
```

<a id="sym-1635981"></a>

## boost::date_time::date_input_facet::short_month_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 520 · function

```
void boost::date_time::date_input_facet::short_month_names(const input_collection_type & month_names)
```

Передаёт управление m_parser.short_month_names с аргументами month_names. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает m_parser.short_month_names(month_names)
```

<a id="sym-1635982"></a>

## boost::date_time::date_input_facet::long_month_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 525 · function

```
void boost::date_time::date_input_facet::long_month_names(const input_collection_type & month_names)
```

Передаёт управление m_parser.long_month_names с аргументами month_names. Сам вызов записан как отдельная инструкция.

AST · строки 525–528

```
527 Вызывает m_parser.long_month_names(month_names)
```

<a id="sym-1635983"></a>

## boost::date_time::date_input_facet::date_gen_element_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 530 · function

```
void boost::date_time::date_input_facet::date_gen_element_strings(const input_collection_type & col)
```

Передаёт управление m_date_gen_parser.element_strings с аргументами col. Сам вызов записан как отдельная инструкция.

AST · строки 530–533

```
532 Вызывает m_date_gen_parser.element_strings(col)
```

<a id="sym-1635984"></a>

## boost::date_time::date_input_facet::date_gen_element_strings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 534 · function

```
void boost::date_time::date_input_facet::date_gen_element_strings(const string_type & first,const string_type & second,const string_type & third,const string_type & fourth,const string_type & fifth,const string_type & last,const string_type & before,const string_type & after,const string_type & of)
```

Передаёт управление m_date_gen_parser.element_strings с аргументами first,second,third,fourth,fifth,last,before,after,of. Сам вызов записан как отдельная инструкция.

AST · строки 534–546

```
545 Вызывает m_date_gen_parser.element_strings(first,second,third,fourth,fifth,last,before,after,of)
```

<a id="sym-1635985"></a>

## boost::date_time::date_input_facet::special_values_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 548 · function

```
void boost::date_time::date_input_facet::special_values_parser(special_values_parser_type sv_parser)
```

Выполняет присваивание m_sv_parser из sv_parser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 548–551

```
550 Записывает в m_sv_parser значение sv_parser
```

<a id="sym-1635986"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 553 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base &,date_type & d) const
```

AST · строки 553–560

```
558 Записывает в d значение m_parser.parse_date(from, to, m_format, m_sv_parser)
559 Возвращает from
```

<a id="sym-1635987"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 561 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base &,month_type & m) const
```

AST · строки 561–568

```
566 Записывает в m значение m_parser.parse_month(from, to, m_month_format)
567 Возвращает from
```

<a id="sym-1635988"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 569 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base &,day_of_week_type & wd) const
```

AST · строки 569–576

```
574 Записывает в wd значение m_parser.parse_weekday(from, to, m_weekday_format)
575 Возвращает from
```

<a id="sym-1635989"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 578 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base &,day_type & d) const
```

AST · строки 578–585

```
583 Записывает в d значение m_parser.parse_var_day_of_month(from, to)
584 Возвращает from
```

<a id="sym-1635990"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 586 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base &,year_type & y) const
```

AST · строки 586–593

```
591 Записывает в y значение m_parser.parse_year(from, to, m_year_format)
592 Возвращает from
```

<a id="sym-1635991"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 594 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base & a_ios,duration_type & dd) const
```

AST с фрагментами · строки 594–641

```
600 Цикл с условием — while(std::isspace(*from) && from != to)
600   Операция — ++from
606 Объявляет — char_type c = '\0';
608 Если (*from == '-' || *from == '+')
609   Записывает в c значение *from
611 Операция — typedef std::num_get<CharT, InItrT> num_get;
612 Объявляет — typename duration_type::duration_rep_type val = 0;
613 Объявляет — std::ios_base::iostate err = std::ios_base::goodbit;
615 Если (std::has_facet<num_get>(a_ios.getloc()))
616   Записывает в from значение std::use_facet<num_get>(a_ios.getloc()).get(from, to, a_ios, err, val)
618 Иначе
619   Объявляет — num_get* ng = new num_get();
620   Объявляет — std::locale l = std::locale(a_ios.getloc(), ng);
621   Вызывает a_ios.imbue(l)
622   Записывает в from значение ng->get(from, to, a_ios, err, val)
624 Если (err & std::ios_base::failbit)
625   Операция — typedef typename special_values_parser_type::match_results match_results;
626   Объявляет — match_results mr;
627   Если (c == '-' || c == '+')
628     Обновляет mr.cache операцией += с c
630   Вызывает m_sv_parser.match(from, to, mr)
631   Если (mr.current_match == match_results::PARSE_ERROR)
632     Вызывает boost::throw_exception(std::ios_base::failure("Parse failed. No match found for '" + mr.cache + "'"))
633     Фрагмент с неоднозначным синтаксисом — BOOST_DATE_TIME_UNREACHABLE_EXPRESSION(return from)
633     Операция — ;
635   Записывает в dd значение duration_type(static_cast<special_values>(mr.current_match))
637 Иначе
638   Записывает в dd значение duration_type(val)
640 Возвращает from
```

<a id="sym-1635992"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 642 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base & a_ios,period_type & p) const
```

AST · строки 642–649

```
647 Записывает в p значение m_period_parser.get_period(from, to, a_ios, p, duration_type::unit(), *this)
648 Возвращает from
```

<a id="sym-1635993"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 650 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base & a_ios,nth_kday_type & nkd) const
```

AST · строки 650–657

```
655 Записывает в nkd значение m_date_gen_parser.get_nth_kday_type(from, to, a_ios, *this)
656 Возвращает from
```

<a id="sym-1635994"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 658 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base & a_ios,partial_date_type & pd) const
```

AST · строки 658–666

```
664 Записывает в pd значение m_date_gen_parser.get_partial_date_type(from, to, a_ios, *this)
665 Возвращает from
```

<a id="sym-1635995"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 667 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base & a_ios,first_kday_type & fkd) const
```

AST · строки 667–674

```
672 Записывает в fkd значение m_date_gen_parser.get_first_kday_type(from, to, a_ios, *this)
673 Возвращает from
```

<a id="sym-1635996"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 675 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base & a_ios,last_kday_type & lkd) const
```

AST · строки 675–682

```
680 Записывает в lkd значение m_date_gen_parser.get_last_kday_type(from, to, a_ios, *this)
681 Возвращает from
```

<a id="sym-1635997"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 683 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base & a_ios,kday_before_type & fkb) const
```

AST · строки 683–690

```
688 Записывает в fkb значение m_date_gen_parser.get_kday_before_type(from, to, a_ios, *this)
689 Возвращает from
```

<a id="sym-1635998"></a>

## boost::date_time::date_input_facet::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_facet.hpp, строка 691 · function

```
InItrT boost::date_time::date_input_facet::get(InItrT & from,InItrT & to,std::ios_base & a_ios,kday_after_type & fka) const
```

AST · строки 691–698

```
696 Записывает в fka значение m_date_gen_parser.get_kday_after_type(from, to, a_ios, *this)
697 Возвращает from
```

<a id="sym-1635999"></a>

## boost::date_time::simple_format::not_a_date

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_format_simple.hpp, строка 23 · function

```
const charT * boost::date_time::simple_format::not_a_date()
```

AST · строки 23–26

```
25 Возвращает "not-a-date-time"
```

<a id="sym-1636000"></a>

## boost::date_time::simple_format::pos_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/date_time/date_format_simple.hpp, строка 28 · function

```
const charT * boost::date_time::simple_format::pos_infinity()
```

AST · строки 28–31

```
30 Возвращает "+infinity"
```

