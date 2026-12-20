# Записи 1763001–1764000

[По модулям](README.md) · [Предыдущий том](symbols-1763.md) · [Следующий том](symbols-1765.md)

<a id="sym-1763001"></a>

## boost::unordered::concurrent_flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 667 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_flat_map::try_emplace(K && k,Args &&...args)
```

AST · строки 667–671

```
669 Возвращает table_.try_emplace( std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-1763002"></a>

## boost::unordered::concurrent_flat_map::try_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 674 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_or_visit(key_type const & k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 674–680

```
677 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg, Args...)
678 Возвращает table_.try_emplace_or_visit( k, std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763003"></a>

## boost::unordered::concurrent_flat_map::try_emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 683 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_or_cvisit(key_type const & k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 683–689

```
686 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
687 Возвращает table_.try_emplace_or_cvisit( k, std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763004"></a>

## boost::unordered::concurrent_flat_map::try_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 692 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_or_visit(key_type && k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 692–698

```
695 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg, Args...)
696 Возвращает table_.try_emplace_or_visit( std::move(k), std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763005"></a>

## boost::unordered::concurrent_flat_map::try_emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 701 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_or_cvisit(key_type && k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 701–707

```
704 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
705 Возвращает table_.try_emplace_or_cvisit( std::move(k), std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763006"></a>

## boost::unordered::concurrent_flat_map::try_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 710 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_or_visit(K && k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 710–716

```
713 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg, Args...)
714 Возвращает table_.try_emplace_or_visit(std::forward<K>(k), std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763007"></a>

## boost::unordered::concurrent_flat_map::try_emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 719 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_or_cvisit(K && k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 719–725

```
722 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
723 Возвращает table_.try_emplace_or_cvisit(std::forward<K>(k), std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763008"></a>

## boost::unordered::concurrent_flat_map::try_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 728 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_and_visit(key_type const & k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 728–737

```
731 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
733 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg2, Args...)
734 Возвращает table_.try_emplace_and_visit( k, std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763009"></a>

## boost::unordered::concurrent_flat_map::try_emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 740 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_and_cvisit(key_type const & k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 740–749

```
743 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
745 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
746 Возвращает table_.try_emplace_and_cvisit( k, std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763010"></a>

## boost::unordered::concurrent_flat_map::try_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 752 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_and_visit(key_type && k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 752–761

```
755 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
757 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg2, Args...)
758 Возвращает table_.try_emplace_and_visit( std::move(k), std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763011"></a>

## boost::unordered::concurrent_flat_map::try_emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 764 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_and_cvisit(key_type && k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 764–773

```
767 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
769 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
770 Возвращает table_.try_emplace_and_cvisit( std::move(k), std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763012"></a>

## boost::unordered::concurrent_flat_map::try_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 776 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_and_visit(K && k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 776–785

```
779 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
781 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg2, Args...)
782 Возвращает table_.try_emplace_and_visit(std::forward<K>(k), std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763013"></a>

## boost::unordered::concurrent_flat_map::try_emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 788 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::try_emplace_and_cvisit(K && k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 788–797

```
791 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
793 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
794 Возвращает table_.try_emplace_and_cvisit(std::forward<K>(k), std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763014"></a>

## boost::unordered::concurrent_flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 799 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_map::erase(key_type const & k)
```

Возвращает результат table_.erase с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–802

```
801 Возвращает table_.erase(k)
```

<a id="sym-1763015"></a>

## boost::unordered::concurrent_flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 807 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_flat_map::erase(K && k)
```

AST · строки 807–810

```
809 Возвращает table_.erase(std::forward<K>(k))
```

<a id="sym-1763016"></a>

## boost::unordered::concurrent_flat_map::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 813 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_map::erase_if(key_type const & k,F f)
```

Возвращает результат table_.erase_if с аргументами k, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–816

```
815 Возвращает table_.erase_if(k, f)
```

<a id="sym-1763017"></a>

## boost::unordered::concurrent_flat_map::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 823 · function

```
boost::unordered::concurrent_flat_map::erase_if(K && k,F f)
```

AST · строки 823–826

```
825 Возвращает table_.erase_if(std::forward<K>(k), f)
```

<a id="sym-1763018"></a>

## boost::unordered::concurrent_flat_map::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 832 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_flat_map::erase_if(ExecPolicy && p,F f)
```

AST с фрагментами · строки 832–836

```
834 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy) table_.erase_if(p, f)
```

<a id="sym-1763019"></a>

## boost::unordered::concurrent_flat_map::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 839 · function

```
size_type boost::unordered::concurrent_flat_map::erase_if(F f)
```

Возвращает результат table_.erase_if с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–839

```
839 Возвращает table_.erase_if(f)
```

<a id="sym-1763020"></a>

## boost::unordered::concurrent_flat_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 841 · function

```
void boost::unordered::concurrent_flat_map::swap(concurrent_flat_map & other)
```

Возвращает результат table_.swap с аргументами other.table_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–846

```
845 Возвращает table_.swap(other.table_)
```

<a id="sym-1763021"></a>

## boost::unordered::concurrent_flat_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 848 · function

```
void boost::unordered::concurrent_flat_map::clear()
```

Передаёт управление table_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 848–848

```
848 Вызывает table_.clear()
```

<a id="sym-1763022"></a>

## boost::unordered::concurrent_flat_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 851 · function

```
size_type boost::unordered::concurrent_flat_map::merge(concurrent_flat_map<Key,T,H2,P2,Allocator> & x)
```

AST · строки 851–855

```
853 Вызывает BOOST_ASSERT(get_allocator() == x.get_allocator())
854 Возвращает table_.merge(x.table_)
```

<a id="sym-1763023"></a>

## boost::unordered::concurrent_flat_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 858 · function

```
size_type boost::unordered::concurrent_flat_map::merge(concurrent_flat_map<Key,T,H2,P2,Allocator> && x)
```

Возвращает результат merge с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–861

```
860 Возвращает merge(x)
```

<a id="sym-1763024"></a>

## boost::unordered::concurrent_flat_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 863 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_map::count(key_type const & k) const
```

Возвращает результат table_.count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает table_.count(k)
```

<a id="sym-1763025"></a>

## boost::unordered::concurrent_flat_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 871 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_flat_map::count(K const & k)
```

Возвращает результат table_.count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает table_.count(k)
```

<a id="sym-1763026"></a>

## boost::unordered::concurrent_flat_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 876 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_map::contains(key_type const & k) const
```

Возвращает результат table_.contains с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–879

```
878 Возвращает table_.contains(k)
```

<a id="sym-1763027"></a>

## boost::unordered::concurrent_flat_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 884 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_flat_map::contains(K const & k) const
```

Возвращает результат table_.contains с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–887

```
886 Возвращает table_.contains(k)
```

<a id="sym-1763028"></a>

## boost::unordered::concurrent_flat_map::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 891 · function

```
size_type boost::unordered::concurrent_flat_map::bucket_count() const
```

Возвращает результат table_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает table_.capacity()
```

<a id="sym-1763029"></a>

## boost::unordered::concurrent_flat_map::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 893 · function

```
float boost::unordered::concurrent_flat_map::load_factor() const
```

Возвращает результат table_.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–893

```
893 Возвращает table_.load_factor()
```

<a id="sym-1763030"></a>

## boost::unordered::concurrent_flat_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 894 · function

```
float boost::unordered::concurrent_flat_map::max_load_factor() const
```

Возвращает результат table_.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–897

```
896 Возвращает table_.max_load_factor()
```

<a id="sym-1763031"></a>

## boost::unordered::concurrent_flat_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 898 · function

```
void boost::unordered::concurrent_flat_map::max_load_factor(float)
```

AST · строки 898–898

```
898 Пустое тело функции.
```

<a id="sym-1763032"></a>

## boost::unordered::concurrent_flat_map::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 899 · function

```
size_type boost::unordered::concurrent_flat_map::max_load() const
```

Возвращает результат table_.max_load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–899

```
899 Возвращает table_.max_load()
```

<a id="sym-1763033"></a>

## boost::unordered::concurrent_flat_map::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 901 · function

```
void boost::unordered::concurrent_flat_map::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 901–901

```
901 Вызывает table_.rehash(n)
```

<a id="sym-1763034"></a>

## boost::unordered::concurrent_flat_map::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 902 · function

```
void boost::unordered::concurrent_flat_map::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 902–902

```
902 Вызывает table_.reserve(n)
```

<a id="sym-1763035"></a>

## boost::unordered::concurrent_flat_map::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 907 · function

```
stats boost::unordered::concurrent_flat_map::get_stats() const
```

Возвращает результат table_.get_stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 907–907

```
907 Возвращает table_.get_stats()
```

<a id="sym-1763036"></a>

## boost::unordered::concurrent_flat_map::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 909 · function

```
void boost::unordered::concurrent_flat_map::reset_stats()
```

Передаёт управление table_.reset_stats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 909–909

```
909 Вызывает table_.reset_stats()
```

<a id="sym-1763037"></a>

## boost::unordered::concurrent_flat_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 914 · function

```
allocator_type boost::unordered::concurrent_flat_map::get_allocator() const
```

Возвращает результат table_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает table_.get_allocator()
```

<a id="sym-1763038"></a>

## boost::unordered::concurrent_flat_map::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 919 · function

```
hasher boost::unordered::concurrent_flat_map::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–919

```
919 Возвращает table_.hash_function()
```

<a id="sym-1763039"></a>

## boost::unordered::concurrent_flat_map::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 920 · function

```
key_equal boost::unordered::concurrent_flat_map::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–920

```
920 Возвращает table_.key_eq()
```

<a id="sym-1763040"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 924 · function

```
bool boost::unordered::operator ==(concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

Результат определяет оператор == для левого операнда lhs.table_ и правого операнда rhs.table_.

AST · строки 924–929

```
928 Возвращает lhs.table_ == rhs.table_
```

<a id="sym-1763041"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 932 · function

```
bool boost::unordered::operator !=(concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

AST · строки 932–937

```
936 Возвращает !(lhs == rhs)
```

<a id="sym-1763042"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 940 · function

```
void boost::unordered::swap(concurrent_flat_map<Key,T,Hash,Pred,Alloc> & x,concurrent_flat_map<Key,T,Hash,Pred,Alloc> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 940–945

```
944 Вызывает x.swap(y)
```

<a id="sym-1763043"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 948 · function

```
concurrent_flat_map<K,T,H,P,A>::size_type boost::unordered::erase_if(concurrent_flat_map<K,T,H,P,A> & c,Predicate pred)
```

Возвращает результат c.table_.erase_if с аргументами pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 948–952

```
951 Возвращает c.table_.erase_if(pred)
```

<a id="sym-1763044"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 955 · function

```
void boost::unordered::serialize(Archive & ar,concurrent_flat_map<K,V,H,KE,A> & c,unsigned int)
```

AST · строки 955–959

```
958 Операция — ar & core::make_nvp("table",c.table_)
```

<a id="sym-1763045"></a>

## boost::unordered::concurrent_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 974 · prototype

```
boost::unordered::concurrent_flat_map(InputIterator,InputIterator,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1763046"></a>

## boost::unordered::concurrent_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 989 · prototype

```
boost::unordered::concurrent_flat_map(std::initializer_list<std::pair<Key,T>>,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1763047"></a>

## boost::unordered::concurrent_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 998 · prototype

```
boost::unordered::concurrent_flat_map(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763048"></a>

## boost::unordered::concurrent_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 1009 · prototype

```
boost::unordered::concurrent_flat_map(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763049"></a>

## boost::unordered::concurrent_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 1021 · prototype

```
boost::unordered::concurrent_flat_map(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763050"></a>

## boost::unordered::concurrent_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 1031 · prototype

```
boost::unordered::concurrent_flat_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763051"></a>

## boost::unordered::concurrent_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 1038 · prototype

```
boost::unordered::concurrent_flat_map(std::initializer_list<std::pair<Key,T>>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763052"></a>

## boost::unordered::concurrent_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map.hpp, строка 1046 · prototype

```
boost::unordered::concurrent_flat_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763053"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map_fwd.hpp, строка 34 · prototype

```
bool boost::unordered::operator ==(concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763040)

<a id="sym-1763054"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map_fwd.hpp, строка 39 · prototype

```
bool boost::unordered::operator !=(concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763041)

<a id="sym-1763055"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map_fwd.hpp, строка 44 · prototype

```
void boost::unordered::swap(concurrent_flat_map<Key,T,Hash,Pred,Alloc> & x,concurrent_flat_map<Key,T,Hash,Pred,Alloc> & y)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763042)

<a id="sym-1763056"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_map_fwd.hpp, строка 49 · prototype

```
concurrent_flat_map<K,T,H,P,A>::size_type boost::unordered::erase_if(concurrent_flat_map<K,T,H,P,A> & c,Predicate pred)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763043)

<a id="sym-1763057"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 79 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set()
```

AST · строки 79–82

```
80 Инициализирует — : concurrent_flat_set(detail::foa::default_bucket_count)
81 Пустое тело функции.
```

<a id="sym-1763058"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 84 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(size_type n,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 84–89

```
87 Инициализирует — : table_(n, hf, eql, a)
88 Пустое тело функции.
```

<a id="sym-1763059"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 92 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(InputIterator f,InputIterator l,size_type n=detail::foa::default_bucket_count,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 92–99

```
96 Инициализирует — : table_(n, hf, eql, a)
98 Вызывает this->insert(f, l)
```

<a id="sym-1763060"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 101 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(concurrent_flat_set const & rhs)
```

AST · строки 101–106

```
102 Инициализирует — : table_(rhs.table_, boost::allocator_select_on_container_copy_construction( rhs.get_allocator()))
105 Пустое тело функции.
```

<a id="sym-1763061"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 108 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(concurrent_flat_set && rhs)
```

AST · строки 108–111

```
109 Инициализирует — : table_(std::move(rhs.table_))
110 Пустое тело функции.
```

<a id="sym-1763062"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 114 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(InputIterator f,InputIterator l,allocator_type const & a)
```

AST · строки 114–118

```
116 Инициализирует — : concurrent_flat_set(f, l, 0, hasher(), key_equal(), a)
117 Пустое тело функции.
```

<a id="sym-1763063"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 120 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(allocator_type const & a)
```

AST · строки 120–123

```
121 Инициализирует — : table_(detail::foa::default_bucket_count, hasher(), key_equal(), a)
122 Пустое тело функции.
```

<a id="sym-1763064"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 125 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(concurrent_flat_set const & rhs,allocator_type const & a)
```

AST · строки 125–129

```
127 Инициализирует — : table_(rhs.table_, a)
128 Пустое тело функции.
```

<a id="sym-1763065"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 131 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(concurrent_flat_set && rhs,allocator_type const & a)
```

AST · строки 131–134

```
132 Инициализирует — : table_(std::move(rhs.table_), a)
133 Пустое тело функции.
```

<a id="sym-1763066"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 136 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(std::initializer_list<value_type> il,size_type n=detail::foa::default_bucket_count,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 136–143

```
140 Инициализирует — : concurrent_flat_set(n, hf, eql, a)
142 Вызывает this->insert(il.begin(), il.end())
```

<a id="sym-1763067"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 145 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(size_type n,const allocator_type & a)
```

AST · строки 145–148

```
146 Инициализирует — : concurrent_flat_set(n, hasher(), key_equal(), a)
147 Пустое тело функции.
```

<a id="sym-1763068"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 150 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 150–154

```
152 Инициализирует — : concurrent_flat_set(n, hf, key_equal(), a)
153 Пустое тело функции.
```

<a id="sym-1763069"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 157 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(InputIterator f,InputIterator l,size_type n,const allocator_type & a)
```

AST · строки 157–161

```
159 Инициализирует — : concurrent_flat_set(f, l, n, hasher(), key_equal(), a)
160 Пустое тело функции.
```

<a id="sym-1763070"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 164 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(InputIterator f,InputIterator l,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 164–168

```
166 Инициализирует — : concurrent_flat_set(f, l, n, hf, key_equal(), a)
167 Пустое тело функции.
```

<a id="sym-1763071"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 170 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 170–175

```
172 Инициализирует — : concurrent_flat_set( il, detail::foa::default_bucket_count, hasher(), key_equal(), a)
174 Пустое тело функции.
```

<a id="sym-1763072"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 177 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(std::initializer_list<value_type> il,size_type n,const allocator_type & a)
```

AST · строки 177–181

```
179 Инициализирует — : concurrent_flat_set(il, n, hasher(), key_equal(), a)
180 Пустое тело функции.
```

<a id="sym-1763073"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 183 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(std::initializer_list<value_type> il,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 183–187

```
185 Инициализирует — : concurrent_flat_set(il, n, hf, key_equal(), a)
186 Пустое тело функции.
```

<a id="sym-1763074"></a>

## boost::unordered::concurrent_flat_set::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 191 · function

```
boost::unordered::concurrent_flat_set::concurrent_flat_set(unordered_flat_set<Key,Hash,Pred,Allocator> && other)
```

AST · строки 191–195

```
193 Инициализирует — : table_(std::move(other.table_))
194 Пустое тело функции.
```

<a id="sym-1763075"></a>

## boost::unordered::concurrent_flat_set::~concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 197 · prototype

```
boost::unordered::concurrent_flat_set::~concurrent_flat_set()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1763076"></a>

## boost::unordered::concurrent_flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 199 · function

```
concurrent_flat_set & boost::unordered::concurrent_flat_set::operator =(concurrent_flat_set const & rhs)
```

Границы Ctags · строки 199–203

```
201 Записывает в table_ значение rhs.table_
202 Возвращает *this
```

<a id="sym-1763077"></a>

## boost::unordered::concurrent_flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 205 · function

```
concurrent_flat_set & boost::unordered::concurrent_flat_set::operator =(concurrent_flat_set && rhs)
```

Границы Ctags · строки 205–212

```
210 Записывает в table_ значение std::move(rhs.table_)
211 Возвращает *this
```

<a id="sym-1763078"></a>

## boost::unordered::concurrent_flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 214 · function

```
concurrent_flat_set & boost::unordered::concurrent_flat_set::operator =(std::initializer_list<value_type> ilist)
```

Границы Ctags · строки 214–218

```
216 Записывает в table_ значение ilist
217 Возвращает *this
```

<a id="sym-1763079"></a>

## boost::unordered::concurrent_flat_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 223 · function

```
size_type boost::unordered::concurrent_flat_set::size() const
```

Возвращает результат table_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает table_.size()
```

<a id="sym-1763080"></a>

## boost::unordered::concurrent_flat_set::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 224 · function

```
size_type boost::unordered::concurrent_flat_set::max_size() const
```

Возвращает результат table_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает table_.max_size()
```

<a id="sym-1763081"></a>

## boost::unordered::concurrent_flat_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 226 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::concurrent_flat_set::empty() const
```

AST · строки 226–229

```
228 Возвращает size() == 0
```

<a id="sym-1763082"></a>

## boost::unordered::concurrent_flat_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 232 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_set::visit(key_type const & k,F f)
```

AST с фрагментами · строки 232–236

```
234 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
235 Возвращает table_.visit(k, f)
```

<a id="sym-1763083"></a>

## boost::unordered::concurrent_flat_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 239 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_set::visit(key_type const & k,F f) const
```

AST с фрагментами · строки 239–243

```
241 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
242 Возвращает table_.visit(k, f)
```

<a id="sym-1763084"></a>

## boost::unordered::concurrent_flat_set::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 246 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_set::cvisit(key_type const & k,F f) const
```

AST с фрагментами · строки 246–250

```
248 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
249 Возвращает table_.visit(k, f)
```

<a id="sym-1763085"></a>

## boost::unordered::concurrent_flat_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 255 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_flat_set::visit(K && k,F f)
```

AST с фрагментами · строки 255–259

```
257 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
258 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763086"></a>

## boost::unordered::concurrent_flat_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 264 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_flat_set::visit(K && k,F f) const
```

AST с фрагментами · строки 264–268

```
266 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
267 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763087"></a>

## boost::unordered::concurrent_flat_set::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 273 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_flat_set::cvisit(K && k,F f) const
```

AST с фрагментами · строки 273–277

```
275 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
276 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763088"></a>

## boost::unordered::concurrent_flat_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 281 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_flat_set::visit(FwdIterator first,FwdIterator last,F f)
```

AST с фрагментами · строки 281–286

```
283 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
284 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
285 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763089"></a>

## boost::unordered::concurrent_flat_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 290 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_flat_set::visit(FwdIterator first,FwdIterator last,F f) const
```

AST с фрагментами · строки 290–295

```
292 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
293 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
294 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763090"></a>

## boost::unordered::concurrent_flat_set::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 299 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_flat_set::cvisit(FwdIterator first,FwdIterator last,F f) const
```

AST с фрагментами · строки 299–304

```
301 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
302 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
303 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763091"></a>

## boost::unordered::concurrent_flat_set::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 306 · function

```
size_type boost::unordered::concurrent_flat_set::visit_all(F f)
```

AST с фрагментами · строки 306–310

```
308 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
309 Возвращает table_.visit_all(f)
```

<a id="sym-1763092"></a>

## boost::unordered::concurrent_flat_set::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 312 · function

```
size_type boost::unordered::concurrent_flat_set::visit_all(F f) const
```

AST с фрагментами · строки 312–316

```
314 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
315 Возвращает table_.visit_all(f)
```

<a id="sym-1763093"></a>

## boost::unordered::concurrent_flat_set::cvisit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 318 · function

```
size_type boost::unordered::concurrent_flat_set::cvisit_all(F f) const
```

AST с фрагментами · строки 318–322

```
320 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
321 Возвращает table_.cvisit_all(f)
```

<a id="sym-1763094"></a>

## boost::unordered::concurrent_flat_set::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 328 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_flat_set::visit_all(ExecPolicy && p,F f)
```

AST с фрагментами · строки 328–333

```
330 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
331 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
332 Вызывает table_.visit_all(p, f)
```

<a id="sym-1763095"></a>

## boost::unordered::concurrent_flat_set::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 338 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_flat_set::visit_all(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 338–343

```
340 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
341 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
342 Вызывает table_.visit_all(p, f)
```

<a id="sym-1763096"></a>

## boost::unordered::concurrent_flat_set::cvisit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 348 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_flat_set::cvisit_all(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 348–353

```
350 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
351 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
352 Вызывает table_.cvisit_all(p, f)
```

<a id="sym-1763097"></a>

## boost::unordered::concurrent_flat_set::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 356 · function

```
bool boost::unordered::concurrent_flat_set::visit_while(F f)
```

AST с фрагментами · строки 356–360

```
358 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
359 Возвращает table_.visit_while(f)
```

<a id="sym-1763098"></a>

## boost::unordered::concurrent_flat_set::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 362 · function

```
bool boost::unordered::concurrent_flat_set::visit_while(F f) const
```

AST с фрагментами · строки 362–366

```
364 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
365 Возвращает table_.visit_while(f)
```

<a id="sym-1763099"></a>

## boost::unordered::concurrent_flat_set::cvisit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 368 · function

```
bool boost::unordered::concurrent_flat_set::cvisit_while(F f) const
```

AST с фрагментами · строки 368–372

```
370 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
371 Возвращает table_.cvisit_while(f)
```

<a id="sym-1763100"></a>

## boost::unordered::concurrent_flat_set::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 378 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_flat_set::visit_while(ExecPolicy && p,F f)
```

AST с фрагментами · строки 378–383

```
380 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
381 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
382 Возвращает table_.visit_while(p, f)
```

<a id="sym-1763101"></a>

## boost::unordered::concurrent_flat_set::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 388 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_flat_set::visit_while(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 388–393

```
390 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
391 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
392 Возвращает table_.visit_while(p, f)
```

<a id="sym-1763102"></a>

## boost::unordered::concurrent_flat_set::cvisit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 398 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_flat_set::cvisit_while(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 398–403

```
400 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
401 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
402 Возвращает table_.cvisit_while(p, f)
```

<a id="sym-1763103"></a>

## boost::unordered::concurrent_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 409 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert(value_type const & obj)
```

Возвращает результат table_.insert с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает table_.insert(obj)
```

<a id="sym-1763104"></a>

## boost::unordered::concurrent_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 414 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert(value_type && obj)
```

AST · строки 414–417

```
416 Возвращает table_.insert(std::move(obj))
```

<a id="sym-1763105"></a>

## boost::unordered::concurrent_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 423 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_flat_set::insert(K && k)
```

AST · строки 423–426

```
425 Возвращает table_.try_emplace(std::forward<K>(k))
```

<a id="sym-1763106"></a>

## boost::unordered::concurrent_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 429 · function

```
size_type boost::unordered::concurrent_flat_set::insert(InputIterator begin,InputIterator end)
```

AST · строки 429–436

```
431 Объявляет — size_type count_elements = 0;
432 Цикл — for (auto pos = begin; pos != end; ++pos, ++count_elements)
433   Вызывает table_.emplace(*pos)
435 Возвращает count_elements
```

<a id="sym-1763107"></a>

## boost::unordered::concurrent_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 438 · function

```
size_type boost::unordered::concurrent_flat_set::insert(std::initializer_list<value_type> ilist)
```

AST · строки 438–441

```
440 Возвращает this->insert(ilist.begin(), ilist.end())
```

<a id="sym-1763108"></a>

## boost::unordered::concurrent_flat_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 444 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert_or_visit(value_type const & obj,F f)
```

AST с фрагментами · строки 444–448

```
446 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
447 Возвращает table_.insert_or_visit(obj, f)
```

<a id="sym-1763109"></a>

## boost::unordered::concurrent_flat_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 451 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert_or_visit(value_type && obj,F f)
```

AST с фрагментами · строки 451–455

```
453 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
454 Возвращает table_.insert_or_visit(std::move(obj), f)
```

<a id="sym-1763110"></a>

## boost::unordered::concurrent_flat_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 461 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_flat_set::insert_or_visit(K && k,F f)
```

AST с фрагментами · строки 461–465

```
463 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
464 Возвращает table_.try_emplace_or_visit(std::forward<K>(k), f)
```

<a id="sym-1763111"></a>

## boost::unordered::concurrent_flat_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 468 · function

```
size_type boost::unordered::concurrent_flat_set::insert_or_visit(InputIterator first,InputIterator last,F f)
```

AST с фрагментами · строки 468–476

```
470 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
471 Объявляет — size_type count_elements = 0;
472 Цикл — for (; first != last; ++first, ++count_elements)
473   Вызывает table_.emplace_or_visit(*first, f)
475 Возвращает count_elements
```

<a id="sym-1763112"></a>

## boost::unordered::concurrent_flat_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 479 · function

```
size_type boost::unordered::concurrent_flat_set::insert_or_visit(std::initializer_list<value_type> ilist,F f)
```

AST с фрагментами · строки 479–483

```
481 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
482 Возвращает this->insert_or_visit(ilist.begin(), ilist.end(), std::ref(f))
```

<a id="sym-1763113"></a>

## boost::unordered::concurrent_flat_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 486 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert_or_cvisit(value_type const & obj,F f)
```

AST с фрагментами · строки 486–490

```
488 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
489 Возвращает table_.insert_or_cvisit(obj, f)
```

<a id="sym-1763114"></a>

## boost::unordered::concurrent_flat_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 493 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert_or_cvisit(value_type && obj,F f)
```

AST с фрагментами · строки 493–497

```
495 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
496 Возвращает table_.insert_or_cvisit(std::move(obj), f)
```

<a id="sym-1763115"></a>

## boost::unordered::concurrent_flat_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 503 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_flat_set::insert_or_cvisit(K && k,F f)
```

AST с фрагментами · строки 503–507

```
505 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
506 Возвращает table_.try_emplace_or_cvisit(std::forward<K>(k), f)
```

<a id="sym-1763116"></a>

## boost::unordered::concurrent_flat_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 510 · function

```
size_type boost::unordered::concurrent_flat_set::insert_or_cvisit(InputIterator first,InputIterator last,F f)
```

AST с фрагментами · строки 510–518

```
512 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
513 Объявляет — size_type count_elements = 0;
514 Цикл — for (; first != last; ++first, ++count_elements)
515   Вызывает table_.emplace_or_cvisit(*first, f)
517 Возвращает count_elements
```

<a id="sym-1763117"></a>

## boost::unordered::concurrent_flat_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 521 · function

```
size_type boost::unordered::concurrent_flat_set::insert_or_cvisit(std::initializer_list<value_type> ilist,F f)
```

AST с фрагментами · строки 521–525

```
523 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
524 Возвращает this->insert_or_cvisit(ilist.begin(), ilist.end(), std::ref(f))
```

<a id="sym-1763118"></a>

## boost::unordered::concurrent_flat_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 528 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert_and_visit(value_type const & obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 528–534

```
531 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
532 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
533 Возвращает table_.insert_and_visit(obj, f1, f2)
```

<a id="sym-1763119"></a>

## boost::unordered::concurrent_flat_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 537 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert_and_visit(value_type && obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 537–542

```
539 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
540 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
541 Возвращает table_.insert_and_visit(std::move(obj), f1, f2)
```

<a id="sym-1763120"></a>

## boost::unordered::concurrent_flat_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 548 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_flat_set::insert_and_visit(K && k,F1 f1,F2 f2)
```

AST с фрагментами · строки 548–553

```
550 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
551 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
552 Возвращает table_.try_emplace_and_visit(std::forward<K>(k), f1, f2)
```

<a id="sym-1763121"></a>

## boost::unordered::concurrent_flat_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 556 · function

```
size_type boost::unordered::concurrent_flat_set::insert_and_visit(InputIterator first,InputIterator last,F1 f1,F2 f2)
```

AST с фрагментами · строки 556–566

```
559 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
560 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
561 Объявляет — size_type count_elements = 0;
562 Цикл — for (; first != last; ++first, ++count_elements)
563   Вызывает table_.emplace_and_visit(*first, f1, f2)
565 Возвращает count_elements
```

<a id="sym-1763122"></a>

## boost::unordered::concurrent_flat_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 569 · function

```
size_type boost::unordered::concurrent_flat_set::insert_and_visit(std::initializer_list<value_type> ilist,F1 f1,F2 f2)
```

AST с фрагментами · строки 569–575

```
571 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
572 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
573 Возвращает this->insert_and_visit( ilist.begin(), ilist.end(), std::ref(f1), std::ref(f2))
```

<a id="sym-1763123"></a>

## boost::unordered::concurrent_flat_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 578 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert_and_cvisit(value_type const & obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 578–584

```
581 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
582 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
583 Возвращает table_.insert_and_cvisit(obj, f1, f2)
```

<a id="sym-1763124"></a>

## boost::unordered::concurrent_flat_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 587 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::insert_and_cvisit(value_type && obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 587–592

```
589 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
590 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
591 Возвращает table_.insert_and_cvisit(std::move(obj), f1, f2)
```

<a id="sym-1763125"></a>

## boost::unordered::concurrent_flat_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 598 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_flat_set::insert_and_cvisit(K && k,F1 f1,F2 f2)
```

AST с фрагментами · строки 598–603

```
600 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
601 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
602 Возвращает table_.try_emplace_and_cvisit(std::forward<K>(k), f1, f2)
```

<a id="sym-1763126"></a>

## boost::unordered::concurrent_flat_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 606 · function

```
size_type boost::unordered::concurrent_flat_set::insert_and_cvisit(InputIterator first,InputIterator last,F1 f1,F2 f2)
```

AST с фрагментами · строки 606–616

```
609 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
610 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
611 Объявляет — size_type count_elements = 0;
612 Цикл — for (; first != last; ++first, ++count_elements)
613   Вызывает table_.emplace_and_cvisit(*first, f1, f2)
615 Возвращает count_elements
```

<a id="sym-1763127"></a>

## boost::unordered::concurrent_flat_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 619 · function

```
size_type boost::unordered::concurrent_flat_set::insert_and_cvisit(std::initializer_list<value_type> ilist,F1 f1,F2 f2)
```

AST с фрагментами · строки 619–626

```
622 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
623 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
624 Возвращает this->insert_and_cvisit( ilist.begin(), ilist.end(), std::ref(f1), std::ref(f2))
```

<a id="sym-1763128"></a>

## boost::unordered::concurrent_flat_set::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 628 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::emplace(Args &&...args)
```

AST · строки 628–631

```
630 Возвращает table_.emplace(std::forward<Args>(args)...)
```

<a id="sym-1763129"></a>

## boost::unordered::concurrent_flat_set::emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 634 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::emplace_or_visit(Arg && arg,Args &&...args)
```

AST с фрагментами · строки 634–639

```
636 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
637 Возвращает table_.emplace_or_visit( std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763130"></a>

## boost::unordered::concurrent_flat_set::emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 642 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::emplace_or_cvisit(Arg && arg,Args &&...args)
```

AST с фрагментами · строки 642–647

```
644 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
645 Возвращает table_.emplace_or_cvisit( std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763131"></a>

## boost::unordered::concurrent_flat_set::emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 650 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::emplace_and_visit(Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 650–659

```
653 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_CONST_INVOCABLE( Arg1, Arg2, Args...)
655 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
656 Возвращает table_.emplace_and_visit( std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763132"></a>

## boost::unordered::concurrent_flat_set::emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 662 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::emplace_and_cvisit(Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 662–671

```
665 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_CONST_INVOCABLE( Arg1, Arg2, Args...)
667 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
668 Возвращает table_.emplace_and_cvisit( std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763133"></a>

## boost::unordered::concurrent_flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 673 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_set::erase(key_type const & k)
```

Возвращает результат table_.erase с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–676

```
675 Возвращает table_.erase(k)
```

<a id="sym-1763134"></a>

## boost::unordered::concurrent_flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 681 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_flat_set::erase(K && k)
```

AST · строки 681–684

```
683 Возвращает table_.erase(std::forward<K>(k))
```

<a id="sym-1763135"></a>

## boost::unordered::concurrent_flat_set::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 687 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_set::erase_if(key_type const & k,F f)
```

Возвращает результат table_.erase_if с аргументами k, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает table_.erase_if(k, f)
```

<a id="sym-1763136"></a>

## boost::unordered::concurrent_flat_set::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 697 · function

```
boost::unordered::concurrent_flat_set::erase_if(K && k,F f)
```

AST · строки 697–700

```
699 Возвращает table_.erase_if(std::forward<K>(k), f)
```

<a id="sym-1763137"></a>

## boost::unordered::concurrent_flat_set::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 706 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_flat_set::erase_if(ExecPolicy && p,F f)
```

AST с фрагментами · строки 706–710

```
708 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy) table_.erase_if(p, f)
```

<a id="sym-1763138"></a>

## boost::unordered::concurrent_flat_set::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 713 · function

```
size_type boost::unordered::concurrent_flat_set::erase_if(F f)
```

Возвращает результат table_.erase_if с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–713

```
713 Возвращает table_.erase_if(f)
```

<a id="sym-1763139"></a>

## boost::unordered::concurrent_flat_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 715 · function

```
void boost::unordered::concurrent_flat_set::swap(concurrent_flat_set & other)
```

Возвращает результат table_.swap с аргументами other.table_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–720

```
719 Возвращает table_.swap(other.table_)
```

<a id="sym-1763140"></a>

## boost::unordered::concurrent_flat_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 722 · function

```
void boost::unordered::concurrent_flat_set::clear()
```

Передаёт управление table_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 722–722

```
722 Вызывает table_.clear()
```

<a id="sym-1763141"></a>

## boost::unordered::concurrent_flat_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 725 · function

```
size_type boost::unordered::concurrent_flat_set::merge(concurrent_flat_set<Key,H2,P2,Allocator> & x)
```

AST · строки 725–729

```
727 Вызывает BOOST_ASSERT(get_allocator() == x.get_allocator())
728 Возвращает table_.merge(x.table_)
```

<a id="sym-1763142"></a>

## boost::unordered::concurrent_flat_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 732 · function

```
size_type boost::unordered::concurrent_flat_set::merge(concurrent_flat_set<Key,H2,P2,Allocator> && x)
```

Возвращает результат merge с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает merge(x)
```

<a id="sym-1763143"></a>

## boost::unordered::concurrent_flat_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 737 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_flat_set::count(key_type const & k) const
```

Возвращает результат table_.count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает table_.count(k)
```

<a id="sym-1763144"></a>

## boost::unordered::concurrent_flat_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 745 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_flat_set::count(K const & k)
```

Возвращает результат table_.count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает table_.count(k)
```

<a id="sym-1763145"></a>

## boost::unordered::concurrent_flat_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 750 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_flat_set::contains(key_type const & k) const
```

Возвращает результат table_.contains с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает table_.contains(k)
```

<a id="sym-1763146"></a>

## boost::unordered::concurrent_flat_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 758 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_flat_set::contains(K const & k) const
```

Возвращает результат table_.contains с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает table_.contains(k)
```

<a id="sym-1763147"></a>

## boost::unordered::concurrent_flat_set::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 765 · function

```
size_type boost::unordered::concurrent_flat_set::bucket_count() const
```

Возвращает результат table_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–765

```
765 Возвращает table_.capacity()
```

<a id="sym-1763148"></a>

## boost::unordered::concurrent_flat_set::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 767 · function

```
float boost::unordered::concurrent_flat_set::load_factor() const
```

Возвращает результат table_.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–767

```
767 Возвращает table_.load_factor()
```

<a id="sym-1763149"></a>

## boost::unordered::concurrent_flat_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 768 · function

```
float boost::unordered::concurrent_flat_set::max_load_factor() const
```

Возвращает результат table_.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает table_.max_load_factor()
```

<a id="sym-1763150"></a>

## boost::unordered::concurrent_flat_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 772 · function

```
void boost::unordered::concurrent_flat_set::max_load_factor(float)
```

AST · строки 772–772

```
772 Пустое тело функции.
```

<a id="sym-1763151"></a>

## boost::unordered::concurrent_flat_set::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 773 · function

```
size_type boost::unordered::concurrent_flat_set::max_load() const
```

Возвращает результат table_.max_load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–773

```
773 Возвращает table_.max_load()
```

<a id="sym-1763152"></a>

## boost::unordered::concurrent_flat_set::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 775 · function

```
void boost::unordered::concurrent_flat_set::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 775–775

```
775 Вызывает table_.rehash(n)
```

<a id="sym-1763153"></a>

## boost::unordered::concurrent_flat_set::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 776 · function

```
void boost::unordered::concurrent_flat_set::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 776–776

```
776 Вызывает table_.reserve(n)
```

<a id="sym-1763154"></a>

## boost::unordered::concurrent_flat_set::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 781 · function

```
stats boost::unordered::concurrent_flat_set::get_stats() const
```

Возвращает результат table_.get_stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает table_.get_stats()
```

<a id="sym-1763155"></a>

## boost::unordered::concurrent_flat_set::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 783 · function

```
void boost::unordered::concurrent_flat_set::reset_stats()
```

Передаёт управление table_.reset_stats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 783–783

```
783 Вызывает table_.reset_stats()
```

<a id="sym-1763156"></a>

## boost::unordered::concurrent_flat_set::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 788 · function

```
allocator_type boost::unordered::concurrent_flat_set::get_allocator() const
```

Возвращает результат table_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–791

```
790 Возвращает table_.get_allocator()
```

<a id="sym-1763157"></a>

## boost::unordered::concurrent_flat_set::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 793 · function

```
hasher boost::unordered::concurrent_flat_set::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–793

```
793 Возвращает table_.hash_function()
```

<a id="sym-1763158"></a>

## boost::unordered::concurrent_flat_set::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 794 · function

```
key_equal boost::unordered::concurrent_flat_set::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–794

```
794 Возвращает table_.key_eq()
```

<a id="sym-1763159"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 798 · function

```
bool boost::unordered::operator ==(concurrent_flat_set<Key,Hash,KeyEqual,Allocator> const & lhs,concurrent_flat_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

Результат определяет оператор == для левого операнда lhs.table_ и правого операнда rhs.table_.

AST · строки 798–803

```
802 Возвращает lhs.table_ == rhs.table_
```

<a id="sym-1763160"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 806 · function

```
bool boost::unordered::operator !=(concurrent_flat_set<Key,Hash,KeyEqual,Allocator> const & lhs,concurrent_flat_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

AST · строки 806–811

```
810 Возвращает !(lhs == rhs)
```

<a id="sym-1763161"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 814 · function

```
void boost::unordered::swap(concurrent_flat_set<Key,Hash,Pred,Alloc> & x,concurrent_flat_set<Key,Hash,Pred,Alloc> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 814–819

```
818 Вызывает x.swap(y)
```

<a id="sym-1763162"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 822 · function

```
concurrent_flat_set<K,H,P,A>::size_type boost::unordered::erase_if(concurrent_flat_set<K,H,P,A> & c,Predicate pred)
```

Возвращает результат c.table_.erase_if с аргументами pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–826

```
825 Возвращает c.table_.erase_if(pred)
```

<a id="sym-1763163"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 829 · function

```
void boost::unordered::serialize(Archive & ar,concurrent_flat_set<K,H,KE,A> & c,unsigned int)
```

AST · строки 829–833

```
832 Операция — ar & core::make_nvp("table",c.table_)
```

<a id="sym-1763164"></a>

## boost::unordered::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 848 · prototype

```
boost::unordered::concurrent_flat_set(InputIterator,InputIterator,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1763165"></a>

## boost::unordered::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 860 · prototype

```
boost::unordered::concurrent_flat_set(std::initializer_list<T>,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1763166"></a>

## boost::unordered::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 868 · prototype

```
boost::unordered::concurrent_flat_set(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763167"></a>

## boost::unordered::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 878 · prototype

```
boost::unordered::concurrent_flat_set(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763168"></a>

## boost::unordered::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 889 · prototype

```
boost::unordered::concurrent_flat_set(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763169"></a>

## boost::unordered::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 898 · prototype

```
boost::unordered::concurrent_flat_set(std::initializer_list<T>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763170"></a>

## boost::unordered::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 903 · prototype

```
boost::unordered::concurrent_flat_set(std::initializer_list<T>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763171"></a>

## boost::unordered::concurrent_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set.hpp, строка 909 · prototype

```
boost::unordered::concurrent_flat_set(std::initializer_list<T>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763172"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set_fwd.hpp, строка 35 · prototype

```
bool boost::unordered::operator ==(concurrent_flat_set<Key,Hash,KeyEqual,Allocator> const & lhs,concurrent_flat_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763159)

<a id="sym-1763173"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set_fwd.hpp, строка 40 · prototype

```
bool boost::unordered::operator !=(concurrent_flat_set<Key,Hash,KeyEqual,Allocator> const & lhs,concurrent_flat_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763160)

<a id="sym-1763174"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set_fwd.hpp, строка 45 · prototype

```
void boost::unordered::swap(concurrent_flat_set<Key,Hash,Pred,Alloc> & x,concurrent_flat_set<Key,Hash,Pred,Alloc> & y)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763161)

<a id="sym-1763175"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_flat_set_fwd.hpp, строка 50 · prototype

```
concurrent_flat_set<K,H,P,A>::size_type boost::unordered::erase_if(concurrent_flat_set<K,H,P,A> & c,Predicate pred)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763162)

<a id="sym-1763176"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 90 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map()
```

AST · строки 90–93

```
91 Инициализирует — : concurrent_node_map(detail::foa::default_bucket_count)
92 Пустое тело функции.
```

<a id="sym-1763177"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 95 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(size_type n,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 95–100

```
98 Инициализирует — : table_(n, hf, eql, a)
99 Пустое тело функции.
```

<a id="sym-1763178"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 103 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(InputIterator f,InputIterator l,size_type n=detail::foa::default_bucket_count,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 103–110

```
107 Инициализирует — : table_(n, hf, eql, a)
109 Вызывает this->insert(f, l)
```

<a id="sym-1763179"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 112 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(concurrent_node_map const & rhs)
```

AST · строки 112–117

```
113 Инициализирует — : table_(rhs.table_, boost::allocator_select_on_container_copy_construction( rhs.get_allocator()))
116 Пустое тело функции.
```

<a id="sym-1763180"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 119 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(concurrent_node_map && rhs)
```

AST · строки 119–122

```
120 Инициализирует — : table_(std::move(rhs.table_))
121 Пустое тело функции.
```

<a id="sym-1763181"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 125 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(InputIterator f,InputIterator l,allocator_type const & a)
```

AST · строки 125–129

```
127 Инициализирует — : concurrent_node_map(f, l, 0, hasher(), key_equal(), a)
128 Пустое тело функции.
```

<a id="sym-1763182"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 131 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(allocator_type const & a)
```

AST · строки 131–134

```
132 Инициализирует — : table_(detail::foa::default_bucket_count, hasher(), key_equal(), a)
133 Пустое тело функции.
```

<a id="sym-1763183"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 136 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(concurrent_node_map const & rhs,allocator_type const & a)
```

AST · строки 136–140

```
138 Инициализирует — : table_(rhs.table_, a)
139 Пустое тело функции.
```

<a id="sym-1763184"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 142 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(concurrent_node_map && rhs,allocator_type const & a)
```

AST · строки 142–145

```
143 Инициализирует — : table_(std::move(rhs.table_), a)
144 Пустое тело функции.
```

<a id="sym-1763185"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 147 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(std::initializer_list<value_type> il,size_type n=detail::foa::default_bucket_count,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 147–154

```
151 Инициализирует — : concurrent_node_map(n, hf, eql, a)
153 Вызывает this->insert(il.begin(), il.end())
```

<a id="sym-1763186"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 156 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(size_type n,const allocator_type & a)
```

AST · строки 156–159

```
157 Инициализирует — : concurrent_node_map(n, hasher(), key_equal(), a)
158 Пустое тело функции.
```

<a id="sym-1763187"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 161 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 161–165

```
163 Инициализирует — : concurrent_node_map(n, hf, key_equal(), a)
164 Пустое тело функции.
```

<a id="sym-1763188"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 168 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(InputIterator f,InputIterator l,size_type n,const allocator_type & a)
```

AST · строки 168–172

```
170 Инициализирует — : concurrent_node_map(f, l, n, hasher(), key_equal(), a)
171 Пустое тело функции.
```

<a id="sym-1763189"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 175 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(InputIterator f,InputIterator l,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 175–179

```
177 Инициализирует — : concurrent_node_map(f, l, n, hf, key_equal(), a)
178 Пустое тело функции.
```

<a id="sym-1763190"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 181 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 181–186

```
183 Инициализирует — : concurrent_node_map( il, detail::foa::default_bucket_count, hasher(), key_equal(), a)
185 Пустое тело функции.
```

<a id="sym-1763191"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 188 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(std::initializer_list<value_type> il,size_type n,const allocator_type & a)
```

AST · строки 188–192

```
190 Инициализирует — : concurrent_node_map(il, n, hasher(), key_equal(), a)
191 Пустое тело функции.
```

<a id="sym-1763192"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 194 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(std::initializer_list<value_type> il,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 194–198

```
196 Инициализирует — : concurrent_node_map(il, n, hf, key_equal(), a)
197 Пустое тело функции.
```

<a id="sym-1763193"></a>

## boost::unordered::concurrent_node_map::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 201 · function

```
boost::unordered::concurrent_node_map::concurrent_node_map(unordered_node_map<Key,T,Hash,Pred,Allocator> && other)
```

AST · строки 201–205

```
203 Инициализирует — : table_(std::move(other.table_))
204 Пустое тело функции.
```

<a id="sym-1763194"></a>

## boost::unordered::concurrent_node_map::~concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 207 · prototype

```
boost::unordered::concurrent_node_map::~concurrent_node_map()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1763195"></a>

## boost::unordered::concurrent_node_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 209 · function

```
concurrent_node_map & boost::unordered::concurrent_node_map::operator =(concurrent_node_map const & rhs)
```

Границы Ctags · строки 209–213

```
211 Записывает в table_ значение rhs.table_
212 Возвращает *this
```

<a id="sym-1763196"></a>

## boost::unordered::concurrent_node_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 215 · function

```
concurrent_node_map & boost::unordered::concurrent_node_map::operator =(concurrent_node_map && rhs)
```

Границы Ctags · строки 215–220

```
218 Записывает в table_ значение std::move(rhs.table_)
219 Возвращает *this
```

<a id="sym-1763197"></a>

## boost::unordered::concurrent_node_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 222 · function

```
concurrent_node_map & boost::unordered::concurrent_node_map::operator =(std::initializer_list<value_type> ilist)
```

Границы Ctags · строки 222–226

```
224 Записывает в table_ значение ilist
225 Возвращает *this
```

<a id="sym-1763198"></a>

## boost::unordered::concurrent_node_map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 231 · function

```
size_type boost::unordered::concurrent_node_map::size() const
```

Возвращает результат table_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает table_.size()
```

<a id="sym-1763199"></a>

## boost::unordered::concurrent_node_map::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 232 · function

```
size_type boost::unordered::concurrent_node_map::max_size() const
```

Возвращает результат table_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает table_.max_size()
```

<a id="sym-1763200"></a>

## boost::unordered::concurrent_node_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 234 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::concurrent_node_map::empty() const
```

AST · строки 234–237

```
236 Возвращает size() == 0
```

<a id="sym-1763201"></a>

## boost::unordered::concurrent_node_map::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 240 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_map::visit(key_type const & k,F f)
```

AST с фрагментами · строки 240–244

```
242 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
243 Возвращает table_.visit(k, f)
```

<a id="sym-1763202"></a>

## boost::unordered::concurrent_node_map::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 247 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_map::visit(key_type const & k,F f) const
```

AST с фрагментами · строки 247–251

```
249 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
250 Возвращает table_.visit(k, f)
```

<a id="sym-1763203"></a>

## boost::unordered::concurrent_node_map::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 254 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_map::cvisit(key_type const & k,F f) const
```

AST с фрагментами · строки 254–258

```
256 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
257 Возвращает table_.visit(k, f)
```

<a id="sym-1763204"></a>

## boost::unordered::concurrent_node_map::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 263 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_map::visit(K && k,F f)
```

AST с фрагментами · строки 263–267

```
265 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
266 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763205"></a>

## boost::unordered::concurrent_node_map::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 272 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_map::visit(K && k,F f) const
```

AST с фрагментами · строки 272–276

```
274 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
275 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763206"></a>

## boost::unordered::concurrent_node_map::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 281 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_map::cvisit(K && k,F f) const
```

AST с фрагментами · строки 281–285

```
283 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
284 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763207"></a>

## boost::unordered::concurrent_node_map::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 289 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_node_map::visit(FwdIterator first,FwdIterator last,F f)
```

AST с фрагментами · строки 289–294

```
291 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
292 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
293 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763208"></a>

## boost::unordered::concurrent_node_map::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 298 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_node_map::visit(FwdIterator first,FwdIterator last,F f) const
```

AST с фрагментами · строки 298–303

```
300 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
301 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
302 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763209"></a>

## boost::unordered::concurrent_node_map::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 307 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_node_map::cvisit(FwdIterator first,FwdIterator last,F f) const
```

AST с фрагментами · строки 307–312

```
309 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
310 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
311 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763210"></a>

## boost::unordered::concurrent_node_map::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 314 · function

```
size_type boost::unordered::concurrent_node_map::visit_all(F f)
```

AST с фрагментами · строки 314–318

```
316 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
317 Возвращает table_.visit_all(f)
```

<a id="sym-1763211"></a>

## boost::unordered::concurrent_node_map::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 320 · function

```
size_type boost::unordered::concurrent_node_map::visit_all(F f) const
```

AST с фрагментами · строки 320–324

```
322 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
323 Возвращает table_.visit_all(f)
```

<a id="sym-1763212"></a>

## boost::unordered::concurrent_node_map::cvisit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 326 · function

```
size_type boost::unordered::concurrent_node_map::cvisit_all(F f) const
```

AST с фрагментами · строки 326–330

```
328 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
329 Возвращает table_.cvisit_all(f)
```

<a id="sym-1763213"></a>

## boost::unordered::concurrent_node_map::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 336 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_node_map::visit_all(ExecPolicy && p,F f)
```

AST с фрагментами · строки 336–341

```
338 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
339 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
340 Вызывает table_.visit_all(p, f)
```

<a id="sym-1763214"></a>

## boost::unordered::concurrent_node_map::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 346 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_node_map::visit_all(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 346–351

```
348 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
349 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
350 Вызывает table_.visit_all(p, f)
```

<a id="sym-1763215"></a>

## boost::unordered::concurrent_node_map::cvisit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 356 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_node_map::cvisit_all(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 356–361

```
358 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
359 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
360 Вызывает table_.cvisit_all(p, f)
```

<a id="sym-1763216"></a>

## boost::unordered::concurrent_node_map::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 364 · function

```
bool boost::unordered::concurrent_node_map::visit_while(F f)
```

AST с фрагментами · строки 364–368

```
366 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
367 Возвращает table_.visit_while(f)
```

<a id="sym-1763217"></a>

## boost::unordered::concurrent_node_map::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 370 · function

```
bool boost::unordered::concurrent_node_map::visit_while(F f) const
```

AST с фрагментами · строки 370–374

```
372 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
373 Возвращает table_.visit_while(f)
```

<a id="sym-1763218"></a>

## boost::unordered::concurrent_node_map::cvisit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 376 · function

```
bool boost::unordered::concurrent_node_map::cvisit_while(F f) const
```

AST с фрагментами · строки 376–380

```
378 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
379 Возвращает table_.cvisit_while(f)
```

<a id="sym-1763219"></a>

## boost::unordered::concurrent_node_map::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 386 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_node_map::visit_while(ExecPolicy && p,F f)
```

AST с фрагментами · строки 386–391

```
388 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
389 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
390 Возвращает table_.visit_while(p, f)
```

<a id="sym-1763220"></a>

## boost::unordered::concurrent_node_map::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 396 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_node_map::visit_while(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 396–401

```
398 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
399 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
400 Возвращает table_.visit_while(p, f)
```

<a id="sym-1763221"></a>

## boost::unordered::concurrent_node_map::cvisit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 406 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_node_map::cvisit_while(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 406–411

```
408 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
409 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
410 Возвращает table_.cvisit_while(p, f)
```

<a id="sym-1763222"></a>

## boost::unordered::concurrent_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 418 · function

```
decltype(table_.insert (std::forward<Ty> (value))) boost::unordered::concurrent_node_map::insert(Ty && value)
```

AST · строки 418–422

```
421 Возвращает table_.insert(std::forward<Ty>(value))
```

<a id="sym-1763223"></a>

## boost::unordered::concurrent_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 424 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::insert(init_type && obj)
```

AST · строки 424–427

```
426 Возвращает table_.insert(std::move(obj))
```

<a id="sym-1763224"></a>

## boost::unordered::concurrent_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 430 · function

```
size_type boost::unordered::concurrent_node_map::insert(InputIterator begin,InputIterator end)
```

AST · строки 430–437

```
432 Объявляет — size_type count_elements = 0;
433 Цикл — for (auto pos = begin; pos != end; ++pos, ++count_elements)
434   Вызывает table_.emplace(*pos)
436 Возвращает count_elements
```

<a id="sym-1763225"></a>

## boost::unordered::concurrent_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 439 · function

```
size_type boost::unordered::concurrent_node_map::insert(std::initializer_list<value_type> ilist)
```

AST · строки 439–442

```
441 Возвращает this->insert(ilist.begin(), ilist.end())
```

<a id="sym-1763226"></a>

## boost::unordered::concurrent_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 444 · function

```
insert_return_type boost::unordered::concurrent_node_map::insert(node_type && nh)
```

AST · строки 444–461

```
446 Операция — using access = detail::foa::node_handle_access;
448 Если (nh.empty())
449   Возвращает {false, node_type{}}
453 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
455 Если (table_.insert(std::move(access::element(nh))))
456   Вызывает access::reset(nh)
457   Возвращает {true, node_type{}}
458 Иначе
459   Возвращает {false, std::move(nh)}
```

<a id="sym-1763227"></a>

## boost::unordered::concurrent_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 464 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::insert_or_assign(key_type const & k,M && obj)
```

AST · строки 464–468

```
466 Возвращает table_.try_emplace_or_visit(k, std::forward<M>(obj), [&](value_type& m) { m.second = std::forward<M>(obj); })
```

<a id="sym-1763228"></a>

## boost::unordered::concurrent_node_map::insert_or_assign::__anoned5f5c1c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 467 · function

```
boost::unordered::concurrent_node_map::insert_or_assign::__anoned5f5c1c0102(value_type& m)
```

Лямбда AST · строки 467–467

```
467 Захват лямбды — [&]
467 Записывает в m.second значение std::forward<M>(obj)
```

<a id="sym-1763229"></a>

## boost::unordered::concurrent_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 471 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::insert_or_assign(key_type && k,M && obj)
```

AST · строки 471–475

```
473 Возвращает table_.try_emplace_or_visit(std::move(k), std::forward<M>(obj), [&](value_type& m) { m.second = std::forward<M>(obj); })
```

<a id="sym-1763230"></a>

## boost::unordered::concurrent_node_map::insert_or_assign::__anoned5f5c1c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 474 · function

```
boost::unordered::concurrent_node_map::insert_or_assign::__anoned5f5c1c0202(value_type& m)
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — [&]
474 Записывает в m.second значение std::forward<M>(obj)
```

<a id="sym-1763231"></a>

## boost::unordered::concurrent_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 480 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_map::insert_or_assign(K && k,M && obj)
```

AST · строки 480–485

```
482 Возвращает table_.try_emplace_or_visit(std::forward<K>(k), std::forward<M>(obj), [&](value_type& m) { m.second = std::forward<M>(obj); })
```

<a id="sym-1763232"></a>

## boost::unordered::concurrent_node_map::insert_or_assign::__anoned5f5c1c0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 484 · function

```
boost::unordered::concurrent_node_map::insert_or_assign::__anoned5f5c1c0302(value_type& m)
```

Лямбда AST · строки 484–484

```
484 Захват лямбды — [&]
484 Записывает в m.second значение std::forward<M>(obj)
```

<a id="sym-1763233"></a>

## boost::unordered::concurrent_node_map::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 488 · function

```
decltype(table_.insert_or_visit (std::forward<Ty> (value),f)) boost::unordered::concurrent_node_map::insert_or_visit(Ty && value,F f)
```

AST с фрагментами · строки 488–493

```
491 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
492 Возвращает table_.insert_or_visit(std::forward<Ty>(value), f)
```

<a id="sym-1763234"></a>

## boost::unordered::concurrent_node_map::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 496 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::insert_or_visit(init_type && obj,F f)
```

AST с фрагментами · строки 496–500

```
498 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
499 Возвращает table_.insert_or_visit(std::move(obj), f)
```

<a id="sym-1763235"></a>

## boost::unordered::concurrent_node_map::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 503 · function

```
size_type boost::unordered::concurrent_node_map::insert_or_visit(InputIterator first,InputIterator last,F f)
```

AST с фрагментами · строки 503–511

```
505 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
506 Объявляет — size_type count_elements = 0;
507 Цикл — for (; first != last; ++first, ++count_elements)
508   Вызывает table_.emplace_or_visit(*first, f)
510 Возвращает count_elements
```

<a id="sym-1763236"></a>

## boost::unordered::concurrent_node_map::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 514 · function

```
size_type boost::unordered::concurrent_node_map::insert_or_visit(std::initializer_list<value_type> ilist,F f)
```

AST с фрагментами · строки 514–518

```
516 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
517 Возвращает this->insert_or_visit(ilist.begin(), ilist.end(), std::ref(f))
```

<a id="sym-1763237"></a>

## boost::unordered::concurrent_node_map::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 521 · function

```
insert_return_type boost::unordered::concurrent_node_map::insert_or_visit(node_type && nh,F f)
```

AST с фрагментами · строки 521–539

```
523 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F)
524 Операция — using access = detail::foa::node_handle_access;
526 Если (nh.empty())
527   Возвращает {false, node_type{}}
531 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
533 Если (table_.insert_or_visit(std::move(access::element(nh)), f))
534   Вызывает access::reset(nh)
535   Возвращает {true, node_type{}}
536 Иначе
537   Возвращает {false, std::move(nh)}
```

<a id="sym-1763238"></a>

## boost::unordered::concurrent_node_map::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 542 · function

```
decltype(table_.insert_or_cvisit (std::forward<Ty> (value),f)) boost::unordered::concurrent_node_map::insert_or_cvisit(Ty && value,F f)
```

AST с фрагментами · строки 542–547

```
545 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
546 Возвращает table_.insert_or_cvisit(std::forward<Ty>(value), f)
```

<a id="sym-1763239"></a>

## boost::unordered::concurrent_node_map::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 550 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::insert_or_cvisit(init_type && obj,F f)
```

AST с фрагментами · строки 550–554

```
552 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
553 Возвращает table_.insert_or_cvisit(std::move(obj), f)
```

<a id="sym-1763240"></a>

## boost::unordered::concurrent_node_map::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 557 · function

```
size_type boost::unordered::concurrent_node_map::insert_or_cvisit(InputIterator first,InputIterator last,F f)
```

AST с фрагментами · строки 557–565

```
559 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
560 Объявляет — size_type count_elements = 0;
561 Цикл — for (; first != last; ++first, ++count_elements)
562   Вызывает table_.emplace_or_cvisit(*first, f)
564 Возвращает count_elements
```

<a id="sym-1763241"></a>

## boost::unordered::concurrent_node_map::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 568 · function

```
size_type boost::unordered::concurrent_node_map::insert_or_cvisit(std::initializer_list<value_type> ilist,F f)
```

AST с фрагментами · строки 568–572

```
570 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
571 Возвращает this->insert_or_cvisit(ilist.begin(), ilist.end(), std::ref(f))
```

<a id="sym-1763242"></a>

## boost::unordered::concurrent_node_map::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 575 · function

```
insert_return_type boost::unordered::concurrent_node_map::insert_or_cvisit(node_type && nh,F f)
```

AST с фрагментами · строки 575–593

```
577 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
578 Операция — using access = detail::foa::node_handle_access;
580 Если (nh.empty())
581   Возвращает {false, node_type{}}
585 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
587 Если (table_.insert_or_cvisit(std::move(access::element(nh)), f))
588   Вызывает access::reset(nh)
589   Возвращает {true, node_type{}}
590 Иначе
591   Возвращает {false, std::move(nh)}
```

<a id="sym-1763243"></a>

## boost::unordered::concurrent_node_map::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 596 · function

```
decltype(table_.insert_and_visit (std::forward<Ty> (value),f1,f2)) boost::unordered::concurrent_node_map::insert_and_visit(Ty && value,F1 f1,F2 f2)
```

AST с фрагментами · строки 596–602

```
599 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
600 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F2)
601 Возвращает table_.insert_and_visit(std::forward<Ty>(value), f1, f2)
```

<a id="sym-1763244"></a>

## boost::unordered::concurrent_node_map::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 605 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::insert_and_visit(init_type && obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 605–610

```
607 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
608 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F2)
609 Возвращает table_.insert_and_visit(std::move(obj), f1, f2)
```

<a id="sym-1763245"></a>

## boost::unordered::concurrent_node_map::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 613 · function

```
size_type boost::unordered::concurrent_node_map::insert_and_visit(InputIterator first,InputIterator last,F1 f1,F2 f2)
```

AST с фрагментами · строки 613–623

```
616 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
617 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F2)
618 Объявляет — size_type count_elements = 0;
619 Цикл — for (; first != last; ++first, ++count_elements)
620   Вызывает table_.emplace_and_visit(*first, f1, f2)
622 Возвращает count_elements
```

<a id="sym-1763246"></a>

## boost::unordered::concurrent_node_map::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 626 · function

```
size_type boost::unordered::concurrent_node_map::insert_and_visit(std::initializer_list<value_type> ilist,F1 f1,F2 f2)
```

AST с фрагментами · строки 626–633

```
629 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
630 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F2)
631 Возвращает this->insert_and_visit( ilist.begin(), ilist.end(), std::ref(f1), std::ref(f2))
```

<a id="sym-1763247"></a>

## boost::unordered::concurrent_node_map::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 636 · function

```
insert_return_type boost::unordered::concurrent_node_map::insert_and_visit(node_type && nh,F1 f1,F2 f2)
```

AST с фрагментами · строки 636–655

```
638 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
639 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F2)
640 Операция — using access = detail::foa::node_handle_access;
642 Если (nh.empty())
643   Возвращает {false, node_type{}}
647 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
649 Если (table_.insert_and_visit(std::move(access::element(nh)), f1, f2))
650   Вызывает access::reset(nh)
651   Возвращает {true, node_type{}}
652 Иначе
653   Возвращает {false, std::move(nh)}
```

<a id="sym-1763248"></a>

## boost::unordered::concurrent_node_map::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 658 · function

```
decltype(table_.insert_and_cvisit (std::forward<Ty> (value),f1,f2)) boost::unordered::concurrent_node_map::insert_and_cvisit(Ty && value,F1 f1,F2 f2)
```

AST с фрагментами · строки 658–664

```
661 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
662 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
663 Возвращает table_.insert_and_cvisit(std::forward<Ty>(value), f1, f2)
```

<a id="sym-1763249"></a>

## boost::unordered::concurrent_node_map::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 667 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::insert_and_cvisit(init_type && obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 667–672

```
669 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
670 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
671 Возвращает table_.insert_and_cvisit(std::move(obj), f1, f2)
```

<a id="sym-1763250"></a>

## boost::unordered::concurrent_node_map::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 675 · function

```
size_type boost::unordered::concurrent_node_map::insert_and_cvisit(InputIterator first,InputIterator last,F1 f1,F2 f2)
```

AST с фрагментами · строки 675–685

```
678 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
679 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
680 Объявляет — size_type count_elements = 0;
681 Цикл — for (; first != last; ++first, ++count_elements)
682   Вызывает table_.emplace_and_cvisit(*first, f1, f2)
684 Возвращает count_elements
```

<a id="sym-1763251"></a>

## boost::unordered::concurrent_node_map::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 688 · function

```
size_type boost::unordered::concurrent_node_map::insert_and_cvisit(std::initializer_list<value_type> ilist,F1 f1,F2 f2)
```

AST с фрагментами · строки 688–695

```
691 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
692 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
693 Возвращает this->insert_and_cvisit( ilist.begin(), ilist.end(), std::ref(f1), std::ref(f2))
```

<a id="sym-1763252"></a>

## boost::unordered::concurrent_node_map::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 698 · function

```
insert_return_type boost::unordered::concurrent_node_map::insert_and_cvisit(node_type && nh,F1 f1,F2 f2)
```

AST с фрагментами · строки 698–717

```
700 Вызывает BOOST_UNORDERED_STATIC_ASSERT_INVOCABLE(F1)
701 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
702 Операция — using access = detail::foa::node_handle_access;
704 Если (nh.empty())
705   Возвращает {false, node_type{}}
709 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
711 Если (table_.insert_and_cvisit(std::move(access::element(nh)), f1, f2))
712   Вызывает access::reset(nh)
713   Возвращает {true, node_type{}}
714 Иначе
715   Возвращает {false, std::move(nh)}
```

<a id="sym-1763253"></a>

## boost::unordered::concurrent_node_map::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 719 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::emplace(Args &&...args)
```

AST · строки 719–722

```
721 Возвращает table_.emplace(std::forward<Args>(args)...)
```

<a id="sym-1763254"></a>

## boost::unordered::concurrent_node_map::emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 725 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::emplace_or_visit(Arg && arg,Args &&...args)
```

AST с фрагментами · строки 725–730

```
727 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg, Args...)
728 Возвращает table_.emplace_or_visit( std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763255"></a>

## boost::unordered::concurrent_node_map::emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 733 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::emplace_or_cvisit(Arg && arg,Args &&...args)
```

AST с фрагментами · строки 733–738

```
735 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
736 Возвращает table_.emplace_or_cvisit( std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763256"></a>

## boost::unordered::concurrent_node_map::emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 741 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::emplace_and_visit(Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 741–750

```
744 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
746 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg2, Args...)
747 Возвращает table_.emplace_and_visit( std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763257"></a>

## boost::unordered::concurrent_node_map::emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 753 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::emplace_and_cvisit(Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 753–762

```
756 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
758 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
759 Возвращает table_.emplace_and_cvisit( std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763258"></a>

## boost::unordered::concurrent_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 765 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace(key_type const & k,Args &&...args)
```

AST · строки 765–768

```
767 Возвращает table_.try_emplace(k, std::forward<Args>(args)...)
```

<a id="sym-1763259"></a>

## boost::unordered::concurrent_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 771 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace(key_type && k,Args &&...args)
```

AST · строки 771–774

```
773 Возвращает table_.try_emplace(std::move(k), std::forward<Args>(args)...)
```

<a id="sym-1763260"></a>

## boost::unordered::concurrent_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 779 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_map::try_emplace(K && k,Args &&...args)
```

AST · строки 779–783

```
781 Возвращает table_.try_emplace( std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-1763261"></a>

## boost::unordered::concurrent_node_map::try_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 786 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_or_visit(key_type const & k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 786–792

```
789 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg, Args...)
790 Возвращает table_.try_emplace_or_visit( k, std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763262"></a>

## boost::unordered::concurrent_node_map::try_emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 795 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_or_cvisit(key_type const & k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 795–801

```
798 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
799 Возвращает table_.try_emplace_or_cvisit( k, std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763263"></a>

## boost::unordered::concurrent_node_map::try_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 804 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_or_visit(key_type && k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 804–810

```
807 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg, Args...)
808 Возвращает table_.try_emplace_or_visit( std::move(k), std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763264"></a>

## boost::unordered::concurrent_node_map::try_emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 813 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_or_cvisit(key_type && k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 813–819

```
816 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
817 Возвращает table_.try_emplace_or_cvisit( std::move(k), std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763265"></a>

## boost::unordered::concurrent_node_map::try_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 822 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_or_visit(K && k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 822–828

```
825 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg, Args...)
826 Возвращает table_.try_emplace_or_visit(std::forward<K>(k), std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763266"></a>

## boost::unordered::concurrent_node_map::try_emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 831 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_or_cvisit(K && k,Arg && arg,Args &&...args)
```

AST с фрагментами · строки 831–837

```
834 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
835 Возвращает table_.try_emplace_or_cvisit(std::forward<K>(k), std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763267"></a>

## boost::unordered::concurrent_node_map::try_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 840 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_and_visit(key_type const & k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 840–849

```
843 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
845 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg2, Args...)
846 Возвращает table_.try_emplace_and_visit( k, std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763268"></a>

## boost::unordered::concurrent_node_map::try_emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 852 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_and_cvisit(key_type const & k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 852–861

```
855 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
857 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
858 Возвращает table_.try_emplace_and_cvisit( k, std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763269"></a>

## boost::unordered::concurrent_node_map::try_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 864 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_and_visit(key_type && k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 864–873

```
867 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
869 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg2, Args...)
870 Возвращает table_.try_emplace_and_visit( std::move(k), std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763270"></a>

## boost::unordered::concurrent_node_map::try_emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 876 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_and_cvisit(key_type && k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 876–885

```
879 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
881 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
882 Возвращает table_.try_emplace_and_cvisit( std::move(k), std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763271"></a>

## boost::unordered::concurrent_node_map::try_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 888 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_and_visit(K && k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 888–897

```
891 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
893 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_INVOCABLE(Arg2, Args...)
894 Возвращает table_.try_emplace_and_visit(std::forward<K>(k), std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763272"></a>

## boost::unordered::concurrent_node_map::try_emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 900 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::try_emplace_and_cvisit(K && k,Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 900–909

```
903 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_INVOCABLE( Arg1, Arg2, Args...)
905 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
906 Возвращает table_.try_emplace_and_cvisit(std::forward<K>(k), std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763273"></a>

## boost::unordered::concurrent_node_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 911 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_map::erase(key_type const & k)
```

Возвращает результат table_.erase с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 911–914

```
913 Возвращает table_.erase(k)
```

<a id="sym-1763274"></a>

## boost::unordered::concurrent_node_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 919 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_map::erase(K && k)
```

AST · строки 919–922

```
921 Возвращает table_.erase(std::forward<K>(k))
```

<a id="sym-1763275"></a>

## boost::unordered::concurrent_node_map::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 925 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_map::erase_if(key_type const & k,F f)
```

Возвращает результат table_.erase_if с аргументами k, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–928

```
927 Возвращает table_.erase_if(k, f)
```

<a id="sym-1763276"></a>

## boost::unordered::concurrent_node_map::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 935 · function

```
boost::unordered::concurrent_node_map::erase_if(K && k,F f)
```

AST · строки 935–938

```
937 Возвращает table_.erase_if(std::forward<K>(k), f)
```

<a id="sym-1763277"></a>

## boost::unordered::concurrent_node_map::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 944 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_node_map::erase_if(ExecPolicy && p,F f)
```

AST с фрагментами · строки 944–948

```
946 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy) table_.erase_if(p, f)
```

<a id="sym-1763278"></a>

## boost::unordered::concurrent_node_map::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 951 · function

```
size_type boost::unordered::concurrent_node_map::erase_if(F f)
```

Возвращает результат table_.erase_if с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–951

```
951 Возвращает table_.erase_if(f)
```

<a id="sym-1763279"></a>

## boost::unordered::concurrent_node_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 953 · function

```
void boost::unordered::concurrent_node_map::swap(concurrent_node_map & other)
```

Возвращает результат table_.swap с аргументами other.table_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 953–958

```
957 Возвращает table_.swap(other.table_)
```

<a id="sym-1763280"></a>

## boost::unordered::concurrent_node_map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 960 · function

```
node_type boost::unordered::concurrent_node_map::extract(key_type const & key)
```

AST · строки 960–965

```
962 Объявляет — node_type nh;
963 Вызывает table_.extract(key, detail::foa::node_handle_emplacer(nh))
964 Возвращает nh
```

<a id="sym-1763281"></a>

## boost::unordered::concurrent_node_map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 970 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,node_type>::type boost::unordered::concurrent_node_map::extract(K const & key)
```

AST · строки 970–975

```
972 Объявляет — node_type nh;
973 Вызывает table_.extract(key, detail::foa::node_handle_emplacer(nh))
974 Возвращает nh
```

<a id="sym-1763282"></a>

## boost::unordered::concurrent_node_map::extract_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 978 · function

```
node_type boost::unordered::concurrent_node_map::extract_if(key_type const & key,F f)
```

AST · строки 978–983

```
980 Объявляет — node_type nh;
981 Вызывает table_.extract_if(key, f, detail::foa::node_handle_emplacer(nh))
982 Возвращает nh
```

<a id="sym-1763283"></a>

## boost::unordered::concurrent_node_map::extract_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 988 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,node_type>::type boost::unordered::concurrent_node_map::extract_if(K const & key,F f)
```

AST · строки 988–993

```
990 Объявляет — node_type nh;
991 Вызывает table_.extract_if(key, f, detail::foa::node_handle_emplacer(nh))
992 Возвращает nh
```

<a id="sym-1763284"></a>

## boost::unordered::concurrent_node_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 995 · function

```
void boost::unordered::concurrent_node_map::clear()
```

Передаёт управление table_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 995–995

```
995 Вызывает table_.clear()
```

<a id="sym-1763285"></a>

## boost::unordered::concurrent_node_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 998 · function

```
size_type boost::unordered::concurrent_node_map::merge(concurrent_node_map<Key,T,H2,P2,Allocator> & x)
```

AST · строки 998–1002

```
1000 Вызывает BOOST_ASSERT(get_allocator() == x.get_allocator())
1001 Возвращает table_.merge(x.table_)
```

<a id="sym-1763286"></a>

## boost::unordered::concurrent_node_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1005 · function

```
size_type boost::unordered::concurrent_node_map::merge(concurrent_node_map<Key,T,H2,P2,Allocator> && x)
```

Возвращает результат merge с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1005–1008

```
1007 Возвращает merge(x)
```

<a id="sym-1763287"></a>

## boost::unordered::concurrent_node_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1010 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_map::count(key_type const & k) const
```

Возвращает результат table_.count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1013

```
1012 Возвращает table_.count(k)
```

<a id="sym-1763288"></a>

## boost::unordered::concurrent_node_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1018 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_map::count(K const & k)
```

Возвращает результат table_.count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает table_.count(k)
```

<a id="sym-1763289"></a>

## boost::unordered::concurrent_node_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1023 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_map::contains(key_type const & k) const
```

Возвращает результат table_.contains с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1023–1026

```
1025 Возвращает table_.contains(k)
```

<a id="sym-1763290"></a>

## boost::unordered::concurrent_node_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1031 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_map::contains(K const & k) const
```

Возвращает результат table_.contains с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1031–1034

```
1033 Возвращает table_.contains(k)
```

<a id="sym-1763291"></a>

## boost::unordered::concurrent_node_map::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1038 · function

```
size_type boost::unordered::concurrent_node_map::bucket_count() const
```

Возвращает результат table_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1038

```
1038 Возвращает table_.capacity()
```

<a id="sym-1763292"></a>

## boost::unordered::concurrent_node_map::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1040 · function

```
float boost::unordered::concurrent_node_map::load_factor() const
```

Возвращает результат table_.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1040

```
1040 Возвращает table_.load_factor()
```

<a id="sym-1763293"></a>

## boost::unordered::concurrent_node_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1041 · function

```
float boost::unordered::concurrent_node_map::max_load_factor() const
```

Возвращает результат table_.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1044

```
1043 Возвращает table_.max_load_factor()
```

<a id="sym-1763294"></a>

## boost::unordered::concurrent_node_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1045 · function

```
void boost::unordered::concurrent_node_map::max_load_factor(float)
```

AST · строки 1045–1045

```
1045 Пустое тело функции.
```

<a id="sym-1763295"></a>

## boost::unordered::concurrent_node_map::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1046 · function

```
size_type boost::unordered::concurrent_node_map::max_load() const
```

Возвращает результат table_.max_load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1046

```
1046 Возвращает table_.max_load()
```

<a id="sym-1763296"></a>

## boost::unordered::concurrent_node_map::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1048 · function

```
void boost::unordered::concurrent_node_map::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1048–1048

```
1048 Вызывает table_.rehash(n)
```

<a id="sym-1763297"></a>

## boost::unordered::concurrent_node_map::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1049 · function

```
void boost::unordered::concurrent_node_map::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1049–1049

```
1049 Вызывает table_.reserve(n)
```

<a id="sym-1763298"></a>

## boost::unordered::concurrent_node_map::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1054 · function

```
stats boost::unordered::concurrent_node_map::get_stats() const
```

Возвращает результат table_.get_stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1054

```
1054 Возвращает table_.get_stats()
```

<a id="sym-1763299"></a>

## boost::unordered::concurrent_node_map::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1056 · function

```
void boost::unordered::concurrent_node_map::reset_stats()
```

Передаёт управление table_.reset_stats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1056–1056

```
1056 Вызывает table_.reset_stats()
```

<a id="sym-1763300"></a>

## boost::unordered::concurrent_node_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1061 · function

```
allocator_type boost::unordered::concurrent_node_map::get_allocator() const
```

Возвращает результат table_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1061–1064

```
1063 Возвращает table_.get_allocator()
```

<a id="sym-1763301"></a>

## boost::unordered::concurrent_node_map::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1066 · function

```
hasher boost::unordered::concurrent_node_map::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1066–1066

```
1066 Возвращает table_.hash_function()
```

<a id="sym-1763302"></a>

## boost::unordered::concurrent_node_map::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1067 · function

```
key_equal boost::unordered::concurrent_node_map::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1067–1067

```
1067 Возвращает table_.key_eq()
```

<a id="sym-1763303"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1071 · function

```
bool boost::unordered::operator ==(concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

Результат определяет оператор == для левого операнда lhs.table_ и правого операнда rhs.table_.

AST · строки 1071–1076

```
1075 Возвращает lhs.table_ == rhs.table_
```

<a id="sym-1763304"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1079 · function

```
bool boost::unordered::operator !=(concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

AST · строки 1079–1084

```
1083 Возвращает !(lhs == rhs)
```

<a id="sym-1763305"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1087 · function

```
void boost::unordered::swap(concurrent_node_map<Key,T,Hash,Pred,Alloc> & x,concurrent_node_map<Key,T,Hash,Pred,Alloc> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1087–1092

```
1091 Вызывает x.swap(y)
```

<a id="sym-1763306"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1095 · function

```
concurrent_node_map<K,T,H,P,A>::size_type boost::unordered::erase_if(concurrent_node_map<K,T,H,P,A> & c,Predicate pred)
```

Возвращает результат c.table_.erase_if с аргументами pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1095–1099

```
1098 Возвращает c.table_.erase_if(pred)
```

<a id="sym-1763307"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1102 · function

```
void boost::unordered::serialize(Archive & ar,concurrent_node_map<K,V,H,KE,A> & c,unsigned int)
```

AST · строки 1102–1106

```
1105 Операция — ar & core::make_nvp("table",c.table_)
```

<a id="sym-1763308"></a>

## boost::unordered::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1121 · prototype

```
boost::unordered::concurrent_node_map(InputIterator,InputIterator,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1763309"></a>

## boost::unordered::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1136 · prototype

```
boost::unordered::concurrent_node_map(std::initializer_list<std::pair<Key,T>>,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1763310"></a>

## boost::unordered::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1145 · prototype

```
boost::unordered::concurrent_node_map(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763311"></a>

## boost::unordered::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1156 · prototype

```
boost::unordered::concurrent_node_map(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763312"></a>

## boost::unordered::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1168 · prototype

```
boost::unordered::concurrent_node_map(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763313"></a>

## boost::unordered::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1178 · prototype

```
boost::unordered::concurrent_node_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763314"></a>

## boost::unordered::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1185 · prototype

```
boost::unordered::concurrent_node_map(std::initializer_list<std::pair<Key,T>>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763315"></a>

## boost::unordered::concurrent_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map.hpp, строка 1193 · prototype

```
boost::unordered::concurrent_node_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763316"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map_fwd.hpp, строка 35 · prototype

```
bool boost::unordered::operator ==(concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763303)

<a id="sym-1763317"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map_fwd.hpp, строка 40 · prototype

```
bool boost::unordered::operator !=(concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763304)

<a id="sym-1763318"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map_fwd.hpp, строка 45 · prototype

```
void boost::unordered::swap(concurrent_node_map<Key,T,Hash,Pred,Alloc> & x,concurrent_node_map<Key,T,Hash,Pred,Alloc> & y)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763305)

<a id="sym-1763319"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_map_fwd.hpp, строка 50 · prototype

```
concurrent_node_map<K,T,H,P,A>::size_type boost::unordered::erase_if(concurrent_node_map<K,T,H,P,A> & c,Predicate pred)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763306)

<a id="sym-1763320"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 87 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set()
```

AST · строки 87–90

```
88 Инициализирует — : concurrent_node_set(detail::foa::default_bucket_count)
89 Пустое тело функции.
```

<a id="sym-1763321"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 92 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(size_type n,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 92–97

```
95 Инициализирует — : table_(n, hf, eql, a)
96 Пустое тело функции.
```

<a id="sym-1763322"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 100 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(InputIterator f,InputIterator l,size_type n=detail::foa::default_bucket_count,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 100–107

```
104 Инициализирует — : table_(n, hf, eql, a)
106 Вызывает this->insert(f, l)
```

<a id="sym-1763323"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 109 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(concurrent_node_set const & rhs)
```

AST · строки 109–114

```
110 Инициализирует — : table_(rhs.table_, boost::allocator_select_on_container_copy_construction( rhs.get_allocator()))
113 Пустое тело функции.
```

<a id="sym-1763324"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 116 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(concurrent_node_set && rhs)
```

AST · строки 116–119

```
117 Инициализирует — : table_(std::move(rhs.table_))
118 Пустое тело функции.
```

<a id="sym-1763325"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 122 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(InputIterator f,InputIterator l,allocator_type const & a)
```

AST · строки 122–126

```
124 Инициализирует — : concurrent_node_set(f, l, 0, hasher(), key_equal(), a)
125 Пустое тело функции.
```

<a id="sym-1763326"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 128 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(allocator_type const & a)
```

AST · строки 128–131

```
129 Инициализирует — : table_(detail::foa::default_bucket_count, hasher(), key_equal(), a)
130 Пустое тело функции.
```

<a id="sym-1763327"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 133 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(concurrent_node_set const & rhs,allocator_type const & a)
```

AST · строки 133–137

```
135 Инициализирует — : table_(rhs.table_, a)
136 Пустое тело функции.
```

<a id="sym-1763328"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 139 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(concurrent_node_set && rhs,allocator_type const & a)
```

AST · строки 139–142

```
140 Инициализирует — : table_(std::move(rhs.table_), a)
141 Пустое тело функции.
```

<a id="sym-1763329"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 144 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(std::initializer_list<value_type> il,size_type n=detail::foa::default_bucket_count,const hasher & hf=hasher (),const key_equal & eql=key_equal (),const allocator_type & a=allocator_type ())
```

AST · строки 144–151

```
148 Инициализирует — : concurrent_node_set(n, hf, eql, a)
150 Вызывает this->insert(il.begin(), il.end())
```

<a id="sym-1763330"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 153 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(size_type n,const allocator_type & a)
```

AST · строки 153–156

```
154 Инициализирует — : concurrent_node_set(n, hasher(), key_equal(), a)
155 Пустое тело функции.
```

<a id="sym-1763331"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 158 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 158–162

```
160 Инициализирует — : concurrent_node_set(n, hf, key_equal(), a)
161 Пустое тело функции.
```

<a id="sym-1763332"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 165 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(InputIterator f,InputIterator l,size_type n,const allocator_type & a)
```

AST · строки 165–169

```
167 Инициализирует — : concurrent_node_set(f, l, n, hasher(), key_equal(), a)
168 Пустое тело функции.
```

<a id="sym-1763333"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 172 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(InputIterator f,InputIterator l,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 172–176

```
174 Инициализирует — : concurrent_node_set(f, l, n, hf, key_equal(), a)
175 Пустое тело функции.
```

<a id="sym-1763334"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 178 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 178–183

```
180 Инициализирует — : concurrent_node_set( il, detail::foa::default_bucket_count, hasher(), key_equal(), a)
182 Пустое тело функции.
```

<a id="sym-1763335"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 185 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(std::initializer_list<value_type> il,size_type n,const allocator_type & a)
```

AST · строки 185–189

```
187 Инициализирует — : concurrent_node_set(il, n, hasher(), key_equal(), a)
188 Пустое тело функции.
```

<a id="sym-1763336"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 191 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(std::initializer_list<value_type> il,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 191–195

```
193 Инициализирует — : concurrent_node_set(il, n, hf, key_equal(), a)
194 Пустое тело функции.
```

<a id="sym-1763337"></a>

## boost::unordered::concurrent_node_set::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 198 · function

```
boost::unordered::concurrent_node_set::concurrent_node_set(unordered_node_set<Key,Hash,Pred,Allocator> && other)
```

AST · строки 198–202

```
200 Инициализирует — : table_(std::move(other.table_))
201 Пустое тело функции.
```

<a id="sym-1763338"></a>

## boost::unordered::concurrent_node_set::~concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 204 · prototype

```
boost::unordered::concurrent_node_set::~concurrent_node_set()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1763339"></a>

## boost::unordered::concurrent_node_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 206 · function

```
concurrent_node_set & boost::unordered::concurrent_node_set::operator =(concurrent_node_set const & rhs)
```

Границы Ctags · строки 206–210

```
208 Записывает в table_ значение rhs.table_
209 Возвращает *this
```

<a id="sym-1763340"></a>

## boost::unordered::concurrent_node_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 212 · function

```
concurrent_node_set & boost::unordered::concurrent_node_set::operator =(concurrent_node_set && rhs)
```

Границы Ctags · строки 212–219

```
217 Записывает в table_ значение std::move(rhs.table_)
218 Возвращает *this
```

<a id="sym-1763341"></a>

## boost::unordered::concurrent_node_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 221 · function

```
concurrent_node_set & boost::unordered::concurrent_node_set::operator =(std::initializer_list<value_type> ilist)
```

Границы Ctags · строки 221–225

```
223 Записывает в table_ значение ilist
224 Возвращает *this
```

<a id="sym-1763342"></a>

## boost::unordered::concurrent_node_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 230 · function

```
size_type boost::unordered::concurrent_node_set::size() const
```

Возвращает результат table_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает table_.size()
```

<a id="sym-1763343"></a>

## boost::unordered::concurrent_node_set::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 231 · function

```
size_type boost::unordered::concurrent_node_set::max_size() const
```

Возвращает результат table_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает table_.max_size()
```

<a id="sym-1763344"></a>

## boost::unordered::concurrent_node_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 233 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::concurrent_node_set::empty() const
```

AST · строки 233–236

```
235 Возвращает size() == 0
```

<a id="sym-1763345"></a>

## boost::unordered::concurrent_node_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 239 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_set::visit(key_type const & k,F f)
```

AST с фрагментами · строки 239–243

```
241 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
242 Возвращает table_.visit(k, f)
```

<a id="sym-1763346"></a>

## boost::unordered::concurrent_node_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 246 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_set::visit(key_type const & k,F f) const
```

AST с фрагментами · строки 246–250

```
248 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
249 Возвращает table_.visit(k, f)
```

<a id="sym-1763347"></a>

## boost::unordered::concurrent_node_set::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 253 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_set::cvisit(key_type const & k,F f) const
```

AST с фрагментами · строки 253–257

```
255 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
256 Возвращает table_.visit(k, f)
```

<a id="sym-1763348"></a>

## boost::unordered::concurrent_node_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 262 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_set::visit(K && k,F f)
```

AST с фрагментами · строки 262–266

```
264 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
265 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763349"></a>

## boost::unordered::concurrent_node_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 271 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_set::visit(K && k,F f) const
```

AST с фрагментами · строки 271–275

```
273 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
274 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763350"></a>

## boost::unordered::concurrent_node_set::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 280 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_set::cvisit(K && k,F f) const
```

AST с фрагментами · строки 280–284

```
282 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
283 Возвращает table_.visit(std::forward<K>(k), f)
```

<a id="sym-1763351"></a>

## boost::unordered::concurrent_node_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 288 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_node_set::visit(FwdIterator first,FwdIterator last,F f)
```

AST с фрагментами · строки 288–293

```
290 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
291 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
292 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763352"></a>

## boost::unordered::concurrent_node_set::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 297 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_node_set::visit(FwdIterator first,FwdIterator last,F f) const
```

AST с фрагментами · строки 297–302

```
299 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
300 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
301 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763353"></a>

## boost::unordered::concurrent_node_set::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 306 · function

```
BOOST_FORCEINLINE size_t boost::unordered::concurrent_node_set::cvisit(FwdIterator first,FwdIterator last,F f) const
```

AST с фрагментами · строки 306–311

```
308 Вызывает BOOST_UNORDERED_STATIC_ASSERT_BULK_VISIT_ITERATOR(FwdIterator)
309 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
310 Возвращает table_.visit(first, last, f)
```

<a id="sym-1763354"></a>

## boost::unordered::concurrent_node_set::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 313 · function

```
size_type boost::unordered::concurrent_node_set::visit_all(F f)
```

AST с фрагментами · строки 313–317

```
315 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
316 Возвращает table_.visit_all(f)
```

<a id="sym-1763355"></a>

## boost::unordered::concurrent_node_set::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 319 · function

```
size_type boost::unordered::concurrent_node_set::visit_all(F f) const
```

AST с фрагментами · строки 319–323

```
321 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
322 Возвращает table_.visit_all(f)
```

<a id="sym-1763356"></a>

## boost::unordered::concurrent_node_set::cvisit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 325 · function

```
size_type boost::unordered::concurrent_node_set::cvisit_all(F f) const
```

AST с фрагментами · строки 325–329

```
327 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
328 Возвращает table_.cvisit_all(f)
```

<a id="sym-1763357"></a>

## boost::unordered::concurrent_node_set::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 335 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_node_set::visit_all(ExecPolicy && p,F f)
```

AST с фрагментами · строки 335–340

```
337 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
338 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
339 Вызывает table_.visit_all(p, f)
```

<a id="sym-1763358"></a>

## boost::unordered::concurrent_node_set::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 345 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_node_set::visit_all(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 345–350

```
347 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
348 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
349 Вызывает table_.visit_all(p, f)
```

<a id="sym-1763359"></a>

## boost::unordered::concurrent_node_set::cvisit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 355 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_node_set::cvisit_all(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 355–360

```
357 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
358 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
359 Вызывает table_.cvisit_all(p, f)
```

<a id="sym-1763360"></a>

## boost::unordered::concurrent_node_set::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 363 · function

```
bool boost::unordered::concurrent_node_set::visit_while(F f)
```

AST с фрагментами · строки 363–367

```
365 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
366 Возвращает table_.visit_while(f)
```

<a id="sym-1763361"></a>

## boost::unordered::concurrent_node_set::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 369 · function

```
bool boost::unordered::concurrent_node_set::visit_while(F f) const
```

AST с фрагментами · строки 369–373

```
371 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
372 Возвращает table_.visit_while(f)
```

<a id="sym-1763362"></a>

## boost::unordered::concurrent_node_set::cvisit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 375 · function

```
bool boost::unordered::concurrent_node_set::cvisit_while(F f) const
```

AST с фрагментами · строки 375–379

```
377 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
378 Возвращает table_.cvisit_while(f)
```

<a id="sym-1763363"></a>

## boost::unordered::concurrent_node_set::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 385 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_node_set::visit_while(ExecPolicy && p,F f)
```

AST с фрагментами · строки 385–390

```
387 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
388 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
389 Возвращает table_.visit_while(p, f)
```

<a id="sym-1763364"></a>

## boost::unordered::concurrent_node_set::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 395 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_node_set::visit_while(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 395–400

```
397 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
398 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
399 Возвращает table_.visit_while(p, f)
```

<a id="sym-1763365"></a>

## boost::unordered::concurrent_node_set::cvisit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 405 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,bool>::type boost::unordered::concurrent_node_set::cvisit_while(ExecPolicy && p,F f) const
```

AST с фрагментами · строки 405–410

```
407 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
408 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy)
409 Возвращает table_.cvisit_while(p, f)
```

<a id="sym-1763366"></a>

## boost::unordered::concurrent_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 416 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert(value_type const & obj)
```

Возвращает результат table_.insert с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает table_.insert(obj)
```

<a id="sym-1763367"></a>

## boost::unordered::concurrent_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 421 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert(value_type && obj)
```

AST · строки 421–424

```
423 Возвращает table_.insert(std::move(obj))
```

<a id="sym-1763368"></a>

## boost::unordered::concurrent_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 430 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_set::insert(K && k)
```

AST · строки 430–433

```
432 Возвращает table_.try_emplace(std::forward<K>(k))
```

<a id="sym-1763369"></a>

## boost::unordered::concurrent_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 436 · function

```
size_type boost::unordered::concurrent_node_set::insert(InputIterator begin,InputIterator end)
```

AST · строки 436–443

```
438 Объявляет — size_type count_elements = 0;
439 Цикл — for (auto pos = begin; pos != end; ++pos, ++count_elements)
440   Вызывает table_.emplace(*pos)
442 Возвращает count_elements
```

<a id="sym-1763370"></a>

## boost::unordered::concurrent_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 445 · function

```
size_type boost::unordered::concurrent_node_set::insert(std::initializer_list<value_type> ilist)
```

AST · строки 445–448

```
447 Возвращает this->insert(ilist.begin(), ilist.end())
```

<a id="sym-1763371"></a>

## boost::unordered::concurrent_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 450 · function

```
insert_return_type boost::unordered::concurrent_node_set::insert(node_type && nh)
```

AST · строки 450–467

```
452 Операция — using access = detail::foa::node_handle_access;
454 Если (nh.empty())
455   Возвращает {false, node_type{}}
459 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
461 Если (table_.insert(std::move(access::element(nh))))
462   Вызывает access::reset(nh)
463   Возвращает {true, node_type{}}
464 Иначе
465   Возвращает {false, std::move(nh)}
```

<a id="sym-1763372"></a>

## boost::unordered::concurrent_node_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 470 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert_or_visit(value_type const & obj,F f)
```

AST с фрагментами · строки 470–474

```
472 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
473 Возвращает table_.insert_or_visit(obj, f)
```

<a id="sym-1763373"></a>

## boost::unordered::concurrent_node_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 477 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert_or_visit(value_type && obj,F f)
```

AST с фрагментами · строки 477–481

```
479 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
480 Возвращает table_.insert_or_visit(std::move(obj), f)
```

<a id="sym-1763374"></a>

## boost::unordered::concurrent_node_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 487 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_set::insert_or_visit(K && k,F f)
```

AST с фрагментами · строки 487–491

```
489 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
490 Возвращает table_.try_emplace_or_visit(std::forward<K>(k), f)
```

<a id="sym-1763375"></a>

## boost::unordered::concurrent_node_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 494 · function

```
size_type boost::unordered::concurrent_node_set::insert_or_visit(InputIterator first,InputIterator last,F f)
```

AST с фрагментами · строки 494–502

```
496 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
497 Объявляет — size_type count_elements = 0;
498 Цикл — for (; first != last; ++first, ++count_elements)
499   Вызывает table_.emplace_or_visit(*first, f)
501 Возвращает count_elements
```

<a id="sym-1763376"></a>

## boost::unordered::concurrent_node_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 505 · function

```
size_type boost::unordered::concurrent_node_set::insert_or_visit(std::initializer_list<value_type> ilist,F f)
```

AST с фрагментами · строки 505–509

```
507 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
508 Возвращает this->insert_or_visit(ilist.begin(), ilist.end(), std::ref(f))
```

<a id="sym-1763377"></a>

## boost::unordered::concurrent_node_set::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 512 · function

```
insert_return_type boost::unordered::concurrent_node_set::insert_or_visit(node_type && nh,F f)
```

AST с фрагментами · строки 512–530

```
514 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
515 Операция — using access = detail::foa::node_handle_access;
517 Если (nh.empty())
518   Возвращает {false, node_type{}}
522 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
524 Если (table_.insert_or_visit(std::move(access::element(nh)), f))
525   Вызывает access::reset(nh)
526   Возвращает {true, node_type{}}
527 Иначе
528   Возвращает {false, std::move(nh)}
```

<a id="sym-1763378"></a>

## boost::unordered::concurrent_node_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 533 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert_or_cvisit(value_type const & obj,F f)
```

AST с фрагментами · строки 533–537

```
535 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
536 Возвращает table_.insert_or_cvisit(obj, f)
```

<a id="sym-1763379"></a>

## boost::unordered::concurrent_node_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 540 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert_or_cvisit(value_type && obj,F f)
```

AST с фрагментами · строки 540–544

```
542 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
543 Возвращает table_.insert_or_cvisit(std::move(obj), f)
```

<a id="sym-1763380"></a>

## boost::unordered::concurrent_node_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 550 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_set::insert_or_cvisit(K && k,F f)
```

AST с фрагментами · строки 550–554

```
552 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
553 Возвращает table_.try_emplace_or_cvisit(std::forward<K>(k), f)
```

<a id="sym-1763381"></a>

## boost::unordered::concurrent_node_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 557 · function

```
size_type boost::unordered::concurrent_node_set::insert_or_cvisit(InputIterator first,InputIterator last,F f)
```

AST с фрагментами · строки 557–565

```
559 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
560 Объявляет — size_type count_elements = 0;
561 Цикл — for (; first != last; ++first, ++count_elements)
562   Вызывает table_.emplace_or_cvisit(*first, f)
564 Возвращает count_elements
```

<a id="sym-1763382"></a>

## boost::unordered::concurrent_node_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 568 · function

```
size_type boost::unordered::concurrent_node_set::insert_or_cvisit(std::initializer_list<value_type> ilist,F f)
```

AST с фрагментами · строки 568–572

```
570 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
571 Возвращает this->insert_or_cvisit(ilist.begin(), ilist.end(), std::ref(f))
```

<a id="sym-1763383"></a>

## boost::unordered::concurrent_node_set::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 575 · function

```
insert_return_type boost::unordered::concurrent_node_set::insert_or_cvisit(node_type && nh,F f)
```

AST с фрагментами · строки 575–593

```
577 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F)
578 Операция — using access = detail::foa::node_handle_access;
580 Если (nh.empty())
581   Возвращает {false, node_type{}}
585 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
587 Если (table_.insert_or_cvisit(std::move(access::element(nh)), f))
588   Вызывает access::reset(nh)
589   Возвращает {true, node_type{}}
590 Иначе
591   Возвращает {false, std::move(nh)}
```

<a id="sym-1763384"></a>

## boost::unordered::concurrent_node_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 596 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert_and_visit(value_type const & obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 596–602

```
599 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
600 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
601 Возвращает table_.insert_and_visit(obj, f1, f2)
```

<a id="sym-1763385"></a>

## boost::unordered::concurrent_node_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 605 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert_and_visit(value_type && obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 605–610

```
607 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
608 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
609 Возвращает table_.insert_and_visit(std::move(obj), f1, f2)
```

<a id="sym-1763386"></a>

## boost::unordered::concurrent_node_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 616 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_set::insert_and_visit(K && k,F1 f1,F2 f2)
```

AST с фрагментами · строки 616–621

```
618 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
619 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
620 Возвращает table_.try_emplace_and_visit(std::forward<K>(k), f1, f2)
```

<a id="sym-1763387"></a>

## boost::unordered::concurrent_node_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 624 · function

```
size_type boost::unordered::concurrent_node_set::insert_and_visit(InputIterator first,InputIterator last,F1 f1,F2 f2)
```

AST с фрагментами · строки 624–634

```
627 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
628 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
629 Объявляет — size_type count_elements = 0;
630 Цикл — for (; first != last; ++first, ++count_elements)
631   Вызывает table_.emplace_and_visit(*first, f1, f2)
633 Возвращает count_elements
```

<a id="sym-1763388"></a>

## boost::unordered::concurrent_node_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 637 · function

```
size_type boost::unordered::concurrent_node_set::insert_and_visit(std::initializer_list<value_type> ilist,F1 f1,F2 f2)
```

AST с фрагментами · строки 637–644

```
640 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
641 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
642 Возвращает this->insert_and_visit( ilist.begin(), ilist.end(), std::ref(f1), std::ref(f2))
```

<a id="sym-1763389"></a>

## boost::unordered::concurrent_node_set::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 647 · function

```
insert_return_type boost::unordered::concurrent_node_set::insert_and_visit(node_type && nh,F1 f1,F2 f2)
```

AST с фрагментами · строки 647–666

```
649 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
650 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
651 Операция — using access = detail::foa::node_handle_access;
653 Если (nh.empty())
654   Возвращает {false, node_type{}}
658 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
660 Если (table_.insert_and_visit(std::move(access::element(nh)), f1, f2))
661   Вызывает access::reset(nh)
662   Возвращает {true, node_type{}}
663 Иначе
664   Возвращает {false, std::move(nh)}
```

<a id="sym-1763390"></a>

## boost::unordered::concurrent_node_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 669 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert_and_cvisit(value_type const & obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 669–675

```
672 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
673 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
674 Возвращает table_.insert_and_cvisit(obj, f1, f2)
```

<a id="sym-1763391"></a>

## boost::unordered::concurrent_node_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 678 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::insert_and_cvisit(value_type && obj,F1 f1,F2 f2)
```

AST с фрагментами · строки 678–683

```
680 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
681 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
682 Возвращает table_.insert_and_cvisit(std::move(obj), f1, f2)
```

<a id="sym-1763392"></a>

## boost::unordered::concurrent_node_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 689 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_set::insert_and_cvisit(K && k,F1 f1,F2 f2)
```

AST с фрагментами · строки 689–694

```
691 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
692 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
693 Возвращает table_.try_emplace_and_cvisit(std::forward<K>(k), f1, f2)
```

<a id="sym-1763393"></a>

## boost::unordered::concurrent_node_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 697 · function

```
size_type boost::unordered::concurrent_node_set::insert_and_cvisit(InputIterator first,InputIterator last,F1 f1,F2 f2)
```

AST с фрагментами · строки 697–707

```
700 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
701 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
702 Объявляет — size_type count_elements = 0;
703 Цикл — for (; first != last; ++first, ++count_elements)
704   Вызывает table_.emplace_and_cvisit(*first, f1, f2)
706 Возвращает count_elements
```

<a id="sym-1763394"></a>

## boost::unordered::concurrent_node_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 710 · function

```
size_type boost::unordered::concurrent_node_set::insert_and_cvisit(std::initializer_list<value_type> ilist,F1 f1,F2 f2)
```

AST с фрагментами · строки 710–717

```
713 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
714 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
715 Возвращает this->insert_and_cvisit( ilist.begin(), ilist.end(), std::ref(f1), std::ref(f2))
```

<a id="sym-1763395"></a>

## boost::unordered::concurrent_node_set::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 720 · function

```
insert_return_type boost::unordered::concurrent_node_set::insert_and_cvisit(node_type && nh,F1 f1,F2 f2)
```

AST с фрагментами · строки 720–739

```
722 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F1)
723 Вызывает BOOST_UNORDERED_STATIC_ASSERT_CONST_INVOCABLE(F2)
724 Операция — using access = detail::foa::node_handle_access;
726 Если (nh.empty())
727   Возвращает {false, node_type{}}
731 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
733 Если (table_.insert_and_cvisit(std::move(access::element(nh)), f1, f2))
734   Вызывает access::reset(nh)
735   Возвращает {true, node_type{}}
736 Иначе
737   Возвращает {false, std::move(nh)}
```

<a id="sym-1763396"></a>

## boost::unordered::concurrent_node_set::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 741 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::emplace(Args &&...args)
```

AST · строки 741–744

```
743 Возвращает table_.emplace(std::forward<Args>(args)...)
```

<a id="sym-1763397"></a>

## boost::unordered::concurrent_node_set::emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 747 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::emplace_or_visit(Arg && arg,Args &&...args)
```

AST с фрагментами · строки 747–752

```
749 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
750 Возвращает table_.emplace_or_visit( std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763398"></a>

## boost::unordered::concurrent_node_set::emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 755 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::emplace_or_cvisit(Arg && arg,Args &&...args)
```

AST с фрагментами · строки 755–760

```
757 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg, Args...)
758 Возвращает table_.emplace_or_cvisit( std::forward<Arg>(arg), std::forward<Args>(args)...)
```

<a id="sym-1763399"></a>

## boost::unordered::concurrent_node_set::emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 763 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::emplace_and_visit(Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 763–772

```
766 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_CONST_INVOCABLE( Arg1, Arg2, Args...)
768 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
769 Возвращает table_.emplace_and_visit( std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763400"></a>

## boost::unordered::concurrent_node_set::emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 775 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::emplace_and_cvisit(Arg1 && arg1,Arg2 && arg2,Args &&...args)
```

AST с фрагментами · строки 775–784

```
778 Вызывает BOOST_UNORDERED_STATIC_ASSERT_PENULTIMATE_ARG_CONST_INVOCABLE( Arg1, Arg2, Args...)
780 Вызывает BOOST_UNORDERED_STATIC_ASSERT_LAST_ARG_CONST_INVOCABLE(Arg2, Args...)
781 Возвращает table_.emplace_and_cvisit( std::forward<Arg1>(arg1), std::forward<Arg2>(arg2), std::forward<Args>(args)...)
```

<a id="sym-1763401"></a>

## boost::unordered::concurrent_node_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 786 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_set::erase(key_type const & k)
```

Возвращает результат table_.erase с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–789

```
788 Возвращает table_.erase(k)
```

<a id="sym-1763402"></a>

## boost::unordered::concurrent_node_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 794 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_set::erase(K && k)
```

AST · строки 794–797

```
796 Возвращает table_.erase(std::forward<K>(k))
```

<a id="sym-1763403"></a>

## boost::unordered::concurrent_node_set::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 800 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_set::erase_if(key_type const & k,F f)
```

Возвращает результат table_.erase_if с аргументами k, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает table_.erase_if(k, f)
```

<a id="sym-1763404"></a>

## boost::unordered::concurrent_node_set::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 810 · function

```
boost::unordered::concurrent_node_set::erase_if(K && k,F f)
```

AST · строки 810–813

```
812 Возвращает table_.erase_if(std::forward<K>(k), f)
```

<a id="sym-1763405"></a>

## boost::unordered::concurrent_node_set::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 819 · function

```
std::enable_if<detail::is_execution_policy<ExecPolicy>::value,void>::type boost::unordered::concurrent_node_set::erase_if(ExecPolicy && p,F f)
```

AST с фрагментами · строки 819–823

```
821 Вызывает BOOST_UNORDERED_STATIC_ASSERT_EXEC_POLICY(ExecPolicy) table_.erase_if(p, f)
```

<a id="sym-1763406"></a>

## boost::unordered::concurrent_node_set::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 826 · function

```
size_type boost::unordered::concurrent_node_set::erase_if(F f)
```

Возвращает результат table_.erase_if с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–826

```
826 Возвращает table_.erase_if(f)
```

<a id="sym-1763407"></a>

## boost::unordered::concurrent_node_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 828 · function

```
void boost::unordered::concurrent_node_set::swap(concurrent_node_set & other)
```

Возвращает результат table_.swap с аргументами other.table_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–833

```
832 Возвращает table_.swap(other.table_)
```

<a id="sym-1763408"></a>

## boost::unordered::concurrent_node_set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 835 · function

```
node_type boost::unordered::concurrent_node_set::extract(key_type const & key)
```

AST · строки 835–840

```
837 Объявляет — node_type nh;
838 Вызывает table_.extract(key, detail::foa::node_handle_emplacer(nh))
839 Возвращает nh
```

<a id="sym-1763409"></a>

## boost::unordered::concurrent_node_set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 845 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,node_type>::type boost::unordered::concurrent_node_set::extract(K const & key)
```

AST · строки 845–850

```
847 Объявляет — node_type nh;
848 Вызывает table_.extract(key, detail::foa::node_handle_emplacer(nh))
849 Возвращает nh
```

<a id="sym-1763410"></a>

## boost::unordered::concurrent_node_set::extract_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 853 · function

```
node_type boost::unordered::concurrent_node_set::extract_if(key_type const & key,F f)
```

AST · строки 853–858

```
855 Объявляет — node_type nh;
856 Вызывает table_.extract_if(key, f, detail::foa::node_handle_emplacer(nh))
857 Возвращает nh
```

<a id="sym-1763411"></a>

## boost::unordered::concurrent_node_set::extract_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 863 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,node_type>::type boost::unordered::concurrent_node_set::extract_if(K const & key,F f)
```

AST · строки 863–868

```
865 Объявляет — node_type nh;
866 Вызывает table_.extract_if(key, f, detail::foa::node_handle_emplacer(nh))
867 Возвращает nh
```

<a id="sym-1763412"></a>

## boost::unordered::concurrent_node_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 870 · function

```
void boost::unordered::concurrent_node_set::clear()
```

Передаёт управление table_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 870–870

```
870 Вызывает table_.clear()
```

<a id="sym-1763413"></a>

## boost::unordered::concurrent_node_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 873 · function

```
size_type boost::unordered::concurrent_node_set::merge(concurrent_node_set<Key,H2,P2,Allocator> & x)
```

AST · строки 873–877

```
875 Вызывает BOOST_ASSERT(get_allocator() == x.get_allocator())
876 Возвращает table_.merge(x.table_)
```

<a id="sym-1763414"></a>

## boost::unordered::concurrent_node_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 880 · function

```
size_type boost::unordered::concurrent_node_set::merge(concurrent_node_set<Key,H2,P2,Allocator> && x)
```

Возвращает результат merge с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает merge(x)
```

<a id="sym-1763415"></a>

## boost::unordered::concurrent_node_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 885 · function

```
BOOST_FORCEINLINE size_type boost::unordered::concurrent_node_set::count(key_type const & k) const
```

Возвращает результат table_.count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–888

```
887 Возвращает table_.count(k)
```

<a id="sym-1763416"></a>

## boost::unordered::concurrent_node_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 893 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::concurrent_node_set::count(K const & k)
```

Возвращает результат table_.count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает table_.count(k)
```

<a id="sym-1763417"></a>

## boost::unordered::concurrent_node_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 898 · function

```
BOOST_FORCEINLINE bool boost::unordered::concurrent_node_set::contains(key_type const & k) const
```

Возвращает результат table_.contains с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает table_.contains(k)
```

<a id="sym-1763418"></a>

## boost::unordered::concurrent_node_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 906 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::concurrent_node_set::contains(K const & k) const
```

Возвращает результат table_.contains с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–909

```
908 Возвращает table_.contains(k)
```

<a id="sym-1763419"></a>

## boost::unordered::concurrent_node_set::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 913 · function

```
size_type boost::unordered::concurrent_node_set::bucket_count() const
```

Возвращает результат table_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–913

```
913 Возвращает table_.capacity()
```

<a id="sym-1763420"></a>

## boost::unordered::concurrent_node_set::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 915 · function

```
float boost::unordered::concurrent_node_set::load_factor() const
```

Возвращает результат table_.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–915

```
915 Возвращает table_.load_factor()
```

<a id="sym-1763421"></a>

## boost::unordered::concurrent_node_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 916 · function

```
float boost::unordered::concurrent_node_set::max_load_factor() const
```

Возвращает результат table_.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–919

```
918 Возвращает table_.max_load_factor()
```

<a id="sym-1763422"></a>

## boost::unordered::concurrent_node_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 920 · function

```
void boost::unordered::concurrent_node_set::max_load_factor(float)
```

AST · строки 920–920

```
920 Пустое тело функции.
```

<a id="sym-1763423"></a>

## boost::unordered::concurrent_node_set::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 921 · function

```
size_type boost::unordered::concurrent_node_set::max_load() const
```

Возвращает результат table_.max_load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–921

```
921 Возвращает table_.max_load()
```

<a id="sym-1763424"></a>

## boost::unordered::concurrent_node_set::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 923 · function

```
void boost::unordered::concurrent_node_set::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 923–923

```
923 Вызывает table_.rehash(n)
```

<a id="sym-1763425"></a>

## boost::unordered::concurrent_node_set::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 924 · function

```
void boost::unordered::concurrent_node_set::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 924–924

```
924 Вызывает table_.reserve(n)
```

<a id="sym-1763426"></a>

## boost::unordered::concurrent_node_set::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 929 · function

```
stats boost::unordered::concurrent_node_set::get_stats() const
```

Возвращает результат table_.get_stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–929

```
929 Возвращает table_.get_stats()
```

<a id="sym-1763427"></a>

## boost::unordered::concurrent_node_set::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 931 · function

```
void boost::unordered::concurrent_node_set::reset_stats()
```

Передаёт управление table_.reset_stats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 931–931

```
931 Вызывает table_.reset_stats()
```

<a id="sym-1763428"></a>

## boost::unordered::concurrent_node_set::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 936 · function

```
allocator_type boost::unordered::concurrent_node_set::get_allocator() const
```

Возвращает результат table_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 936–939

```
938 Возвращает table_.get_allocator()
```

<a id="sym-1763429"></a>

## boost::unordered::concurrent_node_set::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 941 · function

```
hasher boost::unordered::concurrent_node_set::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–941

```
941 Возвращает table_.hash_function()
```

<a id="sym-1763430"></a>

## boost::unordered::concurrent_node_set::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 942 · function

```
key_equal boost::unordered::concurrent_node_set::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–942

```
942 Возвращает table_.key_eq()
```

<a id="sym-1763431"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 946 · function

```
bool boost::unordered::operator ==(concurrent_node_set<Key,Hash,KeyEqual,Allocator> const & lhs,concurrent_node_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

Результат определяет оператор == для левого операнда lhs.table_ и правого операнда rhs.table_.

AST · строки 946–951

```
950 Возвращает lhs.table_ == rhs.table_
```

<a id="sym-1763432"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 954 · function

```
bool boost::unordered::operator !=(concurrent_node_set<Key,Hash,KeyEqual,Allocator> const & lhs,concurrent_node_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

AST · строки 954–959

```
958 Возвращает !(lhs == rhs)
```

<a id="sym-1763433"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 962 · function

```
void boost::unordered::swap(concurrent_node_set<Key,Hash,Pred,Alloc> & x,concurrent_node_set<Key,Hash,Pred,Alloc> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 962–967

```
966 Вызывает x.swap(y)
```

<a id="sym-1763434"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 970 · function

```
concurrent_node_set<K,H,P,A>::size_type boost::unordered::erase_if(concurrent_node_set<K,H,P,A> & c,Predicate pred)
```

Возвращает результат c.table_.erase_if с аргументами pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–974

```
973 Возвращает c.table_.erase_if(pred)
```

<a id="sym-1763435"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 977 · function

```
void boost::unordered::serialize(Archive & ar,concurrent_node_set<K,H,KE,A> & c,unsigned int)
```

AST · строки 977–981

```
980 Операция — ar & core::make_nvp("table",c.table_)
```

<a id="sym-1763436"></a>

## boost::unordered::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 996 · prototype

```
boost::unordered::concurrent_node_set(InputIterator,InputIterator,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1763437"></a>

## boost::unordered::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 1008 · prototype

```
boost::unordered::concurrent_node_set(std::initializer_list<T>,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1763438"></a>

## boost::unordered::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 1016 · prototype

```
boost::unordered::concurrent_node_set(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763439"></a>

## boost::unordered::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 1026 · prototype

```
boost::unordered::concurrent_node_set(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763440"></a>

## boost::unordered::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 1037 · prototype

```
boost::unordered::concurrent_node_set(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763441"></a>

## boost::unordered::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 1046 · prototype

```
boost::unordered::concurrent_node_set(std::initializer_list<T>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763442"></a>

## boost::unordered::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 1051 · prototype

```
boost::unordered::concurrent_node_set(std::initializer_list<T>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763443"></a>

## boost::unordered::concurrent_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set.hpp, строка 1057 · prototype

```
boost::unordered::concurrent_node_set(std::initializer_list<T>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763444"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set_fwd.hpp, строка 35 · prototype

```
bool boost::unordered::operator ==(concurrent_node_set<Key,Hash,KeyEqual,Allocator> const & lhs,concurrent_node_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763431)

<a id="sym-1763445"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set_fwd.hpp, строка 40 · prototype

```
bool boost::unordered::operator !=(concurrent_node_set<Key,Hash,KeyEqual,Allocator> const & lhs,concurrent_node_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763432)

<a id="sym-1763446"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set_fwd.hpp, строка 45 · prototype

```
void boost::unordered::swap(concurrent_node_set<Key,Hash,Pred,Alloc> & x,concurrent_node_set<Key,Hash,Pred,Alloc> & y)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763433)

<a id="sym-1763447"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/concurrent_node_set_fwd.hpp, строка 50 · prototype

```
concurrent_node_set<K,H,P,A>::size_type boost::unordered::erase_if(concurrent_node_set<K,H,P,A> & c,Predicate pred)
```

[Разбор связанной реализации](symbols-1764.md#sym-1763434)

<a id="sym-1763448"></a>

## boost::unordered::detail::allocator_policy::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/allocator_constructed.hpp, строка 22 · function

```
void boost::unordered::detail::allocator_policy::construct(Allocator & a,T * p,Args &&...args)
```

AST · строки 22–25

```
24 Вызывает boost::allocator_construct(a, p, std::forward<Args>(args)...)
```

<a id="sym-1763449"></a>

## boost::unordered::detail::allocator_policy::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/allocator_constructed.hpp, строка 28 · function

```
void boost::unordered::detail::allocator_policy::destroy(Allocator & a,T * p)
```

Передаёт управление boost::allocator_destroy с аргументами a, p. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает boost::allocator_destroy(a, p)
```

<a id="sym-1763450"></a>

## boost::unordered::detail::allocator_constructed::allocator_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/allocator_constructed.hpp, строка 43 · function

```
boost::unordered::detail::allocator_constructed::allocator_constructed(Allocator const & alloc_,Args &&...args)
```

AST · строки 43–48

```
44 Инициализирует — : alloc(alloc_)
46 Вызывает Policy::construct( alloc, storage.address(), std::forward<Args>(args)...)
```

<a id="sym-1763451"></a>

## boost::unordered::detail::allocator_constructed::~allocator_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/allocator_constructed.hpp, строка 50 · function

```
boost::unordered::detail::allocator_constructed::~allocator_constructed()
```

AST · строки 50–50

```
50 Вызывает Policy::destroy(alloc, storage.address())
```

<a id="sym-1763452"></a>

## boost::unordered::detail::allocator_constructed::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/allocator_constructed.hpp, строка 52 · function

```
T & boost::unordered::detail::allocator_constructed::value()
```

Границы Ctags · строки 52–52

```
52 Возвращает *storage.address()
```

<a id="sym-1763453"></a>

## boost::unordered::detail::archive_constructed::archive_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/archive_constructed.hpp, строка 29 · function

```
boost::unordered::detail::archive_constructed::archive_constructed(const char * name,Archive & ar,unsigned int version)
```

AST с фрагментами · строки 29–40

```
31 Вызывает core::load_construct_data_adl(ar,std::addressof(get()),version)
32 Операция — BOOST_TRY{ ar>>core::make_nvp(name,get())
```

<a id="sym-1763454"></a>

## boost::unordered::detail::archive_constructed::~archive_constructed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/archive_constructed.hpp, строка 42 · function

```
boost::unordered::detail::archive_constructed::~archive_constructed()
```

AST · строки 42–45

```
44 Вызывает get().~T()
```

<a id="sym-1763455"></a>

## boost::unordered::detail::archive_constructed::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/archive_constructed.hpp, строка 56 · function

```
T & boost::unordered::detail::archive_constructed::get()
```

Границы Ctags · строки 56–56

```
56 Возвращает *space.address()
```

<a id="sym-1763456"></a>

## boost::unordered::detail::bad_archive_exception::bad_archive_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/bad_archive_exception.hpp, строка 20 · function

```
boost::unordered::detail::bad_archive_exception::bad_archive_exception()
```

AST · строки 20–20

```
20 Инициализирует — :std::runtime_error("Invalid or corrupted archive")
20 Пустое тело функции.
```

<a id="sym-1763457"></a>

## boost::unordered::detail::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 146 · function

```
boost::unordered::detail::node::node()
```

AST · строки 146–146

```
146 Инициализирует — : next(), buf()
146 Пустое тело функции.
```

<a id="sym-1763458"></a>

## boost::unordered::detail::node::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 148 · function

```
value_type * boost::unordered::detail::node::value_ptr()
```

Возвращает результат buf.address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает buf.address()
```

<a id="sym-1763459"></a>

## boost::unordered::detail::node::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 153 · function

```
value_type & boost::unordered::detail::node::value()
```

Границы Ctags · строки 153–156

```
155 Возвращает *buf.address()
```

<a id="sym-1763460"></a>

## boost::unordered::detail::bucket::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 169 · function

```
boost::unordered::detail::bucket::bucket()
```

AST · строки 169–169

```
169 Инициализирует — : next()
169 Пустое тело функции.
```

<a id="sym-1763461"></a>

## boost::unordered::detail::bucket_group::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 179 · prototype

```
boost::unordered::detail::bucket_group::BOOST_STATIC_CONSTANT(std::size_t,N=sizeof (std::size_t)* CHAR_BIT)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1763462"></a>

## boost::unordered::detail::bucket_group::bucket_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 185 · function

```
boost::unordered::detail::bucket_group::bucket_group()
```

AST · строки 185–185

```
185 Инициализирует — : buckets(), bitmask(0), next(), prev()
185 Пустое тело функции.
```

<a id="sym-1763463"></a>

## boost::unordered::detail::bucket_group::~bucket_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 186 · function

```
boost::unordered::detail::bucket_group::~bucket_group()
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1763464"></a>

## boost::unordered::detail::set_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 189 · function

```
std::size_t boost::unordered::detail::set_bit(std::size_t n)
```

AST · строки 189–189

```
189 Возвращает std::size_t(1) << n
```

<a id="sym-1763465"></a>

## boost::unordered::detail::reset_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 191 · function

```
std::size_t boost::unordered::detail::reset_bit(std::size_t n)
```

AST · строки 191–194

```
193 Возвращает ~(std::size_t(1) << n)
```

<a id="sym-1763466"></a>

## boost::unordered::detail::reset_first_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 196 · function

```
std::size_t boost::unordered::detail::reset_first_bits(std::size_t n)
```

AST · строки 196–199

```
198 Возвращает ~(~(std::size_t(0)) >> (sizeof(std::size_t) * 8 - n))
```

<a id="sym-1763467"></a>

## boost::unordered::detail::grouped_bucket_iterator::grouped_bucket_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 221 · function

```
boost::unordered::detail::grouped_bucket_iterator::grouped_bucket_iterator()
```

AST · строки 221–221

```
221 Инициализирует — : p(), pbg()
221 Пустое тело функции.
```

<a id="sym-1763468"></a>

## boost::unordered::detail::grouped_bucket_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 223 · function

```
reference boost::unordered::detail::grouped_bucket_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает dereference()
```

<a id="sym-1763469"></a>

## boost::unordered::detail::grouped_bucket_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 224 · function

```
pointer boost::unordered::detail::grouped_bucket_iterator::operator ->() const
```

Возвращает результат boost::to_address с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает boost::to_address(p)
```

<a id="sym-1763470"></a>

## boost::unordered::detail::grouped_bucket_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 226 · function

```
grouped_bucket_iterator & boost::unordered::detail::grouped_bucket_iterator::operator ++()
```

Границы Ctags · строки 226–230

```
228 Вызывает increment()
229 Возвращает *this
```

<a id="sym-1763471"></a>

## boost::unordered::detail::grouped_bucket_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 232 · function

```
grouped_bucket_iterator boost::unordered::detail::grouped_bucket_iterator::operator ++(int)
```

AST · строки 232–237

```
234 Объявляет — grouped_bucket_iterator old = *this;
235 Вызывает increment()
236 Возвращает old
```

<a id="sym-1763472"></a>

## boost::unordered::detail::grouped_bucket_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 239 · function

```
bool boost::unordered::detail::grouped_bucket_iterator::operator ==(grouped_bucket_iterator const & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает equal(other)
```

<a id="sym-1763473"></a>

## boost::unordered::detail::grouped_bucket_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 244 · function

```
bool boost::unordered::detail::grouped_bucket_iterator::operator !=(grouped_bucket_iterator const & other) const
```

AST · строки 244–247

```
246 Возвращает !equal(other)
```

<a id="sym-1763474"></a>

## boost::unordered::detail::grouped_bucket_iterator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 253 · prototype

```
boost::unordered::detail::grouped_bucket_iterator::BOOST_STATIC_CONSTANT(std::size_t,N=bucket_group<Bucket>::N)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1763475"></a>

## boost::unordered::detail::grouped_bucket_iterator::grouped_bucket_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 255 · function

```
boost::unordered::detail::grouped_bucket_iterator::grouped_bucket_iterator(bucket_pointer p_,bucket_group_pointer pbg_)
```

AST · строки 255–258

```
256 Инициализирует — : p(p_), pbg(pbg_)
257 Пустое тело функции.
```

<a id="sym-1763476"></a>

## boost::unordered::detail::grouped_bucket_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 260 · function

```
Bucket & boost::unordered::detail::grouped_bucket_iterator::dereference() const
```

Границы Ctags · строки 260–260

```
260 Возвращает *p
```

<a id="sym-1763477"></a>

## boost::unordered::detail::grouped_bucket_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 262 · function

```
bool boost::unordered::detail::grouped_bucket_iterator::equal(const grouped_bucket_iterator & x) const
```

Результат определяет оператор == для левого операнда p и правого операнда x.p.

AST · строки 262–265

```
264 Возвращает p == x.p
```

<a id="sym-1763478"></a>

## boost::unordered::detail::grouped_bucket_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 267 · function

```
void boost::unordered::detail::grouped_bucket_iterator::increment()
```

AST · строки 267–282

```
269 Объявляет — std::size_t const offset = static_cast<std::size_t>(p - pbg->buckets);
271 Объявляет — std::size_t n = std::size_t(boost::core::countr_zero( pbg->bitmask & reset_first_bits(offset + 1)));
274 Если (n < N)
275   Записывает в p значение pbg->buckets + static_cast<difference_type>(n)
276 Иначе
277   Записывает в pbg значение pbg->next
279   Объявляет — std::ptrdiff_t x = boost::core::countr_zero(pbg->bitmask);
280   Записывает в p значение pbg->buckets + x
```

<a id="sym-1763479"></a>

## boost::unordered::detail::serialization_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 285 · function

```
void boost::unordered::detail::serialization_track(Archive & ar,grouped_bucket_iterator const & x)
```

AST · строки 285–291

```
289 Вызывает track_address(ar, x.p)
290 Вызывает track_address(ar, x.pbg)
```

<a id="sym-1763480"></a>

## boost::unordered::detail::grouped_bucket_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 295 · function

```
void boost::unordered::detail::grouped_bucket_iterator::serialize(Archive & ar,unsigned int)
```

AST · строки 295–300

```
298 Вызывает serialize_tracked_address(ar, p)
299 Вызывает serialize_tracked_address(ar, pbg)
```

<a id="sym-1763481"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::grouped_local_bucket_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 317 · function

```
boost::unordered::detail::grouped_local_bucket_iterator::grouped_local_bucket_iterator()
```

AST · строки 317–317

```
317 Инициализирует — : p()
317 Пустое тело функции.
```

<a id="sym-1763482"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 319 · function

```
reference boost::unordered::detail::grouped_local_bucket_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает dereference()
```

<a id="sym-1763483"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 321 · function

```
pointer boost::unordered::detail::grouped_local_bucket_iterator::operator ->() const
```

AST · строки 321–324

```
323 Возвращает std::addressof(dereference())
```

<a id="sym-1763484"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 326 · function

```
grouped_local_bucket_iterator & boost::unordered::detail::grouped_local_bucket_iterator::operator ++()
```

Границы Ctags · строки 326–330

```
328 Вызывает increment()
329 Возвращает *this
```

<a id="sym-1763485"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 332 · function

```
grouped_local_bucket_iterator boost::unordered::detail::grouped_local_bucket_iterator::operator ++(int)
```

AST · строки 332–337

```
334 Объявляет — grouped_local_bucket_iterator old = *this;
335 Вызывает increment()
336 Возвращает old
```

<a id="sym-1763486"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 339 · function

```
bool boost::unordered::detail::grouped_local_bucket_iterator::operator ==(grouped_local_bucket_iterator const & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–343

```
342 Возвращает equal(other)
```

<a id="sym-1763487"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 345 · function

```
bool boost::unordered::detail::grouped_local_bucket_iterator::operator !=(grouped_local_bucket_iterator const & other) const
```

AST · строки 345–349

```
348 Возвращает !equal(other)
```

<a id="sym-1763488"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::grouped_local_bucket_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 357 · function

```
boost::unordered::detail::grouped_local_bucket_iterator::grouped_local_bucket_iterator(node_pointer p_)
```

AST · строки 357–357

```
357 Инициализирует — : p(p_)
357 Пустое тело функции.
```

<a id="sym-1763489"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 359 · function

```
value_type & boost::unordered::detail::grouped_local_bucket_iterator::dereference() const
```

Возвращает результат p->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 359–359

```
359 Возвращает p->value()
```

<a id="sym-1763490"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 361 · function

```
bool boost::unordered::detail::grouped_local_bucket_iterator::equal(const grouped_local_bucket_iterator & x) const
```

Результат определяет оператор == для левого операнда p и правого операнда x.p.

AST · строки 361–364

```
363 Возвращает p == x.p
```

<a id="sym-1763491"></a>

## boost::unordered::detail::grouped_local_bucket_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 366 · function

```
void boost::unordered::detail::grouped_local_bucket_iterator::increment()
```

Выполняет присваивание p из p->next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 366–366

```
366 Записывает в p значение p->next
```

<a id="sym-1763492"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::const_grouped_local_bucket_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 383 · function

```
boost::unordered::detail::const_grouped_local_bucket_iterator::const_grouped_local_bucket_iterator()
```

AST · строки 383–383

```
383 Инициализирует — : p()
383 Пустое тело функции.
```

<a id="sym-1763493"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::const_grouped_local_bucket_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 384 · function

```
boost::unordered::detail::const_grouped_local_bucket_iterator::const_grouped_local_bucket_iterator(grouped_local_bucket_iterator<Node> it)
```

AST · строки 384–388

```
386 Инициализирует — : p(it.p)
387 Пустое тело функции.
```

<a id="sym-1763494"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 390 · function

```
reference boost::unordered::detail::const_grouped_local_bucket_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает dereference()
```

<a id="sym-1763495"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 392 · function

```
pointer boost::unordered::detail::const_grouped_local_bucket_iterator::operator ->() const
```

AST · строки 392–395

```
394 Возвращает std::addressof(dereference())
```

<a id="sym-1763496"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 397 · function

```
const_grouped_local_bucket_iterator & boost::unordered::detail::const_grouped_local_bucket_iterator::operator ++()
```

Границы Ctags · строки 397–401

```
399 Вызывает increment()
400 Возвращает *this
```

<a id="sym-1763497"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 403 · function

```
const_grouped_local_bucket_iterator boost::unordered::detail::const_grouped_local_bucket_iterator::operator ++(int)
```

AST · строки 403–408

```
405 Объявляет — const_grouped_local_bucket_iterator old = *this;
406 Вызывает increment()
407 Возвращает old
```

<a id="sym-1763498"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 410 · function

```
bool boost::unordered::detail::const_grouped_local_bucket_iterator::operator ==(const_grouped_local_bucket_iterator const & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–414

```
413 Возвращает equal(other)
```

<a id="sym-1763499"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 416 · function

```
bool boost::unordered::detail::const_grouped_local_bucket_iterator::operator !=(const_grouped_local_bucket_iterator const & other) const
```

AST · строки 416–420

```
419 Возвращает !equal(other)
```

<a id="sym-1763500"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::const_grouped_local_bucket_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 426 · function

```
boost::unordered::detail::const_grouped_local_bucket_iterator::const_grouped_local_bucket_iterator(node_pointer p_)
```

AST · строки 426–426

```
426 Инициализирует — : p(p_)
426 Пустое тело функции.
```

<a id="sym-1763501"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 428 · function

```
value_type & boost::unordered::detail::const_grouped_local_bucket_iterator::dereference() const
```

Возвращает результат p->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 428–428

```
428 Возвращает p->value()
```

<a id="sym-1763502"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 430 · function

```
bool boost::unordered::detail::const_grouped_local_bucket_iterator::equal(const const_grouped_local_bucket_iterator & x) const
```

Результат определяет оператор == для левого операнда p и правого операнда x.p.

AST · строки 430–433

```
432 Возвращает p == x.p
```

<a id="sym-1763503"></a>

## boost::unordered::detail::const_grouped_local_bucket_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 435 · function

```
void boost::unordered::detail::const_grouped_local_bucket_iterator::increment()
```

Выполняет присваивание p из p->next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 435–435

```
435 Записывает в p значение p->next
```

<a id="sym-1763504"></a>

## boost::unordered::detail::span::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 442 · function

```
T * boost::unordered::detail::span::begin() const
```

AST · строки 442–442

```
442 Возвращает data
```

<a id="sym-1763505"></a>

## boost::unordered::detail::span::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 443 · function

```
T * boost::unordered::detail::span::end() const
```

AST · строки 443–443

```
443 Возвращает data + size
```

<a id="sym-1763506"></a>

## boost::unordered::detail::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 448 · function

```
boost::unordered::detail::span::span(T * data_,std::size_t size_)
```

AST · строки 448–448

```
448 Инициализирует — : data(data_), size(size_)
448 Пустое тело функции.
```

<a id="sym-1763507"></a>

## boost::unordered::detail::grouped_bucket_array::bucket_count_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 505 · function

```
std::size_t boost::unordered::detail::grouped_bucket_array::bucket_count_for(std::size_t num_buckets)
```

AST · строки 505–511

```
507 Если (num_buckets == 0)
508   Возвращает 0
510 Возвращает size_policy::size(size_policy::size_index(num_buckets))
```

<a id="sym-1763508"></a>

## boost::unordered::detail::grouped_bucket_array::grouped_bucket_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 513 · function

```
boost::unordered::detail::grouped_bucket_array::grouped_bucket_array()
```

AST · строки 513–518

```
514 Инициализирует — : empty_value<node_allocator_type>( empty_init_t(), node_allocator_type()), size_index_(0), size_(0), buckets(), groups()
517 Пустое тело функции.
```

<a id="sym-1763509"></a>

## boost::unordered::detail::grouped_bucket_array::grouped_bucket_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 520 · function

```
boost::unordered::detail::grouped_bucket_array::grouped_bucket_array(size_type n,const Allocator & al)
```

AST с фрагментами · строки 520–568

```
521 Инициализирует — : empty_value<node_allocator_type>( empty_init_t(), node_allocator_type(al)), size_index_(0), size_(0), buckets(), groups()
525 Если (n == 0)
526   Завершает вызов без значения
529 Записывает в size_index_ значение size_policy::size_index(n)
530 Записывает в size_ значение size_policy::size(size_index_)
532 Объявляет — bucket_allocator_type bucket_alloc = this->get_bucket_allocator();
533 Объявляет — group_allocator_type group_alloc = this->get_group_allocator();
535 Объявляет — size_type const num_buckets = buckets_len();
536 Объявляет — size_type const num_groups = groups_len();
538 Записывает в buckets значение boost::allocator_allocate(bucket_alloc, num_buckets)
539 Операция — BOOST_TRY { groups = boost::allocator_allocate(group_alloc, num_groups)
543 Объявляет — bucket_type* pb = boost::to_address(buckets);
544 Цикл — for (size_type i = 0; i < num_buckets; ++i)
545   Операция — new (pb + i) bucket_type()
548 Объявляет — group* pg = boost::to_address(groups);
549 Цикл — for (size_type i = 0; i < num_groups; ++i)
550   Операция — new (pg + i) group()
```

<a id="sym-1763510"></a>

## boost::unordered::detail::grouped_bucket_array::~grouped_bucket_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 570 · function

```
boost::unordered::detail::grouped_bucket_array::~grouped_bucket_array()
```

Передаёт управление this->deallocate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 570–570

```
570 Вызывает this->deallocate()
```

<a id="sym-1763511"></a>

## boost::unordered::detail::grouped_bucket_array::grouped_bucket_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 572 · prototype

```
boost::unordered::detail::grouped_bucket_array::grouped_bucket_array(grouped_bucket_array const &)
```

Явное объявление · строки 572–572

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1763512"></a>

## boost::unordered::detail::grouped_bucket_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 573 · prototype

```
grouped_bucket_array & boost::unordered::detail::grouped_bucket_array::operator =(grouped_bucket_array const &)
```

Явное объявление · строки 573–573

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1763513"></a>

## boost::unordered::detail::grouped_bucket_array::grouped_bucket_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 575 · function

```
boost::unordered::detail::grouped_bucket_array::grouped_bucket_array(grouped_bucket_array && other)
```

AST · строки 575–587

```
576 Инициализирует — : empty_value<node_allocator_type>( empty_init_t(), other.get_node_allocator()), size_index_(other.size_index_), size_(other.size_), buckets(other.buckets), groups(other.groups)
583 Записывает в other.size_ значение 0
584 Записывает в other.size_index_ значение 0
585 Записывает в other.buckets значение bucket_pointer()
586 Записывает в other.groups значение group_pointer()
```

<a id="sym-1763514"></a>

## boost::unordered::detail::grouped_bucket_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 589 · function

```
grouped_bucket_array & boost::unordered::detail::grouped_bucket_array::operator =(grouped_bucket_array && other)
```

Границы Ctags · строки 589–611

```
591 Вызывает BOOST_ASSERT( this->get_node_allocator() == other.get_node_allocator())
594 Если (this == std::addressof(other))
595   Возвращает *this
598 Вызывает this->deallocate()
599 Записывает в size_index_ значение other.size_index_
600 Записывает в size_ значение other.size_
602 Записывает в buckets значение other.buckets
603 Записывает в groups значение other.groups
605 Записывает в other.size_index_ значение 0
606 Записывает в other.size_ значение 0
607 Записывает в other.buckets значение bucket_pointer()
608 Записывает в other.groups значение group_pointer()
610 Возвращает *this
```

<a id="sym-1763515"></a>

## boost::unordered::detail::grouped_bucket_array::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 618 · function

```
void boost::unordered::detail::grouped_bucket_array::deallocate()
```

AST · строки 618–649

```
620 Если (buckets)
621   Объявляет — size_type const num_buckets = buckets_len();
622   Объявляет — bucket_type* pb = boost::to_address(buckets);
623   Операция — (void)pb
625   Цикл — for (size_type i = 0; i < num_buckets; ++i)
626     Вызывает (pb + i)->~bucket_type()
629   Объявляет — bucket_allocator_type bucket_alloc = this->get_bucket_allocator();
630   Вызывает boost::allocator_deallocate(bucket_alloc, buckets, num_buckets)
632   Записывает в buckets значение bucket_pointer()
635 Если (groups)
636   Объявляет — size_type const num_groups = groups_len();
637   Объявляет — group* pg = boost::to_address(groups);
638   Операция — (void)pg
640   Цикл — for (size_type i = 0; i < num_groups; ++i)
641     Вызывает (pg + i)->~group()
644   Объявляет — group_allocator_type group_alloc = this->get_group_allocator();
645   Вызывает boost::allocator_deallocate(group_alloc, groups, num_groups)
647   Записывает в groups значение group_pointer()
```

<a id="sym-1763516"></a>

## boost::unordered::detail::grouped_bucket_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 655 · function

```
void boost::unordered::detail::grouped_bucket_array::swap(grouped_bucket_array & other)
```

AST · строки 655–663

```
657 Вызывает std::swap(size_index_, other.size_index_)
658 Вызывает std::swap(size_, other.size_)
659 Вызывает std::swap(buckets, other.buckets)
660 Вызывает std::swap(groups, other.groups)
662 Вызывает swap_allocator_if_pocs(other)
```

<a id="sym-1763517"></a>

## boost::unordered::detail::grouped_bucket_array::get_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 665 · function

```
node_allocator_type const & boost::unordered::detail::grouped_bucket_array::get_node_allocator() const
```

Границы Ctags · строки 665–668

```
667 Возвращает empty_value<node_allocator_type>::get()
```

<a id="sym-1763518"></a>

## boost::unordered::detail::grouped_bucket_array::get_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 670 · function

```
node_allocator_type & boost::unordered::detail::grouped_bucket_array::get_node_allocator()
```

Границы Ctags · строки 670–673

```
672 Возвращает empty_value<node_allocator_type>::get()
```

<a id="sym-1763519"></a>

## boost::unordered::detail::grouped_bucket_array::get_bucket_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 675 · function

```
bucket_allocator_type boost::unordered::detail::grouped_bucket_array::get_bucket_allocator() const
```

AST · строки 675–678

```
677 Возвращает bucket_allocator_type(this->get_node_allocator())
```

<a id="sym-1763520"></a>

## boost::unordered::detail::grouped_bucket_array::get_group_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 680 · function

```
group_allocator_type boost::unordered::detail::grouped_bucket_array::get_group_allocator() const
```

AST · строки 680–683

```
682 Возвращает group_allocator_type(this->get_node_allocator())
```

<a id="sym-1763521"></a>

## boost::unordered::detail::grouped_bucket_array::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 685 · function

```
Allocator boost::unordered::detail::grouped_bucket_array::get_allocator() const
```

AST · строки 685–688

```
687 Возвращает Allocator(this->get_node_allocator())
```

<a id="sym-1763522"></a>

## boost::unordered::detail::grouped_bucket_array::buckets_len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 690 · function

```
size_type boost::unordered::detail::grouped_bucket_array::buckets_len() const
```

AST · строки 690–690

```
690 Возвращает size_ + 1
```

<a id="sym-1763523"></a>

## boost::unordered::detail::grouped_bucket_array::groups_len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 692 · function

```
size_type boost::unordered::detail::grouped_bucket_array::groups_len() const
```

AST · строки 692–692

```
692 Возвращает size_ / group::N + 1
```

<a id="sym-1763524"></a>

## boost::unordered::detail::grouped_bucket_array::reset_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 694 · function

```
void boost::unordered::detail::grouped_bucket_array::reset_allocator(Allocator const & allocator_)
```

AST · строки 694–697

```
696 Записывает в this->get_node_allocator() значение node_allocator_type(allocator_)
```

<a id="sym-1763525"></a>

## boost::unordered::detail::grouped_bucket_array::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 699 · function

```
size_type boost::unordered::detail::grouped_bucket_array::bucket_count() const
```

AST · строки 699–699

```
699 Возвращает size_
```

<a id="sym-1763526"></a>

## boost::unordered::detail::grouped_bucket_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 701 · function

```
iterator boost::unordered::detail::grouped_bucket_array::begin() const
```

AST · строки 701–701

```
701 Возвращает size_ == 0 ? end() : ++at(size_)
```

<a id="sym-1763527"></a>

## boost::unordered::detail::grouped_bucket_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 703 · function

```
iterator boost::unordered::detail::grouped_bucket_array::end() const
```

AST · строки 703–711

```
707 Объявляет — iterator pbg;
708 Записывает в pbg.p значение buckets + static_cast<difference_type>(this->buckets_len() - 1)
710 Возвращает pbg
```

<a id="sym-1763528"></a>

## boost::unordered::detail::grouped_bucket_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 713 · function

```
local_iterator boost::unordered::detail::grouped_bucket_array::begin(size_type n) const
```

AST · строки 713–721

```
715 Если (size_ == 0)
716   Возвращает this->end(n)
719 Возвращает local_iterator( (buckets + static_cast<difference_type>(n))->next)
```

<a id="sym-1763529"></a>

## boost::unordered::detail::grouped_bucket_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 723 · function

```
local_iterator boost::unordered::detail::grouped_bucket_array::end(size_type) const
```

Возвращает результат local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–723

```
723 Возвращает local_iterator()
```

<a id="sym-1763530"></a>

## boost::unordered::detail::grouped_bucket_array::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 725 · function

```
size_type boost::unordered::detail::grouped_bucket_array::capacity() const
```

AST · строки 725–725

```
725 Возвращает size_
```

<a id="sym-1763531"></a>

## boost::unordered::detail::grouped_bucket_array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 727 · function

```
iterator boost::unordered::detail::grouped_bucket_array::at(size_type n) const
```

AST · строки 727–739

```
729 Если (size_ > 0)
730   Объявляет — std::size_t const N = group::N;
732   Объявляет — iterator pbg(buckets + static_cast<difference_type>(n), groups + static_cast<difference_type>(n / N));
735   Возвращает pbg
736 Иначе
737   Возвращает this->end()
```

<a id="sym-1763532"></a>

## boost::unordered::detail::grouped_bucket_array::raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 741 · function

```
span<Bucket> boost::unordered::detail::grouped_bucket_array::raw()
```

AST · строки 741–745

```
743 Вызывает BOOST_ASSERT(size_ == 0 || size_ < this->buckets_len())
744 Возвращает span<Bucket>(boost::to_address(buckets), size_)
```

<a id="sym-1763533"></a>

## boost::unordered::detail::grouped_bucket_array::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 747 · function

```
size_type boost::unordered::detail::grouped_bucket_array::position(std::size_t hash) const
```

Возвращает результат size_policy::position с аргументами hash, size_index_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает size_policy::position(hash, size_index_)
```

<a id="sym-1763534"></a>

## boost::unordered::detail::grouped_bucket_array::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 752 · function

```
void boost::unordered::detail::grouped_bucket_array::clear()
```

AST · строки 752–757

```
754 Вызывает this->deallocate()
755 Записывает в size_index_ значение 0
756 Записывает в size_ значение 0
```

<a id="sym-1763535"></a>

## boost::unordered::detail::grouped_bucket_array::append_bucket_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 759 · function

```
void boost::unordered::detail::grouped_bucket_array::append_bucket_group(iterator itb)
```

AST · строки 759–787

```
761 Объявляет — std::size_t const N = group::N;
763 Объявляет — bool const is_empty_bucket = (!itb->next);
764 Если (is_empty_bucket)
765   Объявляет — bucket_pointer pb = itb.p;
766   Объявляет — group_pointer pbg = itb.pbg;
768   Объявляет — std::size_t n = static_cast<std::size_t>(boost::to_address(pb) - &buckets[0]);
771   Объявляет — bool const is_empty_group = (!pbg->bitmask);
772   Если (is_empty_group)
773     Объявляет — size_type const num_groups = this->groups_len();
774     Объявляет — group_pointer last_group = groups + static_cast<difference_type>(num_groups - 1);
777     Записывает в pbg->buckets значение buckets + static_cast<difference_type>(N * (n / N))
779     Записывает в pbg->next значение last_group->next
780     Записывает в pbg->next->prev значение pbg
781     Записывает в pbg->prev значение last_group
782     Записывает в pbg->prev->next значение pbg
785   Обновляет pbg->bitmask операцией |= с set_bit(n % N)
```

<a id="sym-1763536"></a>

## boost::unordered::detail::grouped_bucket_array::insert_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 789 · function

```
void boost::unordered::detail::grouped_bucket_array::insert_node(iterator itb,node_pointer p)
```

AST · строки 789–795

```
791 Вызывает this->append_bucket_group(itb)
793 Записывает в p->next значение itb->next
794 Записывает в itb->next значение p
```

<a id="sym-1763537"></a>

## boost::unordered::detail::grouped_bucket_array::insert_node_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 797 · function

```
void boost::unordered::detail::grouped_bucket_array::insert_node_hint(iterator itb,node_pointer p,node_pointer hint)
```

AST · строки 797–809

```
800 Вызывает this->append_bucket_group(itb)
802 Если (hint)
803   Записывает в p->next значение hint->next
804   Записывает в hint->next значение p
805 Иначе
806   Записывает в p->next значение itb->next
807   Записывает в itb->next значение p
```

<a id="sym-1763538"></a>

## boost::unordered::detail::grouped_bucket_array::extract_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 811 · function

```
void boost::unordered::detail::grouped_bucket_array::extract_node(iterator itb,node_pointer p)
```

AST · строки 811–819

```
813 Объявляет — node_pointer* pp = std::addressof(itb->next);
814 Цикл с условием — while ((*pp) != p)
815   Записывает в pp значение std::addressof((*pp)->next)
816 Записывает в *pp значение p->next
817 Если (!itb->next)
818   Вызывает unlink_bucket(itb)
```

<a id="sym-1763539"></a>

## boost::unordered::detail::grouped_bucket_array::extract_node_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 821 · function

```
void boost::unordered::detail::grouped_bucket_array::extract_node_after(iterator itb,node_pointer * pp)
```

AST · строки 821–826

```
823 Записывает в *pp значение (*pp)->next
824 Если (!itb->next)
825   Вызывает unlink_bucket(itb)
```

<a id="sym-1763540"></a>

## boost::unordered::detail::grouped_bucket_array::unlink_empty_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 828 · function

```
void boost::unordered::detail::grouped_bucket_array::unlink_empty_buckets()
```

AST · строки 828–856

```
830 Объявляет — std::size_t const N = group::N;
832 Объявляет — group_pointer pbg = groups, last = groups + static_cast<difference_type>( this->groups_len() - 1);
836 Цикл — for (; pbg != last; ++pbg)
837   Если (!pbg->buckets)
838     Переходит к следующей итерации — continue;
841   Цикл — for (std::size_t n = 0; n < N; ++n)
842     Объявляет — bucket_pointer bs = pbg->buckets;
843     Объявляет — bucket_type& b = bs[static_cast<std::ptrdiff_t>(n)];
844     Если (!b.next)
845       Обновляет pbg->bitmask операцией &= с reset_bit(n)
847   Если (!pbg->bitmask && pbg->next)
848     Вызывает unlink_group(pbg)
852 Цикл — for (std::size_t n = 0; n < size_ % N; ++n)
853   Если (!pbg->buckets[static_cast<std::ptrdiff_t>(n)].next)
854     Обновляет pbg->bitmask операцией &= с reset_bit(n)
```

<a id="sym-1763541"></a>

## boost::unordered::detail::grouped_bucket_array::unlink_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 858 · function

```
void boost::unordered::detail::grouped_bucket_array::unlink_bucket(iterator itb)
```

AST · строки 858–865

```
860 Объявляет — typename iterator::bucket_pointer p = itb.p;
861 Объявляет — typename iterator::bucket_group_pointer pbg = itb.pbg;
862 Если (!(pbg->bitmask &= reset_bit(static_cast<std::size_t>(p - pbg->buckets))))
864   Вызывает unlink_group(pbg)
```

<a id="sym-1763542"></a>

## boost::unordered::detail::grouped_bucket_array::unlink_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 868 · function

```
void boost::unordered::detail::grouped_bucket_array::unlink_group(group_pointer pbg)
```

AST · строки 868–873

```
870 Записывает в pbg->next->prev значение pbg->prev
871 Записывает в pbg->prev->next значение pbg->next
872 Записывает в pbg->prev значение pbg->next = group_pointer()
```

<a id="sym-1763543"></a>

## boost::unordered::detail::grouped_bucket_array::swap_allocator_if_pocs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 875 · function

```
void boost::unordered::detail::grouped_bucket_array::swap_allocator_if_pocs(grouped_bucket_array & other)
```

AST · строки 875–882

```
877 Операция — using allocator_pocs = typename boost::allocator_propagate_on_container_swap< allocator_type>::type;
880 Вызывает swap_allocator_if_pocs( other, std::integral_constant<bool, allocator_pocs::value>())
```

<a id="sym-1763544"></a>

## boost::unordered::detail::grouped_bucket_array::swap_allocator_if_pocs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 884 · function

```
void boost::unordered::detail::grouped_bucket_array::swap_allocator_if_pocs(grouped_bucket_array & other,std::true_type)
```

AST · строки 884–889

```
887 Вызывает boost::core::invoke_swap( get_node_allocator(), other.get_node_allocator())
```

<a id="sym-1763545"></a>

## boost::unordered::detail::grouped_bucket_array::swap_allocator_if_pocs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/fca.hpp, строка 891 · function

```
void boost::unordered::detail::grouped_bucket_array::swap_allocator_if_pocs(grouped_bucket_array &,std::false_type)
```

AST · строки 891–894

```
893 Пустое тело функции.
```

<a id="sym-1763546"></a>

## boost::unordered::detail::foa::cache_aligned_array::cache_aligned_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 83 · function

```
boost::unordered::detail::foa::cache_aligned_array::cache_aligned_array()
```

AST · строки 83–83

```
83 Цикл — for(std::size_t n=0;n<N;)
83   Операция — ::new (data(n++)) T()
```

<a id="sym-1763547"></a>

## boost::unordered::detail::foa::cache_aligned_array::~cache_aligned_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 84 · function

```
boost::unordered::detail::foa::cache_aligned_array::~cache_aligned_array()
```

AST · строки 84–84

```
84 Цикл — for(auto n=N;n>0;)
84   Вызывает data(n--)->~T()
```

<a id="sym-1763548"></a>

## boost::unordered::detail::foa::cache_aligned_array::cache_aligned_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 85 · prototype

```
boost::unordered::detail::foa::cache_aligned_array::cache_aligned_array(const cache_aligned_array &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1763549"></a>

## boost::unordered::detail::foa::cache_aligned_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 86 · prototype

```
cache_aligned_array & boost::unordered::detail::foa::cache_aligned_array::operator =(const cache_aligned_array &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1763550"></a>

## boost::unordered::detail::foa::cache_aligned_array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 88 · function

```
T & boost::unordered::detail::foa::cache_aligned_array::operator [](std::size_t pos)
```

Границы Ctags · строки 88–88

```
88 Возвращает *data(pos)
```

<a id="sym-1763551"></a>

## boost::unordered::detail::foa::cache_aligned_array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 96 · function

```
T * boost::unordered::detail::foa::cache_aligned_array::data(std::size_t pos)
```

AST · строки 96–102

```
98 Возвращает reinterpret_cast<T*>( (reinterpret_cast<uintptr_t>(&buf)+cacheline_size-1)/ cacheline_size*cacheline_size +pos*element_offset)
```

<a id="sym-1763552"></a>

## boost::unordered::detail::foa::multimutex::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 111 · function

```
std::size_t boost::unordered::detail::foa::multimutex::size() const
```

AST · строки 111–111

```
111 Возвращает N
```

<a id="sym-1763553"></a>

## boost::unordered::detail::foa::multimutex::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 113 · function

```
Mutex & boost::unordered::detail::foa::multimutex::operator [](std::size_t pos)
```

Границы Ctags · строки 113–117

```
115 Вызывает BOOST_ASSERT(pos<N)
116 Возвращает mutexes[pos]
```

<a id="sym-1763554"></a>

## boost::unordered::detail::foa::multimutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 119 · function

```
void boost::unordered::detail::foa::multimutex::lock()
```

AST · строки 119–119

```
119 Цикл — for(std::size_t n=0;n<N;)
119   Вызывает mutexes[n++].lock()
```

<a id="sym-1763555"></a>

## boost::unordered::detail::foa::multimutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 120 · function

```
void boost::unordered::detail::foa::multimutex::unlock()
```

AST · строки 120–120

```
120 Цикл — for(auto n=N;n>0;)
120   Вызывает mutexes[--n].unlock()
```

<a id="sym-1763556"></a>

## boost::unordered::detail::foa::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 132 · function

```
boost::unordered::detail::foa::shared_lock::shared_lock(Mutex & m_)
```

AST · строки 132–132

```
132 Инициализирует — :m(m_)
132 Вызывает m.lock_shared()
```

<a id="sym-1763557"></a>

## boost::unordered::detail::foa::shared_lock::~shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 133 · function

```
boost::unordered::detail::foa::shared_lock::~shared_lock()
```

AST · строки 133–133

```
133 Если (owns)
133   Вызывает m.unlock_shared()
```

<a id="sym-1763558"></a>

## boost::unordered::detail::foa::shared_lock::shared_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 136 · prototype

```
boost::unordered::detail::foa::shared_lock::shared_lock(const shared_lock &)
```

Комментарий исходника

```
not used but VS in pre-C++17 mode needs to see it for RVO
```

<a id="sym-1763559"></a>

## boost::unordered::detail::foa::shared_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 138 · function

```
void boost::unordered::detail::foa::shared_lock::lock()
```

AST · строки 138–138

```
138 Вызывает BOOST_ASSERT(!owns)
138 Вызывает m.lock_shared()
138 Записывает в owns значение true
```

<a id="sym-1763560"></a>

## boost::unordered::detail::foa::shared_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 139 · function

```
void boost::unordered::detail::foa::shared_lock::unlock()
```

AST · строки 139–139

```
139 Вызывает BOOST_ASSERT(owns)
139 Вызывает m.unlock_shared()
139 Записывает в owns значение false
```

<a id="sym-1763561"></a>

## boost::unordered::detail::foa::lock_guard::lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 154 · function

```
boost::unordered::detail::foa::lock_guard::lock_guard(Mutex & m_)
```

AST · строки 154–154

```
154 Инициализирует — :m(m_)
154 Вызывает m.lock()
```

<a id="sym-1763562"></a>

## boost::unordered::detail::foa::lock_guard::~lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 155 · function

```
boost::unordered::detail::foa::lock_guard::~lock_guard()
```

Передаёт управление m.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает m.unlock()
```

<a id="sym-1763563"></a>

## boost::unordered::detail::foa::lock_guard::lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 158 · prototype

```
boost::unordered::detail::foa::lock_guard::lock_guard(const lock_guard &)
```

Комментарий исходника

```
not used but VS in pre-C++17 mode needs to see it for RVO
```

<a id="sym-1763564"></a>

## boost::unordered::detail::foa::scoped_bilock::scoped_bilock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 170 · function

```
boost::unordered::detail::foa::scoped_bilock::scoped_bilock(Mutex & m1,Mutex & m2)
```

AST · строки 170–183

```
172 Объявляет — bool mutex_lt=std::less<Mutex*>{}(&m1,&m2);
174 Записывает в pm1 значение mutex_lt?&m1:&m2
175 Вызывает pm1->lock()
176 Если (&m1==&m2)
177   Записывает в pm2 значение nullptr
179 Иначе
180   Записывает в pm2 значение mutex_lt?&m2:&m1
181   Вызывает pm2->lock()
```

<a id="sym-1763565"></a>

## boost::unordered::detail::foa::scoped_bilock::scoped_bilock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 186 · prototype

```
boost::unordered::detail::foa::scoped_bilock::scoped_bilock(const scoped_bilock &)
```

Комментарий исходника

```
not used but VS in pre-C++17 mode needs to see it for RVO
```

<a id="sym-1763566"></a>

## boost::unordered::detail::foa::scoped_bilock::~scoped_bilock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 188 · function

```
boost::unordered::detail::foa::scoped_bilock::~scoped_bilock()
```

AST · строки 188–192

```
190 Если (pm2)
190   Вызывает pm2->unlock()
191 Вызывает pm1->unlock()
```

<a id="sym-1763567"></a>

## boost::unordered::detail::foa::atomic_integral::operator Integral

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 203 · function

```
boost::unordered::detail::foa::atomic_integral::operator Integral() const
```

Возвращает результат n.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–203

```
203 Возвращает n.load(std::memory_order_relaxed)
```

<a id="sym-1763568"></a>

## boost::unordered::detail::foa::atomic_integral::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 204 · function

```
void boost::unordered::detail::foa::atomic_integral::operator =(Integral m)
```

Передаёт управление n.store с аргументами m,std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 204–204

```
204 Вызывает n.store(m,std::memory_order_relaxed)
```

<a id="sym-1763569"></a>

## boost::unordered::detail::foa::atomic_integral::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 205 · function

```
void boost::unordered::detail::foa::atomic_integral::operator |=(Integral m)
```

Передаёт управление n.fetch_or с аргументами m,std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает n.fetch_or(m,std::memory_order_relaxed)
```

<a id="sym-1763570"></a>

## boost::unordered::detail::foa::atomic_integral::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 206 · function

```
void boost::unordered::detail::foa::atomic_integral::operator &=(Integral m)
```

Передаёт управление n.fetch_and с аргументами m,std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает n.fetch_and(m,std::memory_order_relaxed)
```

<a id="sym-1763571"></a>

## boost::unordered::detail::foa::atomic_integral::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 208 · function

```
atomic_integral & boost::unordered::detail::foa::atomic_integral::operator =(atomic_integral const & rhs)
```

Границы Ctags · строки 208–211

```
209 Вызывает n.store(rhs.n.load(std::memory_order_relaxed),std::memory_order_relaxed)
210 Возвращает *this
```

<a id="sym-1763572"></a>

## boost::unordered::detail::foa::group_access::shared_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 228 · function

```
shared_lock_guard boost::unordered::detail::foa::group_access::shared_access()
```

AST · строки 228–228

```
228 Возвращает shared_lock_guard{m}
```

<a id="sym-1763573"></a>

## boost::unordered::detail::foa::group_access::exclusive_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 229 · function

```
exclusive_lock_guard boost::unordered::detail::foa::group_access::exclusive_access()
```

AST · строки 229–229

```
229 Возвращает exclusive_lock_guard{m}
```

<a id="sym-1763574"></a>

## boost::unordered::detail::foa::group_access::insert_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 230 · function

```
insert_counter_type & boost::unordered::detail::foa::group_access::insert_counter()
```

Границы Ctags · строки 230–230

```
230 Возвращает cnt
```

<a id="sym-1763575"></a>

## boost::unordered::detail::foa::dummy_group_accesses

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 238 · function

```
group_access * boost::unordered::detail::foa::dummy_group_accesses()
```

AST · строки 238–249

```
246 Объявляет — static group_access accesses[Size];
248 Возвращает accesses
```

<a id="sym-1763576"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::concurrent_table_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 264 · function

```
boost::unordered::detail::foa::concurrent_table_arrays::concurrent_table_arrays(const super & arrays,group_access_pointer pga)
```

AST · строки 264–265

```
264 Инициализирует — : super{arrays},group_accesses_{pga}
265 Пустое тело функции.
```

<a id="sym-1763577"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::group_accesses

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 267 · function

```
group_access * boost::unordered::detail::foa::concurrent_table_arrays::group_accesses() const
```

Возвращает результат boost::to_address с аргументами group_accesses_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–269

```
268 Возвращает boost::to_address(group_accesses_)
```

<a id="sym-1763578"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::new_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 271 · function

```
concurrent_table_arrays boost::unordered::detail::foa::concurrent_table_arrays::new_(allocator_type al,std::size_t n)
```

AST с фрагментами · строки 271–282

```
273 Объявляет — super x{super::new_(al,n)};
274 Операция — BOOST_TRY{ return new_group_access(group_access_allocator_type(al),x)
```

<a id="sym-1763579"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::set_group_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 284 · function

```
void boost::unordered::detail::foa::concurrent_table_arrays::set_group_access(group_access_allocator_type al,concurrent_table_arrays & arrays)
```

Передаёт управление set_group_access с аргументами  al,arrays,std::is_same<group_access*,group_access_pointer>{}. Сам вызов записан как отдельная инструкция.

AST · строки 284–289

```
287 Вызывает set_group_access( al,arrays,std::is_same<group_access*,group_access_pointer>{})
```

<a id="sym-1763580"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::set_group_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 291 · function

```
void boost::unordered::detail::foa::concurrent_table_arrays::set_group_access(group_access_allocator_type al,concurrent_table_arrays & arrays,std::false_type)
```

AST · строки 291–302

```
296 Записывает в arrays.group_accesses_ значение boost::allocator_allocate(al,arrays.groups_size_mask+1)
299 Цикл — for(std::size_t i=0;i<arrays.groups_size_mask+1;++i)
300   Операция — ::new (arrays.group_accesses()+i) group_access()
```

<a id="sym-1763581"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::set_group_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 304 · function

```
void boost::unordered::detail::foa::concurrent_table_arrays::set_group_access(group_access_allocator_type al,concurrent_table_arrays & arrays,std::true_type)
```

AST · строки 304–315

```
309 Если (!arrays.elements())
310   Записывает в arrays.group_accesses_ значение dummy_group_accesses<SizePolicy::min_size()>()
312 Иначе
313   Вызывает set_group_access(al,arrays,std::false_type{})
```

<a id="sym-1763582"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::new_group_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 317 · function

```
concurrent_table_arrays boost::unordered::detail::foa::concurrent_table_arrays::new_group_access(group_access_allocator_type al,const super & x)
```

AST · строки 317–323

```
320 Объявляет — concurrent_table_arrays arrays{x,nullptr};
321 Вызывает set_group_access(al,arrays)
322 Возвращает arrays
```

<a id="sym-1763583"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::delete_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 325 · function

```
void boost::unordered::detail::foa::concurrent_table_arrays::delete_(allocator_type al,concurrent_table_arrays & arrays)
```

AST · строки 325–329

```
327 Вызывает delete_group_access(group_access_allocator_type(al),arrays)
328 Вызывает super::delete_(al,arrays)
```

<a id="sym-1763584"></a>

## boost::unordered::detail::foa::concurrent_table_arrays::delete_group_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 331 · function

```
void boost::unordered::detail::foa::concurrent_table_arrays::delete_group_access(group_access_allocator_type al,concurrent_table_arrays & arrays)
```

AST · строки 331–338

```
334 Если (arrays.elements())
335   Вызывает boost::allocator_deallocate( al,arrays.group_accesses_,arrays.groups_size_mask+1)
```

<a id="sym-1763585"></a>

## boost::unordered::detail::foa::atomic_size_control::atomic_size_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 348 · function

```
boost::unordered::detail::foa::atomic_size_control::atomic_size_control(std::size_t ml_,std::size_t size_)
```

AST · строки 348–349

```
348 Инициализирует — : pad0_{},ml{ml_},pad1_{},size{size_}
349 Пустое тело функции.
```

<a id="sym-1763586"></a>

## boost::unordered::detail::foa::atomic_size_control::atomic_size_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 350 · function

```
boost::unordered::detail::foa::atomic_size_control::atomic_size_control(const atomic_size_control & x)
```

AST · строки 350–351

```
350 Инициализирует — : pad0_{},ml{x.ml.load()},pad1_{},size{x.size.load()}
351 Пустое тело функции.
```

<a id="sym-1763587"></a>

## boost::unordered::detail::foa::swap_atomic_size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 364 · function

```
void boost::unordered::detail::foa::swap_atomic_size_t(std::atomic<std::size_t> & x,std::atomic<std::size_t> & y)
```

AST · строки 364–369

```
366 Объявляет — std::size_t tmp=x;
367 Записывает в x значение static_cast<std::size_t>(y)
368 Записывает в y значение tmp
```

<a id="sym-1763588"></a>

## boost::unordered::detail::foa::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 371 · function

```
void boost::unordered::detail::foa::swap(atomic_size_control & x,atomic_size_control & y)
```

AST · строки 371–375

```
373 Вызывает swap_atomic_size_t(x.ml,y.ml)
374 Вызывает swap_atomic_size_t(x.size,y.size)
```

<a id="sym-1763589"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 485 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(std::size_t n=default_bucket_count,const Hash & h_=Hash (),const Pred & pred_=Pred (),const Allocator & al_=Allocator ())
```

AST · строки 485–489

```
487 Инициализирует — : super{n,h_,pred_,al_}
489 Пустое тело функции.
```

<a id="sym-1763590"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 491 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(const concurrent_table & x)
```

AST · строки 491–492

```
491 Инициализирует — : concurrent_table(x,x.exclusive_access())
492 Пустое тело функции.
```

<a id="sym-1763591"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 493 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(concurrent_table && x)
```

AST · строки 493–494

```
493 Инициализирует — : concurrent_table(std::move(x),x.exclusive_access())
494 Пустое тело функции.
```

<a id="sym-1763592"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 495 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(const concurrent_table & x,const Allocator & al_)
```

AST · строки 495–496

```
495 Инициализирует — : concurrent_table(x,al_,x.exclusive_access())
496 Пустое тело функции.
```

<a id="sym-1763593"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 497 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(concurrent_table && x,const Allocator & al_)
```

AST · строки 497–498

```
497 Инициализирует — : concurrent_table(std::move(x),al_,x.exclusive_access())
498 Пустое тело функции.
```

<a id="sym-1763594"></a>

## boost::unordered::detail::foa::concurrent_table::__anon20d023680102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 506 · function

```
boost::unordered::detail::foa::concurrent_table::__anon20d023680102
```

Лямбда AST с фрагментами · строки 506–511

```
506 Захват лямбды — [&x]
506 Возвращает arrays_type::new_group_access( x.al(),typename arrays_type::super{ x.arrays.groups_size_index,x.arrays.groups_size_mask, to_pointer<typename arrays_type::group_type_pointer>( reinterpret_cast<group_type*>(x.arrays.groups())), x.arrays.elements_})
```

<a id="sym-1763595"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 501 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(compatible_nonconcurrent_table && x,arrays_holder<ArraysType,Allocator> && ah)
```

AST · строки 501–518

```
503 Инициализирует — : super{ std::move(x.h()),std::move(x.pred()),std::move(x.al()), [&x]{return arrays_type::new_group_access( x.al(),typename arrays_type::super{ x.arrays.groups_size_index,x.arrays.groups_size_mask, to_pointer<typename arrays_type::group_type_pointer>( reinterpret_cast<group_type*>(x.arrays.groups())), x.arrays.elements_});}, size_ctrl_type{x.size_ctrl.ml,x.size_ctrl.size}}
514 Записывает в x.arrays значение ah.release()
515 Записывает в x.size_ctrl.ml значение x.initial_max_load()
516 Записывает в x.size_ctrl.size значение 0
517 Вызывает BOOST_UNORDERED_SWAP_STATS(this->cstats,x.cstats)
```

<a id="sym-1763596"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 520 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(compatible_nonconcurrent_table && x)
```

AST · строки 520–522

```
520 Инициализирует — : concurrent_table(std::move(x),x.make_empty_arrays())
522 Пустое тело функции.
```

<a id="sym-1763597"></a>

## boost::unordered::detail::foa::concurrent_table::~concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 524 · prototype

```
boost::unordered::detail::foa::concurrent_table::~concurrent_table()
```

Явное объявление · строки 524–524

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1763598"></a>

## boost::unordered::detail::foa::concurrent_table::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 526 · function

```
concurrent_table & boost::unordered::detail::foa::concurrent_table::operator =(const concurrent_table & x)
```

Границы Ctags · строки 526–531

```
528 Объявляет — auto lck=exclusive_access(*this,x);
529 Вызывает super::operator=(x)
530 Возвращает *this
```

<a id="sym-1763599"></a>

## boost::unordered::detail::foa::concurrent_table::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 533 · function

```
concurrent_table & boost::unordered::detail::foa::concurrent_table::operator =(concurrent_table && x)
```

Границы Ctags · строки 533–539

```
536 Объявляет — auto lck=exclusive_access(*this,x);
537 Вызывает super::operator=(std::move(x))
538 Возвращает *this
```

<a id="sym-1763600"></a>

## boost::unordered::detail::foa::concurrent_table::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 541 · function

```
concurrent_table & boost::unordered::detail::foa::concurrent_table::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 541–549

```
542 Объявляет — auto lck=exclusive_access();
543 Вызывает super::clear()
544 Вызывает super::noshrink_reserve(il.size())
545 Перебор — for (auto const& v : il)
546   Вызывает this->unprotected_emplace(v)
548 Возвращает *this
```

<a id="sym-1763601"></a>

## boost::unordered::detail::foa::concurrent_table::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 551 · function

```
allocator_type boost::unordered::detail::foa::concurrent_table::get_allocator() const
```

AST · строки 551–555

```
553 Объявляет — auto lck=shared_access();
554 Возвращает super::get_allocator()
```

<a id="sym-1763602"></a>

## boost::unordered::detail::foa::concurrent_table::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 558 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::visit(const Key & x,F && f)
```

Границы Ctags · строки 558–561

```
560 Возвращает visit_impl(group_exclusive{},x,std::forward<F>(f))
```

<a id="sym-1763603"></a>

## boost::unordered::detail::foa::concurrent_table::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 564 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::visit(const Key & x,F && f) const
```

Границы Ctags · строки 564–567

```
566 Возвращает visit_impl(group_shared{},x,std::forward<F>(f))
```

<a id="sym-1763604"></a>

## boost::unordered::detail::foa::concurrent_table::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 570 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::cvisit(const Key & x,F && f) const
```

Границы Ctags · строки 570–573

```
572 Возвращает visit(x,std::forward<F>(f))
```

<a id="sym-1763605"></a>

## boost::unordered::detail::foa::concurrent_table::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 577 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::visit(FwdIterator first,FwdIterator last,F && f)
```

AST · строки 577–580

```
579 Возвращает bulk_visit_impl(group_exclusive{},first,last,std::forward<F>(f))
```

<a id="sym-1763606"></a>

## boost::unordered::detail::foa::concurrent_table::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 584 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::visit(FwdIterator first,FwdIterator last,F && f) const
```

AST · строки 584–587

```
586 Возвращает bulk_visit_impl(group_shared{},first,last,std::forward<F>(f))
```

<a id="sym-1763607"></a>

## boost::unordered::detail::foa::concurrent_table::cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 591 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::cvisit(FwdIterator first,FwdIterator last,F && f) const
```

AST · строки 591–594

```
593 Возвращает visit(first,last,std::forward<F>(f))
```

<a id="sym-1763608"></a>

## boost::unordered::detail::foa::concurrent_table::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 596 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::visit_all(F && f)
```

AST · строки 596–599

```
598 Возвращает visit_all_impl(group_exclusive{},std::forward<F>(f))
```

<a id="sym-1763609"></a>

## boost::unordered::detail::foa::concurrent_table::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 601 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::visit_all(F && f) const
```

AST · строки 601–604

```
603 Возвращает visit_all_impl(group_shared{},std::forward<F>(f))
```

<a id="sym-1763610"></a>

## boost::unordered::detail::foa::concurrent_table::cvisit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 606 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::cvisit_all(F && f) const
```

AST · строки 606–609

```
608 Возвращает visit_all(std::forward<F>(f))
```

<a id="sym-1763611"></a>

## boost::unordered::detail::foa::concurrent_table::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 613 · function

```
void boost::unordered::detail::foa::concurrent_table::visit_all(ExecutionPolicy && policy,F && f)
```

AST · строки 613–618

```
615 Вызывает visit_all_impl( group_exclusive{}, std::forward<ExecutionPolicy>(policy),std::forward<F>(f))
```

<a id="sym-1763612"></a>

## boost::unordered::detail::foa::concurrent_table::visit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 621 · function

```
void boost::unordered::detail::foa::concurrent_table::visit_all(ExecutionPolicy && policy,F && f) const
```

AST · строки 621–626

```
623 Вызывает visit_all_impl( group_shared{}, std::forward<ExecutionPolicy>(policy),std::forward<F>(f))
```

<a id="sym-1763613"></a>

## boost::unordered::detail::foa::concurrent_table::cvisit_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 629 · function

```
void boost::unordered::detail::foa::concurrent_table::cvisit_all(ExecutionPolicy && policy,F && f) const
```

AST · строки 629–632

```
631 Вызывает visit_all(std::forward<ExecutionPolicy>(policy),std::forward<F>(f))
```

<a id="sym-1763614"></a>

## boost::unordered::detail::foa::concurrent_table::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 635 · function

```
bool boost::unordered::detail::foa::concurrent_table::visit_while(F && f)
```

AST · строки 635–638

```
637 Возвращает visit_while_impl(group_exclusive{},std::forward<F>(f))
```

<a id="sym-1763615"></a>

## boost::unordered::detail::foa::concurrent_table::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 640 · function

```
bool boost::unordered::detail::foa::concurrent_table::visit_while(F && f) const
```

AST · строки 640–643

```
642 Возвращает visit_while_impl(group_shared{},std::forward<F>(f))
```

<a id="sym-1763616"></a>

## boost::unordered::detail::foa::concurrent_table::cvisit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 645 · function

```
bool boost::unordered::detail::foa::concurrent_table::cvisit_while(F && f) const
```

AST · строки 645–648

```
647 Возвращает visit_while(std::forward<F>(f))
```

<a id="sym-1763617"></a>

## boost::unordered::detail::foa::concurrent_table::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 652 · function

```
bool boost::unordered::detail::foa::concurrent_table::visit_while(ExecutionPolicy && policy,F && f)
```

AST · строки 652–657

```
654 Возвращает visit_while_impl( group_exclusive{}, std::forward<ExecutionPolicy>(policy),std::forward<F>(f))
```

<a id="sym-1763618"></a>

## boost::unordered::detail::foa::concurrent_table::visit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 660 · function

```
bool boost::unordered::detail::foa::concurrent_table::visit_while(ExecutionPolicy && policy,F && f) const
```

AST · строки 660–665

```
662 Возвращает visit_while_impl( group_shared{}, std::forward<ExecutionPolicy>(policy),std::forward<F>(f))
```

<a id="sym-1763619"></a>

## boost::unordered::detail::foa::concurrent_table::cvisit_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 668 · function

```
bool boost::unordered::detail::foa::concurrent_table::cvisit_while(ExecutionPolicy && policy,F && f) const
```

AST · строки 668–672

```
670 Возвращает visit_while( std::forward<ExecutionPolicy>(policy),std::forward<F>(f))
```

<a id="sym-1763620"></a>

## boost::unordered::detail::foa::concurrent_table::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 675 · function

```
bool boost::unordered::detail::foa::concurrent_table::empty() const
```

AST · строки 675–675

```
675 Возвращает size()==0
```

<a id="sym-1763621"></a>

## boost::unordered::detail::foa::concurrent_table::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 677 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::size() const
```

AST · строки 677–681

```
679 Объявляет — auto lck=shared_access();
680 Возвращает unprotected_size()
```

<a id="sym-1763622"></a>

## boost::unordered::detail::foa::concurrent_table::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 686 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace(Args &&...args)
```

AST · строки 686–689

```
688 Возвращает construct_and_emplace(std::forward<Args>(args)...)
```

<a id="sym-1763623"></a>

## boost::unordered::detail::foa::concurrent_table::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 693 · function

```
std::enable_if<detail::is_similar_to_any<Value,value_type,init_type>::value,bool>::type boost::unordered::detail::foa::concurrent_table::emplace(Value && x)
```

AST · строки 693–697

```
696 Возвращает emplace_impl(std::forward<Value>(x))
```

<a id="sym-1763624"></a>

## boost::unordered::detail::foa::concurrent_table::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 701 · function

```
std::enable_if<is_emplace_kv_able<concurrent_table,K>::value,bool>::type boost::unordered::detail::foa::concurrent_table::emplace(K && k,V && v)
```

AST · строки 701–709

```
705 Объявляет — alloc_cted_or_fwded_key_type<type_policy, Allocator, K&&> x( this->al(), std::forward<K>(k));
707 Возвращает emplace_impl( try_emplace_args_t{}, x.move_or_fwd(), std::forward<V>(v))
```

<a id="sym-1763625"></a>

## boost::unordered::detail::foa::concurrent_table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 712 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert(const init_type & x)
```

Возвращает результат emplace_impl с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–712

```
712 Возвращает emplace_impl(x)
```

<a id="sym-1763626"></a>

## boost::unordered::detail::foa::concurrent_table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 715 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert(init_type && x)
```

AST · строки 715–715

```
715 Возвращает emplace_impl(std::move(x))
```

<a id="sym-1763627"></a>

## boost::unordered::detail::foa::concurrent_table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 721 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert(const value_type & x)
```

Возвращает результат emplace_impl с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–721

```
721 Возвращает emplace_impl(x)
```

<a id="sym-1763628"></a>

## boost::unordered::detail::foa::concurrent_table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 725 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert(value_type && x)
```

AST · строки 725–725

```
725 Возвращает emplace_impl(std::move(x))
```

<a id="sym-1763629"></a>

## boost::unordered::detail::foa::concurrent_table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 733 · function

```
BOOST_FORCEINLINE typename std::enable_if<!std::is_same<T,value_type>::value,bool>::type boost::unordered::detail::foa::concurrent_table::insert(element_type && x)
```

AST · строки 733–733

```
733 Возвращает emplace_impl(std::move(x))
```

<a id="sym-1763630"></a>

## boost::unordered::detail::foa::concurrent_table::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 736 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::try_emplace(Key && x,Args &&...args)
```

AST · строки 736–740

```
738 Возвращает emplace_impl( try_emplace_args_t{},std::forward<Key>(x),std::forward<Args>(args)...)
```

<a id="sym-1763631"></a>

## boost::unordered::detail::foa::concurrent_table::try_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 743 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::try_emplace_or_visit(Key && x,Args &&...args)
```

AST · строки 743–748

```
745 Возвращает emplace_or_visit_flast( group_exclusive{}, try_emplace_args_t{},std::forward<Key>(x),std::forward<Args>(args)...)
```

<a id="sym-1763632"></a>

## boost::unordered::detail::foa::concurrent_table::try_emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 751 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::try_emplace_or_cvisit(Key && x,Args &&...args)
```

AST · строки 751–756

```
753 Возвращает emplace_or_visit_flast( group_shared{}, try_emplace_args_t{},std::forward<Key>(x),std::forward<Args>(args)...)
```

<a id="sym-1763633"></a>

## boost::unordered::detail::foa::concurrent_table::try_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 759 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::try_emplace_and_visit(Key && x,Args &&...args)
```

AST · строки 759–764

```
761 Возвращает emplace_and_visit_flast( group_exclusive{}, try_emplace_args_t{},std::forward<Key>(x),std::forward<Args>(args)...)
```

<a id="sym-1763634"></a>

## boost::unordered::detail::foa::concurrent_table::try_emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 767 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::try_emplace_and_cvisit(Key && x,Args &&...args)
```

AST · строки 767–772

```
769 Возвращает emplace_and_visit_flast( group_shared{}, try_emplace_args_t{},std::forward<Key>(x),std::forward<Args>(args)...)
```

<a id="sym-1763635"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 775 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_or_visit(Args &&...args)
```

AST · строки 775–779

```
777 Возвращает construct_and_emplace_or_visit_flast( group_exclusive{},std::forward<Args>(args)...)
```

<a id="sym-1763636"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 782 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_or_cvisit(Args &&...args)
```

AST · строки 782–786

```
784 Возвращает construct_and_emplace_or_visit_flast( group_shared{},std::forward<Args>(args)...)
```

<a id="sym-1763637"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 789 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_and_visit(Args &&...args)
```

AST · строки 789–793

```
791 Возвращает construct_and_emplace_and_visit_flast( group_exclusive{},std::forward<Args>(args)...)
```

<a id="sym-1763638"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 796 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_and_cvisit(Args &&...args)
```

AST · строки 796–800

```
798 Возвращает construct_and_emplace_and_visit_flast( group_shared{},std::forward<Args>(args)...)
```

<a id="sym-1763639"></a>

## boost::unordered::detail::foa::concurrent_table::insert_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 803 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert_or_visit(Value && x,F && f)
```

AST · строки 803–807

```
805 Возвращает insert_and_visit( std::forward<Value>(x),[](const value_type&){},std::forward<F>(f))
```

<a id="sym-1763640"></a>

## boost::unordered::detail::foa::concurrent_table::insert_or_visit::__anon20d023680202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 806 · function

```
boost::unordered::detail::foa::concurrent_table::insert_or_visit::__anon20d023680202(const value_type&)
```

Лямбда AST · строки 806–806

```
806 Захват лямбды — []
806 Пустое тело функции.
```

<a id="sym-1763641"></a>

## boost::unordered::detail::foa::concurrent_table::insert_or_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 810 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert_or_cvisit(Value && x,F && f)
```

AST · строки 810–814

```
812 Возвращает insert_and_cvisit( std::forward<Value>(x),[](const value_type&){},std::forward<F>(f))
```

<a id="sym-1763642"></a>

## boost::unordered::detail::foa::concurrent_table::insert_or_cvisit::__anon20d023680302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 813 · function

```
boost::unordered::detail::foa::concurrent_table::insert_or_cvisit::__anon20d023680302(const value_type&)
```

Лямбда AST · строки 813–813

```
813 Захват лямбды — []
813 Пустое тело функции.
```

<a id="sym-1763643"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 817 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert_and_visit(const init_type & x,F1 && f1,F2 && f2)
```

AST · строки 817–821

```
819 Возвращает emplace_and_visit_impl( group_exclusive{},std::forward<F1>(f1),std::forward<F2>(f2),x)
```

<a id="sym-1763644"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 824 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert_and_cvisit(const init_type & x,F1 && f1,F2 && f2)
```

AST · строки 824–828

```
826 Возвращает emplace_and_visit_impl( group_shared{},std::forward<F1>(f1),std::forward<F2>(f2),x)
```

<a id="sym-1763645"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 831 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert_and_visit(init_type && x,F1 && f1,F2 && f2)
```

AST · строки 831–836

```
833 Возвращает emplace_and_visit_impl( group_exclusive{},std::forward<F1>(f1),std::forward<F2>(f2), std::move(x))
```

<a id="sym-1763646"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 839 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::insert_and_cvisit(init_type && x,F1 && f1,F2 && f2)
```

AST · строки 839–843

```
841 Возвращает emplace_and_visit_impl( group_shared{},std::forward<F1>(f1),std::forward<F2>(f2),std::move(x))
```

<a id="sym-1763647"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 848 · function

```
enable_if_is_value_type<Value,bool> boost::unordered::detail::foa::concurrent_table::insert_and_visit(const Value & x,F1 && f1,F2 && f2)
```

AST · строки 848–853

```
851 Возвращает emplace_and_visit_impl( group_exclusive{},std::forward<F1>(f1),std::forward<F2>(f2),x)
```

<a id="sym-1763648"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 856 · function

```
enable_if_is_value_type<Value,bool> boost::unordered::detail::foa::concurrent_table::insert_and_cvisit(const Value & x,F1 && f1,F2 && f2)
```

AST · строки 856–861

```
859 Возвращает emplace_and_visit_impl( group_shared{},std::forward<F1>(f1),std::forward<F2>(f2),x)
```

<a id="sym-1763649"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 864 · function

```
enable_if_is_value_type<Value,bool> boost::unordered::detail::foa::concurrent_table::insert_and_visit(Value && x,F1 && f1,F2 && f2)
```

AST · строки 864–870

```
867 Возвращает emplace_and_visit_impl( group_exclusive{},std::forward<F1>(f1),std::forward<F2>(f2), std::move(x))
```

<a id="sym-1763650"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 873 · function

```
enable_if_is_value_type<Value,bool> boost::unordered::detail::foa::concurrent_table::insert_and_cvisit(Value && x,F1 && f1,F2 && f2)
```

AST · строки 873–878

```
876 Возвращает emplace_and_visit_impl( group_shared{},std::forward<F1>(f1),std::forward<F2>(f2),std::move(x))
```

<a id="sym-1763651"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 886 · function

```
BOOST_FORCEINLINE typename std::enable_if<!std::is_same<T,value_type>::value,bool>::type boost::unordered::detail::foa::concurrent_table::insert_and_visit(element_type && x,F1 && f1,F2 && f2)
```

AST · строки 886–891

```
888 Возвращает emplace_and_visit_impl( group_exclusive{},std::forward<F1>(f1),std::forward<F2>(f2), std::move(x))
```

<a id="sym-1763652"></a>

## boost::unordered::detail::foa::concurrent_table::insert_and_cvisit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 899 · function

```
BOOST_FORCEINLINE typename std::enable_if<!std::is_same<T,value_type>::value,bool>::type boost::unordered::detail::foa::concurrent_table::insert_and_cvisit(element_type && x,F1 && f1,F2 && f2)
```

AST · строки 899–903

```
901 Возвращает emplace_and_visit_impl( group_shared{},std::forward<F1>(f1),std::forward<F2>(f2),std::move(x))
```

<a id="sym-1763653"></a>

## boost::unordered::detail::foa::concurrent_table::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 906 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::erase(const Key & x)
```

Границы Ctags · строки 906–909

```
908 Возвращает erase_if(x,[](const value_type&){return true;})
```

<a id="sym-1763654"></a>

## boost::unordered::detail::foa::concurrent_table::erase::__anon20d023680402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 908 · function

```
boost::unordered::detail::foa::concurrent_table::erase::__anon20d023680402(const value_type&)
```

Лямбда AST · строки 908–908

```
908 Захват лямбды — []
908 Возвращает true
```

<a id="sym-1763655"></a>

## boost::unordered::detail::foa::concurrent_table::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 912 · function

```
std::enable_if<!is_execution_policy<Key>::value,std::size_t>::type boost::unordered::detail::foa::concurrent_table::erase_if(const Key & x,F && f)
```

AST · строки 912–928

```
915 Объявляет — auto lck=shared_access();
916 Объявляет — auto hash=this->hash_for(x);
917 Объявляет — std::size_t res=0;
918 Вызывает unprotected_internal_visit( group_exclusive{},x,this->position_for(hash),hash, [&,this](group_type* pg,unsigned int n,element_type* p) { if(f(cast_for(group_exclusive{},type_policy::value_from(*p)))){ super::erase(pg,n,p); res=1; } })
927 Возвращает res
```

<a id="sym-1763656"></a>

## boost::unordered::detail::foa::concurrent_table::erase_if::__anon20d023680502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 921 · function

```
boost::unordered::detail::foa::concurrent_table::erase_if::__anon20d023680502(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 921–926

```
920 Захват лямбды — [&,this]
922 Если (f(cast_for(group_exclusive{},type_policy::value_from(*p))))
923   Вызывает super::erase(pg,n,p)
924   Записывает в res значение 1
```

<a id="sym-1763657"></a>

## boost::unordered::detail::foa::concurrent_table::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 931 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::erase_if(F && f)
```

AST · строки 931–944

```
933 Объявляет — auto lck=shared_access();
934 Объявляет — std::size_t res=0;
935 Вызывает for_all_elements( group_exclusive{}, [&,this](group_type* pg,unsigned int n,element_type* p){ if(f(cast_for(group_exclusive{},type_policy::value_from(*p)))){ super::erase(pg,n,p); ++res; } })
943 Возвращает res
```

<a id="sym-1763658"></a>

## boost::unordered::detail::foa::concurrent_table::erase_if::__anon20d023680602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 937 · function

```
boost::unordered::detail::foa::concurrent_table::erase_if::__anon20d023680602(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 937–942

```
937 Захват лямбды — [&,this]
938 Если (f(cast_for(group_exclusive{},type_policy::value_from(*p))))
939   Вызывает super::erase(pg,n,p)
940   Операция — ++res
```

<a id="sym-1763659"></a>

## boost::unordered::detail::foa::concurrent_table::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 948 · function

```
std::enable_if<is_execution_policy<ExecutionPolicy>::value,void>::type boost::unordered::detail::foa::concurrent_table::erase_if(ExecutionPolicy && policy,F && f)
```

AST · строки 948–959

```
951 Объявляет — auto lck=shared_access();
952 Вызывает for_all_elements( group_exclusive{},std::forward<ExecutionPolicy>(policy), [&,this](group_type* pg,unsigned int n,element_type* p){ if(f(cast_for(group_exclusive{},type_policy::value_from(*p)))){ super::erase(pg,n,p); } })
```

<a id="sym-1763660"></a>

## boost::unordered::detail::foa::concurrent_table::erase_if::__anon20d023680702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 954 · function

```
boost::unordered::detail::foa::concurrent_table::erase_if::__anon20d023680702(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 954–958

```
954 Захват лямбды — [&,this]
955 Если (f(cast_for(group_exclusive{},type_policy::value_from(*p))))
956   Вызывает super::erase(pg,n,p)
```

<a id="sym-1763661"></a>

## boost::unordered::detail::foa::concurrent_table::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 962 · function

```
void boost::unordered::detail::foa::concurrent_table::swap(concurrent_table & x)
```

AST · строки 962–967

```
965 Объявляет — auto lck=exclusive_access(*this,x);
966 Вызывает super::swap(x)
```

<a id="sym-1763662"></a>

## boost::unordered::detail::foa::concurrent_table::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 969 · function

```
void boost::unordered::detail::foa::concurrent_table::clear()
```

AST · строки 969–973

```
971 Объявляет — auto lck=exclusive_access();
972 Вызывает super::clear()
```

<a id="sym-1763663"></a>

## boost::unordered::detail::foa::concurrent_table::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 976 · function

```
BOOST_FORCEINLINE void boost::unordered::detail::foa::concurrent_table::extract(const Key & x,Extractor && ext)
```

AST · строки 976–980

```
978 Вызывает extract_if( x,[](const value_type&){return true;},std::forward<Extractor>(ext))
```

<a id="sym-1763664"></a>

## boost::unordered::detail::foa::concurrent_table::extract::__anon20d023680802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 979 · function

```
boost::unordered::detail::foa::concurrent_table::extract::__anon20d023680802(const value_type&)
```

Лямбда AST · строки 979–979

```
979 Захват лямбды — []
979 Возвращает true
```

<a id="sym-1763665"></a>

## boost::unordered::detail::foa::concurrent_table::extract_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 983 · function

```
BOOST_FORCEINLINE void boost::unordered::detail::foa::concurrent_table::extract_if(const Key & x,F && f,Extractor && ext)
```

AST · строки 983–996

```
985 Объявляет — auto lck=shared_access();
986 Объявляет — auto hash=this->hash_for(x);
987 Вызывает unprotected_internal_visit( group_exclusive{},x,this->position_for(hash),hash, [&,this](group_type* pg,unsigned int n,element_type* p) { if(f(cast_for(group_exclusive{},type_policy::value_from(*p)))){ ext(std::move(*p),this->al()); super::erase(pg,n,p); } })
```

<a id="sym-1763666"></a>

## boost::unordered::detail::foa::concurrent_table::extract_if::__anon20d023680902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 990 · function

```
boost::unordered::detail::foa::concurrent_table::extract_if::__anon20d023680902(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 990–995

```
989 Захват лямбды — [&,this]
991 Если (f(cast_for(group_exclusive{},type_policy::value_from(*p))))
992   Вызывает ext(std::move(*p),this->al())
993   Вызывает super::erase(pg,n,p)
```

<a id="sym-1763667"></a>

## boost::unordered::detail::foa::concurrent_table::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1000 · function

```
size_type boost::unordered::detail::foa::concurrent_table::merge(concurrent_table<TypePolicy,Hash2,Pred2,Allocator> & x)
```

AST · строки 1000–1016

```
1002 Операция — using merge_table_type=concurrent_table<TypePolicy,Hash2,Pred2,Allocator>;
1003 Операция — using super2=typename merge_table_type::super;
1006 Вызывает boost::ignore_unused<super2>()
1008 Объявляет — auto lck=exclusive_access(*this,x);
1009 Объявляет — size_type s=super::size();
1010 Вызывает x.super2::for_all_elements( /* super2::for_all_elements -> unprotected */ [&,this](group_type* pg,unsigned int n,element_type* p){ typename merge_table_type::erase_on_exit e{x,pg,n,p}; if(!unprotected_emplace(type_policy::move(*p)))e.rollback(); })
1015 Возвращает size_type{super::size()-s}
```

<a id="sym-1763668"></a>

## boost::unordered::detail::foa::concurrent_table::merge::__anon20d023680a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1011 · function

```
boost::unordered::detail::foa::concurrent_table::merge::__anon20d023680a02(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 1011–1014

```
1011 Захват лямбды — [&,this]
1012 Объявляет — typename merge_table_type::erase_on_exit e{x,pg,n,p};
1013 Если (!unprotected_emplace(type_policy::move(*p)))
1013   Вызывает e.rollback()
```

<a id="sym-1763669"></a>

## boost::unordered::detail::foa::concurrent_table::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1019 · function

```
void boost::unordered::detail::foa::concurrent_table::merge(concurrent_table<TypePolicy,Hash2,Pred2,Allocator> && x)
```

Передаёт управление merge с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 1019–1019

```
1019 Вызывает merge(x)
```

<a id="sym-1763670"></a>

## boost::unordered::detail::foa::concurrent_table::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1021 · function

```
hasher boost::unordered::detail::foa::concurrent_table::hash_function() const
```

AST · строки 1021–1025

```
1023 Объявляет — auto lck=shared_access();
1024 Возвращает super::hash_function()
```

<a id="sym-1763671"></a>

## boost::unordered::detail::foa::concurrent_table::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1027 · function

```
key_equal boost::unordered::detail::foa::concurrent_table::key_eq() const
```

AST · строки 1027–1031

```
1029 Объявляет — auto lck=shared_access();
1030 Возвращает super::key_eq()
```

<a id="sym-1763672"></a>

## boost::unordered::detail::foa::concurrent_table::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1034 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::count(Key && x) const
```

Границы Ctags · строки 1034–1037

```
1036 Возвращает (std::size_t)contains(std::forward<Key>(x))
```

<a id="sym-1763673"></a>

## boost::unordered::detail::foa::concurrent_table::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1040 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::contains(Key && x) const
```

AST · строки 1040–1043

```
1042 Возвращает visit(std::forward<Key>(x),[](const value_type&){})!=0
```

<a id="sym-1763674"></a>

## boost::unordered::detail::foa::concurrent_table::contains::__anon20d023680b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1042 · function

```
boost::unordered::detail::foa::concurrent_table::contains::__anon20d023680b02(const value_type&)
```

Лямбда AST · строки 1042–1042

```
1042 Захват лямбды — []
1042 Пустое тело функции.
```

<a id="sym-1763675"></a>

## boost::unordered::detail::foa::concurrent_table::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1045 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::capacity() const
```

AST · строки 1045–1049

```
1047 Объявляет — auto lck=shared_access();
1048 Возвращает super::capacity()
```

<a id="sym-1763676"></a>

## boost::unordered::detail::foa::concurrent_table::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1051 · function

```
float boost::unordered::detail::foa::concurrent_table::load_factor() const
```

AST · строки 1051–1057

```
1053 Объявляет — auto lck=shared_access();
1054 Если (super::capacity()==0)
1054   Возвращает 0
1055 Иначе
1055   Возвращает float(unprotected_size())/ float(super::capacity())
```

<a id="sym-1763677"></a>

## boost::unordered::detail::foa::concurrent_table::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1061 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::max_load() const
```

AST · строки 1061–1065

```
1063 Объявляет — auto lck=shared_access();
1064 Возвращает super::max_load()
```

<a id="sym-1763678"></a>

## boost::unordered::detail::foa::concurrent_table::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1067 · function

```
void boost::unordered::detail::foa::concurrent_table::rehash(std::size_t n)
```

AST · строки 1067–1071

```
1069 Объявляет — auto lck=exclusive_access();
1070 Вызывает super::rehash(n)
```

<a id="sym-1763679"></a>

## boost::unordered::detail::foa::concurrent_table::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1073 · function

```
void boost::unordered::detail::foa::concurrent_table::reserve(std::size_t n)
```

AST · строки 1073–1077

```
1075 Объявляет — auto lck=exclusive_access();
1076 Вызывает super::reserve(n)
```

<a id="sym-1763680"></a>

## boost::unordered::detail::foa::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1087 · function

```
std::size_t boost::unordered::detail::foa::erase_if(concurrent_table & x,Predicate && pr)
```

Границы Ctags · строки 1087–1090

```
1089 Возвращает x.erase_if(std::forward<Predicate>(pr))
```

<a id="sym-1763681"></a>

## boost::unordered::detail::foa::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1092 · function

```
bool boost::unordered::detail::foa::operator ==(const concurrent_table & x,const concurrent_table & y)
```

AST · строки 1092–1096

```
1094 Объявляет — auto lck=exclusive_access(x,y);
1095 Возвращает static_cast<const super&>(x)==static_cast<const super&>(y)
```

<a id="sym-1763682"></a>

## boost::unordered::detail::foa::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1098 · function

```
bool boost::unordered::detail::foa::operator !=(const concurrent_table & x,const concurrent_table & y)
```

AST · строки 1098–1101

```
1100 Возвращает !(x==y)
```

<a id="sym-1763683"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1116 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(const concurrent_table & x,exclusive_lock_guard)
```

AST · строки 1116–1117

```
1116 Инициализирует — : super{x}
1117 Пустое тело функции.
```

<a id="sym-1763684"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1118 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(concurrent_table && x,exclusive_lock_guard)
```

AST · строки 1118–1119

```
1118 Инициализирует — : super{std::move(x)}
1119 Пустое тело функции.
```

<a id="sym-1763685"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1120 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(const concurrent_table & x,const Allocator & al_,exclusive_lock_guard)
```

AST · строки 1120–1122

```
1121 Инициализирует — : super{x,al_}
1122 Пустое тело функции.
```

<a id="sym-1763686"></a>

## boost::unordered::detail::foa::concurrent_table::concurrent_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1123 · function

```
boost::unordered::detail::foa::concurrent_table::concurrent_table(concurrent_table && x,const Allocator & al_,exclusive_lock_guard)
```

AST · строки 1123–1125

```
1124 Инициализирует — : super{std::move(x),al_}
1125 Пустое тело функции.
```

<a id="sym-1763687"></a>

## boost::unordered::detail::foa::concurrent_table::shared_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1127 · function

```
shared_lock_guard boost::unordered::detail::foa::concurrent_table::shared_access() const
```

AST · строки 1127–1132

```
1129 Объявляет — thread_local auto id=(++thread_counter)%mutexes.size();
1131 Возвращает shared_lock_guard{this,mutexes[id]}
```

<a id="sym-1763688"></a>

## boost::unordered::detail::foa::concurrent_table::exclusive_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1134 · function

```
exclusive_lock_guard boost::unordered::detail::foa::concurrent_table::exclusive_access() const
```

AST · строки 1134–1137

```
1136 Возвращает exclusive_lock_guard{this,mutexes}
```

<a id="sym-1763689"></a>

## boost::unordered::detail::foa::concurrent_table::exclusive_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1139 · function

```
exclusive_bilock_guard boost::unordered::detail::foa::concurrent_table::exclusive_access(const concurrent_table & x,const concurrent_table & y)
```

AST · строки 1139–1143

```
1142 Возвращает {&x,&y,x.mutexes,y.mutexes}
```

<a id="sym-1763690"></a>

## boost::unordered::detail::foa::concurrent_table::exclusive_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1146 · function

```
exclusive_bilock_guard boost::unordered::detail::foa::concurrent_table::exclusive_access(const concurrent_table & x,const concurrent_table<TypePolicy,Hash2,Pred2,Allocator> & y)
```

AST · строки 1146–1151

```
1150 Возвращает {&x,&y,x.mutexes,y.mutexes}
```

<a id="sym-1763691"></a>

## boost::unordered::detail::foa::concurrent_table::access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1158 · function

```
group_shared_lock_guard boost::unordered::detail::foa::concurrent_table::access(group_shared,std::size_t pos) const
```

AST · строки 1158–1161

```
1160 Возвращает this->arrays.group_accesses()[pos].shared_access()
```

<a id="sym-1763692"></a>

## boost::unordered::detail::foa::concurrent_table::access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1163 · function

```
group_exclusive_lock_guard boost::unordered::detail::foa::concurrent_table::access(group_exclusive,std::size_t pos) const
```

AST · строки 1163–1167

```
1166 Возвращает this->arrays.group_accesses()[pos].exclusive_access()
```

<a id="sym-1763693"></a>

## boost::unordered::detail::foa::concurrent_table::insert_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1169 · function

```
group_insert_counter_type & boost::unordered::detail::foa::concurrent_table::insert_counter(std::size_t pos) const
```

Границы Ctags · строки 1169–1172

```
1171 Возвращает this->arrays.group_accesses()[pos].insert_counter()
```

<a id="sym-1763694"></a>

## boost::unordered::detail::foa::concurrent_table::cast_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1180 · function

```
const value_type & boost::unordered::detail::foa::concurrent_table::cast_for(group_shared,value_type & x)
```

AST · строки 1180–1180

```
1180 Возвращает x
```

<a id="sym-1763695"></a>

## boost::unordered::detail::foa::concurrent_table::cast_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1187 · function

```
std::conditional<std::is_same<key_type,value_type>::value,const value_type &,value_type &>::type boost::unordered::detail::foa::concurrent_table::cast_for(group_exclusive,value_type & x)
```

AST · строки 1187–1187

```
1187 Возвращает x
```

<a id="sym-1763696"></a>

## boost::unordered::detail::foa::concurrent_table::erase_on_exit::erase_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1191 · function

```
boost::unordered::detail::foa::concurrent_table::erase_on_exit::erase_on_exit(concurrent_table & x_,group_type * pg_,unsigned int pos_,element_type * p_)
```

AST · строки 1191–1194

```
1193 Инициализирует — : x(x_),pg(pg_),pos(pos_),p(p_)
1194 Пустое тело функции.
```

<a id="sym-1763697"></a>

## boost::unordered::detail::foa::concurrent_table::erase_on_exit::~erase_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1195 · function

```
boost::unordered::detail::foa::concurrent_table::erase_on_exit::~erase_on_exit()
```

AST · строки 1195–1195

```
1195 Если (!rollback_)
1195   Вызывает x.super::erase(pg,pos,p)
```

<a id="sym-1763698"></a>

## boost::unordered::detail::foa::concurrent_table::erase_on_exit::rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1197 · function

```
void boost::unordered::detail::foa::concurrent_table::erase_on_exit::rollback()
```

Выполняет присваивание rollback_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1197–1197

```
1197 Записывает в rollback_ значение true
```

<a id="sym-1763699"></a>

## boost::unordered::detail::foa::concurrent_table::visit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1207 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::visit_impl(GroupAccessMode access_mode,const Key & x,F && f) const
```

Границы Ctags · строки 1207–1214

```
1210 Объявляет — auto lck=shared_access();
1211 Объявляет — auto hash=this->hash_for(x);
1212 Возвращает unprotected_visit( access_mode,x,this->position_for(hash),hash,std::forward<F>(f))
```

<a id="sym-1763700"></a>

## boost::unordered::detail::foa::concurrent_table::bulk_visit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1218 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::bulk_visit_impl(GroupAccessMode access_mode,FwdIterator first,FwdIterator last,F && f) const
```

AST · строки 1218–1234

```
1221 Объявляет — auto lck=shared_access();
1222 Объявляет — std::size_t res=0;
1223 Объявляет — auto n=static_cast<std::size_t>(std::distance(first,last));
1224 Цикл с условием — while(n)
1225   Объявляет — auto m=n<2*bulk_visit_size?n:bulk_visit_size;
1226   Обновляет res операцией += с unprotected_bulk_visit(access_mode,first,m,std::forward<F>(f))
1227   Обновляет n операцией -= с m
1228   Вызывает std::advance( first, static_cast< typename std::iterator_traits<FwdIterator>::difference_type>(m))
1233 Возвращает res
```

<a id="sym-1763701"></a>

## boost::unordered::detail::foa::concurrent_table::visit_all_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1237 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::visit_all_impl(GroupAccessMode access_mode,F && f) const
```

AST · строки 1237–1246

```
1239 Объявляет — auto lck=shared_access();
1240 Объявляет — std::size_t res=0;
1241 Вызывает for_all_elements(access_mode,[&](element_type* p){ f(cast_for(access_mode,type_policy::value_from(*p))); ++res; })
1245 Возвращает res
```

<a id="sym-1763702"></a>

## boost::unordered::detail::foa::concurrent_table::visit_all_impl::__anon20d023680c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1241 · function

```
boost::unordered::detail::foa::concurrent_table::visit_all_impl::__anon20d023680c02(element_type* p)
```

Лямбда AST · строки 1241–1244

```
1241 Захват лямбды — [&]
1242 Вызывает f(cast_for(access_mode,type_policy::value_from(*p)))
1243 Операция — ++res
```

<a id="sym-1763703"></a>

## boost::unordered::detail::foa::concurrent_table::visit_all_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1250 · function

```
void boost::unordered::detail::foa::concurrent_table::visit_all_impl(GroupAccessMode access_mode,ExecutionPolicy && policy,F && f) const
```

AST · строки 1250–1259

```
1253 Объявляет — auto lck=shared_access();
1254 Вызывает for_all_elements( access_mode,std::forward<ExecutionPolicy>(policy), [&](element_type* p){ f(cast_for(access_mode,type_policy::value_from(*p))); })
```

<a id="sym-1763704"></a>

## boost::unordered::detail::foa::concurrent_table::visit_all_impl::__anon20d023680d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1256 · function

```
boost::unordered::detail::foa::concurrent_table::visit_all_impl::__anon20d023680d02(element_type* p)
```

Лямбда AST · строки 1256–1258

```
1256 Захват лямбды — [&]
1257 Вызывает f(cast_for(access_mode,type_policy::value_from(*p)))
```

<a id="sym-1763705"></a>

## boost::unordered::detail::foa::concurrent_table::visit_while_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1263 · function

```
bool boost::unordered::detail::foa::concurrent_table::visit_while_impl(GroupAccessMode access_mode,F && f) const
```

AST · строки 1263–1269

```
1265 Объявляет — auto lck=shared_access();
1266 Возвращает for_all_elements_while(access_mode,[&](element_type* p){ return f(cast_for(access_mode,type_policy::value_from(*p))); })
```

<a id="sym-1763706"></a>

## boost::unordered::detail::foa::concurrent_table::visit_while_impl::__anon20d023680e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1266 · function

```
boost::unordered::detail::foa::concurrent_table::visit_while_impl::__anon20d023680e02(element_type* p)
```

Лямбда AST · строки 1266–1268

```
1266 Захват лямбды — [&]
1267 Возвращает f(cast_for(access_mode,type_policy::value_from(*p)))
```

<a id="sym-1763707"></a>

## boost::unordered::detail::foa::concurrent_table::visit_while_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1273 · function

```
bool boost::unordered::detail::foa::concurrent_table::visit_while_impl(GroupAccessMode access_mode,ExecutionPolicy && policy,F && f) const
```

AST · строки 1273–1282

```
1276 Объявляет — auto lck=shared_access();
1277 Возвращает for_all_elements_while( access_mode,std::forward<ExecutionPolicy>(policy), [&](element_type* p){ return f(cast_for(access_mode,type_policy::value_from(*p))); })
```

<a id="sym-1763708"></a>

## boost::unordered::detail::foa::concurrent_table::visit_while_impl::__anon20d023680f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1279 · function

```
boost::unordered::detail::foa::concurrent_table::visit_while_impl::__anon20d023680f02(element_type* p)
```

Лямбда AST · строки 1279–1281

```
1279 Захват лямбды — [&]
1280 Возвращает f(cast_for(access_mode,type_policy::value_from(*p)))
```

<a id="sym-1763709"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1286 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::unprotected_visit(GroupAccessMode access_mode,const Key & x,std::size_t pos0,std::size_t hash,F && f) const
```

Границы Ctags · строки 1286–1294

```
1290 Возвращает unprotected_internal_visit( access_mode,x,pos0,hash, [&](group_type*,unsigned int,element_type* p) {f(cast_for(access_mode,type_policy::value_from(*p)));})
```

<a id="sym-1763710"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_visit::__anon20d023681002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1293 · function

```
boost::unordered::detail::foa::concurrent_table::unprotected_visit::__anon20d023681002(group_type*,unsigned int,element_type* p)
```

Лямбда AST · строки 1293–1293

```
1292 Захват лямбды — [&]
1293 Вызывает f(cast_for(access_mode,type_policy::value_from(*p)))
```

<a id="sym-1763711"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1303 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::unprotected_internal_visit(GroupAccessMode access_mode,const Key & x,std::size_t pos0,std::size_t hash,F && f) const
```

Границы Ctags · строки 1303–1341

```
1307 Вызывает BOOST_UNORDERED_STATS_COUNTER(num_cmps)
1308 Объявляет — prober pb(pos0);
1309 Тело цикла — do
1310   Объявляет — auto pos=pb.get();
1311   Объявляет — auto pg=this->arrays.groups()+pos;
1312   Объявляет — auto mask=pg->match(hash);
1313   Если (mask)
1314     Объявляет — auto p=this->arrays.elements()+pos*N;
1315     Вызывает BOOST_UNORDERED_PREFETCH_ELEMENTS(p,N)
1316     Объявляет — auto lck=access(access_mode,pos);
1317     Тело цикла — do
1318       Объявляет — auto n=unchecked_countr_zero(mask);
1319       Если (BOOST_LIKELY(pg->is_occupied(n)))
1320         Вызывает BOOST_UNORDERED_INCREMENT_STATS_COUNTER(num_cmps)
1321         Если (BOOST_LIKELY(bool(this->pred()(x,this->key_from(p[n])))))
1322           Вызывает f(pg,n,p+n)
1323           Вызывает BOOST_UNORDERED_ADD_STATS( this->cstats.successful_lookup,(pb.length(),num_cmps))
1325           Возвращает 1
1328       Обновляет mask операцией &= с mask-1
1317     Условие продолжения — (mask)
1331   Если (BOOST_LIKELY(pg->is_not_overflowed(hash)))
1332     Вызывает BOOST_UNORDERED_ADD_STATS( this->cstats.unsuccessful_lookup,(pb.length(),num_cmps))
1334     Возвращает 0
1309 Условие продолжения — (BOOST_LIKELY(pb.next(this->arrays.groups_size_mask)))
1338 Вызывает BOOST_UNORDERED_ADD_STATS( this->cstats.unsuccessful_lookup,(pb.length(),num_cmps))
1340 Возвращает 0
```

<a id="sym-1763712"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_bulk_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1344 · function

```
BOOST_FORCEINLINE std::size_t boost::unordered::detail::foa::concurrent_table::unprotected_bulk_visit(GroupAccessMode access_mode,FwdIterator first,std::size_t m,F && f) const
```

Границы Ctags · строки 1344–1418

```
1347 Вызывает BOOST_ASSERT(m<2*bulk_visit_size)
1349 Объявляет — std::size_t res=0, hashes[2*bulk_visit_size-1], positions[2*bulk_visit_size-1];
1352 Объявляет — int masks[2*bulk_visit_size-1];
1353 Объявляет — auto it=first;
1355 Цикл — for(auto i=m;i--;++it)
1356   Объявляет — auto hash=hashes[i]=this->hash_for(*it);
1357   Объявляет — auto pos=positions[i]=this->position_for(hash);
1358   Вызывает BOOST_UNORDERED_PREFETCH(this->arrays.groups()+pos)
1361 Цикл — for(auto i=m;i--;)
1362   Объявляет — auto hash=hashes[i];
1363   Объявляет — auto pos=positions[i];
1364   Объявляет — auto mask=masks[i]=(this->arrays.groups()+pos)->match(hash);
1365   Если (mask)
1366     Вызывает BOOST_UNORDERED_PREFETCH(this->arrays.group_accesses()+pos)
1367     Вызывает BOOST_UNORDERED_PREFETCH( this->arrays.elements()+pos*N+unchecked_countr_zero(mask))
1372 Записывает в it значение first
1373 Цикл — for(auto i=m;i--;++it)
1374   Вызывает BOOST_UNORDERED_STATS_COUNTER(num_cmps)
1375   Объявляет — auto pos=positions[i];
1376   Объявляет — prober pb(pos);
1377   Объявляет — auto pg=this->arrays.groups()+pos;
1378   Объявляет — auto mask=masks[i];
1379   Объявляет — element_type *p;
1380   Если (!mask)
1380     Переходит к метке — goto post_mask;
1381   Записывает в p значение this->arrays.elements()+pos*N
1382   Цикл — for(;;)
1384     Объявляет — auto lck=access(access_mode,pos);
1385     Тело цикла — do
1386       Объявляет — auto n=unchecked_countr_zero(mask);
1387       Если (BOOST_LIKELY(pg->is_occupied(n)))
1388         Вызывает BOOST_UNORDERED_INCREMENT_STATS_COUNTER(num_cmps)
1389         Если (bool(this->pred()(*it,this->key_from(p[n]))))
1390           Вызывает f(cast_for(access_mode,type_policy::value_from(p[n])))
1391           Операция — ++res
1392           Вызывает BOOST_UNORDERED_ADD_STATS( this->cstats.successful_lookup,(pb.length(),num_cmps))
1394           Переходит к метке — goto next_key;
1397       Обновляет mask операцией &= с mask-1
1385     Условие продолжения — (mask)
1400     Операция — post_mask: do{ if(BOOST_LIKELY(pg->is_not_overflowed(hashes[i]))|| BOOST_UNLIKELY(!pb.next(this->arrays.groups_size_mask))){ BOOST_UNORDERED_ADD_STATS( this->cstats.unsuccessful_lookup,(pb.length(),num_cmps)); goto next_key; } pos=pb.get(); pg=this->arrays.groups()+pos; mask=pg->match(hashes[i]); }while(!mask);
1412     Записывает в p значение this->arrays.elements()+pos*N
1413     Вызывает BOOST_UNORDERED_PREFETCH_ELEMENTS(p,N)
1415   Операция — next_key:;
1417 Возвращает res
```

<a id="sym-1763713"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1424 · function

```
std::size_t boost::unordered::detail::foa::concurrent_table::unprotected_size() const
```

AST · строки 1424–1429

```
1426 Объявляет — std::size_t m=this->size_ctrl.ml;
1427 Объявляет — std::size_t s=this->size_ctrl.size;
1428 Возвращает s<=m?s:m
```

<a id="sym-1763714"></a>

## boost::unordered::detail::foa::concurrent_table::construct_and_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1432 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::construct_and_emplace(Args &&...args)
```

AST · строки 1432–1436

```
1434 Возвращает construct_and_emplace_or_visit( group_shared{},[](const value_type&){},std::forward<Args>(args)...)
```

<a id="sym-1763715"></a>

## boost::unordered::detail::foa::concurrent_table::construct_and_emplace::__anon20d023681102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1435 · function

```
boost::unordered::detail::foa::concurrent_table::construct_and_emplace::__anon20d023681102(const value_type&)
```

Лямбда AST · строки 1435–1435

```
1435 Захват лямбды — []
1435 Пустое тело функции.
```

<a id="sym-1763716"></a>

## boost::unordered::detail::foa::concurrent_table::call_construct_and_emplace_or_visit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1441 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::call_construct_and_emplace_or_visit::operator ()(concurrent_table * this_,Args &&...args) const
```

AST · строки 1441–1446

```
1444 Возвращает this_->construct_and_emplace_or_visit( std::forward<Args>(args)...)
```

<a id="sym-1763717"></a>

## boost::unordered::detail::foa::concurrent_table::construct_and_emplace_or_visit_flast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1450 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::construct_and_emplace_or_visit_flast(GroupAccessMode access_mode,Args &&...args)
```

AST · строки 1450–1460

```
1453 Возвращает mp11::tuple_apply( call_construct_and_emplace_or_visit{}, std::tuple_cat( std::make_tuple(this,access_mode), tuple_rotate_right(std::forward_as_tuple(std::forward<Args>(args)...)) ) )
```

<a id="sym-1763718"></a>

## boost::unordered::detail::foa::concurrent_table::call_construct_and_emplace_and_visit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1465 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::call_construct_and_emplace_and_visit::operator ()(concurrent_table * this_,Args &&...args) const
```

AST · строки 1465–1470

```
1468 Возвращает this_->construct_and_emplace_and_visit( std::forward<Args>(args)...)
```

<a id="sym-1763719"></a>

## boost::unordered::detail::foa::concurrent_table::construct_and_emplace_and_visit_flast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1474 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::construct_and_emplace_and_visit_flast(GroupAccessMode access_mode,Args &&...args)
```

AST · строки 1474–1485

```
1477 Возвращает mp11::tuple_apply( call_construct_and_emplace_and_visit{}, std::tuple_cat( std::make_tuple(this,access_mode), tuple_rotate_right<2>( std::forward_as_tuple(std::forward<Args>(args)...)) ) )
```

<a id="sym-1763720"></a>

## boost::unordered::detail::foa::concurrent_table::construct_and_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1488 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::construct_and_emplace_or_visit(GroupAccessMode access_mode,F && f,Args &&...args)
```

AST · строки 1488–1494

```
1491 Возвращает construct_and_emplace_and_visit( access_mode,[](const value_type&){},std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-1763721"></a>

## boost::unordered::detail::foa::concurrent_table::construct_and_emplace_or_visit::__anon20d023681202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1492 · function

```
boost::unordered::detail::foa::concurrent_table::construct_and_emplace_or_visit::__anon20d023681202(const value_type&)
```

Лямбда AST · строки 1492–1492

```
1492 Захват лямбды — []
1492 Пустое тело функции.
```

<a id="sym-1763722"></a>

## boost::unordered::detail::foa::concurrent_table::construct_and_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1497 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::construct_and_emplace_and_visit(GroupAccessMode access_mode,F1 && f1,F2 && f2,Args &&...args)
```

AST · строки 1497–1515

```
1500 Объявляет — auto lck=shared_access();
1502 Объявляет — alloc_cted_insert_type<type_policy,Allocator,Args...> x( this->al(),std::forward<Args>(args)...);
1504 Объявляет — int res=unprotected_norehash_emplace_and_visit( access_mode,std::forward<F1>(f1),std::forward<F2>(f2), type_policy::move(x.value()));
1507 Если (BOOST_LIKELY(res>=0))
1507   Возвращает res!=0
1509 Вызывает lck.unlock()
1511 Вызывает rehash_if_full()
1512 Возвращает noinline_emplace_and_visit( access_mode,std::forward<F1>(f1),std::forward<F2>(f2), type_policy::move(x.value()))
```

<a id="sym-1763723"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1518 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_impl(Args &&...args)
```

AST · строки 1518–1522

```
1520 Возвращает emplace_or_visit_impl( group_shared{},[](const value_type&){},std::forward<Args>(args)...)
```

<a id="sym-1763724"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_impl::__anon20d023681302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1521 · function

```
boost::unordered::detail::foa::concurrent_table::emplace_impl::__anon20d023681302(const value_type&)
```

Лямбда AST · строки 1521–1521

```
1521 Захват лямбды — []
1521 Пустое тело функции.
```

<a id="sym-1763725"></a>

## boost::unordered::detail::foa::concurrent_table::noinline_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1525 · function

```
BOOST_NOINLINE bool boost::unordered::detail::foa::concurrent_table::noinline_emplace_or_visit(GroupAccessMode access_mode,F && f,Args &&...args)
```

AST · строки 1525–1530

```
1528 Возвращает emplace_or_visit_impl( access_mode,std::forward<F>(f),std::forward<Args>(args)...)
```

<a id="sym-1763726"></a>

## boost::unordered::detail::foa::concurrent_table::noinline_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1533 · function

```
BOOST_NOINLINE bool boost::unordered::detail::foa::concurrent_table::noinline_emplace_and_visit(GroupAccessMode access_mode,F1 && f1,F2 && f2,Args &&...args)
```

AST · строки 1533–1539

```
1536 Возвращает emplace_and_visit_impl( access_mode,std::forward<F1>(f1),std::forward<F2>(f2), std::forward<Args>(args)...)
```

<a id="sym-1763727"></a>

## boost::unordered::detail::foa::concurrent_table::call_emplace_or_visit_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1544 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::call_emplace_or_visit_impl::operator ()(concurrent_table * this_,Args &&...args) const
```

AST · строки 1544–1548

```
1547 Возвращает this_->emplace_or_visit_impl(std::forward<Args>(args)...)
```

<a id="sym-1763728"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_or_visit_flast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1552 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_or_visit_flast(GroupAccessMode access_mode,Args &&...args)
```

AST · строки 1552–1562

```
1555 Возвращает mp11::tuple_apply( call_emplace_or_visit_impl{}, std::tuple_cat( std::make_tuple(this,access_mode), tuple_rotate_right(std::forward_as_tuple(std::forward<Args>(args)...)) ) )
```

<a id="sym-1763729"></a>

## boost::unordered::detail::foa::concurrent_table::call_emplace_and_visit_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1567 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::call_emplace_and_visit_impl::operator ()(concurrent_table * this_,Args &&...args) const
```

AST · строки 1567–1571

```
1570 Возвращает this_->emplace_and_visit_impl(std::forward<Args>(args)...)
```

<a id="sym-1763730"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_and_visit_flast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1575 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_and_visit_flast(GroupAccessMode access_mode,Args &&...args)
```

AST · строки 1575–1586

```
1578 Возвращает mp11::tuple_apply( call_emplace_and_visit_impl{}, std::tuple_cat( std::make_tuple(this,access_mode), tuple_rotate_right<2>( std::forward_as_tuple(std::forward<Args>(args)...)) ) )
```

<a id="sym-1763731"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_or_visit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1589 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_or_visit_impl(GroupAccessMode access_mode,F && f,Args &&...args)
```

AST · строки 1589–1595

```
1592 Возвращает emplace_and_visit_impl( access_mode,[](const value_type&){},std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-1763732"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_or_visit_impl::__anon20d023681402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1593 · function

```
boost::unordered::detail::foa::concurrent_table::emplace_or_visit_impl::__anon20d023681402(const value_type&)
```

Лямбда AST · строки 1593–1593

```
1593 Захват лямбды — []
1593 Пустое тело функции.
```

<a id="sym-1763733"></a>

## boost::unordered::detail::foa::concurrent_table::emplace_and_visit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1598 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::emplace_and_visit_impl(GroupAccessMode access_mode,F1 && f1,F2 && f2,Args &&...args)
```

AST · строки 1598–1611

```
1601 Цикл — for(;;)
1603   Объявляет — auto lck=shared_access();
1604   Объявляет — int res=unprotected_norehash_emplace_and_visit( access_mode,std::forward<F1>(f1),std::forward<F2>(f2), std::forward<Args>(args)...);
1607   Если (BOOST_LIKELY(res>=0))
1607     Возвращает res!=0
1609   Вызывает rehash_if_full()
```

<a id="sym-1763734"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1614 · function

```
BOOST_FORCEINLINE bool boost::unordered::detail::foa::concurrent_table::unprotected_emplace(Args &&...args)
```

AST · строки 1614–1629

```
1616 Объявляет — const auto &k=this->key_from(std::forward<Args>(args)...);
1617 Объявляет — auto hash=this->hash_for(k);
1618 Объявляет — auto pos0=this->position_for(hash);
1620 Если (this->find(k,pos0,hash))
1620   Возвращает false
1622 Если (BOOST_LIKELY(this->size_ctrl.size<this->size_ctrl.ml))
1623   Вызывает this->unchecked_emplace_at(pos0,hash,std::forward<Args>(args)...)
1625 Иначе
1626   Вызывает this->unchecked_emplace_with_rehash(hash,std::forward<Args>(args)...)
1628 Возвращает true
```

<a id="sym-1763735"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_norehash_emplace_or_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1633 · function

```
BOOST_FORCEINLINE int boost::unordered::detail::foa::concurrent_table::unprotected_norehash_emplace_or_visit(GroupAccessMode access_mode,F && f,Args &&...args)
```

AST · строки 1633–1639

```
1636 Возвращает unprotected_norehash_emplace_and_visit( access_mode,[&](const value_type&){}, std::forward<F>(f),std::forward<Args>(args)...)
```

<a id="sym-1763736"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_norehash_emplace_or_visit::__anon20d023681502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1637 · function

```
boost::unordered::detail::foa::concurrent_table::unprotected_norehash_emplace_or_visit::__anon20d023681502(const value_type&)
```

Лямбда AST · строки 1637–1637

```
1637 Захват лямбды — [&]
1637 Пустое тело функции.
```

<a id="sym-1763737"></a>

## boost::unordered::detail::foa::concurrent_table::reserve_size::reserve_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1643 · function

```
boost::unordered::detail::foa::concurrent_table::reserve_size::reserve_size(concurrent_table & x_)
```

AST · строки 1643–1646

```
1643 Инициализирует — :x(x_)
1645 Записывает в size_ значение ++x.size_ctrl.size
```

<a id="sym-1763738"></a>

## boost::unordered::detail::foa::concurrent_table::reserve_size::~reserve_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1648 · function

```
boost::unordered::detail::foa::concurrent_table::reserve_size::~reserve_size()
```

AST · строки 1648–1651

```
1650 Если (!commit_)
1650   Операция — --x.size_ctrl.size
```

<a id="sym-1763739"></a>

## boost::unordered::detail::foa::concurrent_table::reserve_size::succeeded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1653 · function

```
bool boost::unordered::detail::foa::concurrent_table::reserve_size::succeeded() const
```

Результат определяет оператор <= для левого операнда size_ и правого операнда x.size_ctrl.ml.

AST · строки 1653–1653

```
1653 Возвращает size_<=x.size_ctrl.ml
```

<a id="sym-1763740"></a>

## boost::unordered::detail::foa::concurrent_table::reserve_size::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1655 · function

```
void boost::unordered::detail::foa::concurrent_table::reserve_size::commit()
```

Выполняет присваивание commit_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1655–1655

```
1655 Записывает в commit_ значение true
```

<a id="sym-1763741"></a>

## boost::unordered::detail::foa::concurrent_table::reserve_slot::reserve_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1664 · function

```
boost::unordered::detail::foa::concurrent_table::reserve_slot::reserve_slot(group_type * pg_,std::size_t pos_,std::size_t hash)
```

AST · строки 1664–1668

```
1664 Инициализирует — : pg{pg_},pos{pos_}
1667 Вызывает pg->set(pos,hash)
```

<a id="sym-1763742"></a>

## boost::unordered::detail::foa::concurrent_table::reserve_slot::~reserve_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1670 · function

```
boost::unordered::detail::foa::concurrent_table::reserve_slot::~reserve_slot()
```

AST · строки 1670–1673

```
1672 Если (!commit_)
1672   Вызывает pg->reset(pos)
```

<a id="sym-1763743"></a>

## boost::unordered::detail::foa::concurrent_table::reserve_slot::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1675 · function

```
void boost::unordered::detail::foa::concurrent_table::reserve_slot::commit()
```

Выполняет присваивание commit_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1675–1675

```
1675 Записывает в commit_ значение true
```

<a id="sym-1763744"></a>

## boost::unordered::detail::foa::concurrent_table::unprotected_norehash_emplace_and_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1684 · function

```
BOOST_FORCEINLINE int boost::unordered::detail::foa::concurrent_table::unprotected_norehash_emplace_and_visit(GroupAccessMode access_mode,F1 && f1,F2 && f2,Args &&...args)
```

AST · строки 1684–1724

```
1687 Объявляет — const auto &k=this->key_from(std::forward<Args>(args)...);
1688 Объявляет — auto hash=this->hash_for(k);
1689 Объявляет — auto pos0=this->position_for(hash);
1691 Цикл — for(;;)
1692   Операция — startover: boost::uint32_t counter=insert_counter(pos0);
1694   Если (unprotected_visit( access_mode,k,pos0,hash,std::forward<F2>(f2)))
1695     Возвращает 0
1697   Объявляет — reserve_size rsize(*this);
1698   Если (BOOST_LIKELY(rsize.succeeded()))
1699     Цикл — for(prober pb(pos0);;pb.next(this->arrays.groups_size_mask))
1700       Объявляет — auto pos=pb.get();
1701       Объявляет — auto pg=this->arrays.groups()+pos;
1702       Объявляет — auto lck=access(group_exclusive{},pos);
1703       Объявляет — auto mask=pg->match_available();
1704       Если (BOOST_LIKELY(mask!=0))
1705         Объявляет — auto n=unchecked_countr_zero(mask);
1706         Объявляет — reserve_slot rslot{pg,n,hash};
1707         Если (BOOST_UNLIKELY(insert_counter(pos0)++!=counter))
1709           Переходит к метке — goto startover;
1711         Объявляет — auto p=this->arrays.elements()+pos*N+n;
1712         Вызывает this->construct_element(p,std::forward<Args>(args)...)
1713         Вызывает rslot.commit()
1714         Вызывает rsize.commit()
1715         Вызывает f1(cast_for(group_exclusive{},type_policy::value_from(*p)))
1716         Вызывает BOOST_UNORDERED_ADD_STATS(this->cstats.insertion,(pb.length()))
1717         Возвращает 1
1719       Вызывает pg->mark_overflow(hash)
1722   Иначе
1722     Возвращает -1
```

<a id="sym-1763745"></a>

## boost::unordered::detail::foa::concurrent_table::rehash_if_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1726 · function

```
void boost::unordered::detail::foa::concurrent_table::rehash_if_full()
```

AST · строки 1726–1732

```
1728 Объявляет — auto lck=exclusive_access();
1729 Если (this->size_ctrl.size==this->size_ctrl.ml)
1730   Вызывает this->unchecked_rehash_for_growth()
```

<a id="sym-1763746"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1735 · function

```
decltype(f (nullptr),void ()) boost::unordered::detail::foa::concurrent_table::for_all_elements(GroupAccessMode access_mode,F f) const
```

AST · строки 1735–1740

```
1738 Вызывает for_all_elements( access_mode,[&](group_type*,unsigned int,element_type* p){f(p);})
```

<a id="sym-1763747"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements::__anon20d023681602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1739 · function

```
boost::unordered::detail::foa::concurrent_table::for_all_elements::__anon20d023681602(group_type*,unsigned int,element_type* p)
```

Лямбда AST · строки 1739–1739

```
1739 Захват лямбды — [&]
1739 Вызывает f(p)
```

<a id="sym-1763748"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1743 · function

```
decltype(f (nullptr,0,nullptr),void ()) boost::unordered::detail::foa::concurrent_table::for_all_elements(GroupAccessMode access_mode,F f) const
```

AST · строки 1743–1749

```
1746 Вызывает for_all_elements_while( access_mode,[&](group_type* pg,unsigned int n,element_type* p) {f(pg,n,p);return true;})
```

<a id="sym-1763749"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements::__anon20d023681702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1748 · function

```
boost::unordered::detail::foa::concurrent_table::for_all_elements::__anon20d023681702(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 1748–1748

```
1747 Захват лямбды — [&]
1748 Вызывает f(pg,n,p)
1748 Возвращает true
```

<a id="sym-1763750"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1752 · function

```
decltype(f (nullptr),bool ()) boost::unordered::detail::foa::concurrent_table::for_all_elements_while(GroupAccessMode access_mode,F f) const
```

AST · строки 1752–1757

```
1755 Возвращает for_all_elements_while( access_mode,[&](group_type*,unsigned int,element_type* p){return f(p);})
```

<a id="sym-1763751"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements_while::__anon20d023681802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1756 · function

```
boost::unordered::detail::foa::concurrent_table::for_all_elements_while::__anon20d023681802(group_type*,unsigned int,element_type* p)
```

Лямбда AST · строки 1756–1756

```
1756 Захват лямбды — [&]
1756 Возвращает f(p)
```

<a id="sym-1763752"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1760 · function

```
decltype(f (nullptr,0,nullptr),bool ()) boost::unordered::detail::foa::concurrent_table::for_all_elements_while(GroupAccessMode access_mode,F f) const
```

AST · строки 1760–1777

```
1763 Объявляет — auto p=this->arrays.elements();
1764 Если (p)
1765   Цикл — for(auto pg=this->arrays.groups(),last=pg+this->arrays.groups_size_mask+1; pg!=last;++pg,p+=N)
1767     Объявляет — auto lck=access(access_mode,(std::size_t)(pg-this->arrays.groups()));
1768     Объявляет — auto mask=this->match_really_occupied(pg,last);
1769     Цикл с условием — while(mask)
1770       Объявляет — auto n=unchecked_countr_zero(mask);
1771       Если (!f(pg,n,p+n))
1771         Возвращает false
1772       Обновляет mask операцией &= с mask-1
1776 Возвращает true
```

<a id="sym-1763753"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1781 · function

```
decltype(f (nullptr),void ()) boost::unordered::detail::foa::concurrent_table::for_all_elements(GroupAccessMode access_mode,ExecutionPolicy && policy,F f) const
```

AST · строки 1781–1788

```
1785 Вызывает for_all_elements( access_mode,std::forward<ExecutionPolicy>(policy), [&](group_type*,unsigned int,element_type* p){f(p);})
```

<a id="sym-1763754"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements::__anon20d023681902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1787 · function

```
boost::unordered::detail::foa::concurrent_table::for_all_elements::__anon20d023681902(group_type*,unsigned int,element_type* p)
```

Лямбда AST · строки 1787–1787

```
1787 Захват лямбды — [&]
1787 Вызывает f(p)
```

<a id="sym-1763755"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1791 · function

```
decltype(f (nullptr,0,nullptr),void ()) boost::unordered::detail::foa::concurrent_table::for_all_elements(GroupAccessMode access_mode,ExecutionPolicy && policy,F f) const
```

AST · строки 1791–1811

```
1795 Если (!this->arrays.elements())
1795   Завершает вызов без значения
1796 Объявляет — auto first=this->arrays.groups(), last=first+this->arrays.groups_size_mask+1;
1798 Вызывает std::for_each(std::forward<ExecutionPolicy>(policy),first,last, [&,this](group_type& g){ auto pos=static_cast<std::size_t>(&g-first); auto p=this->arrays.elements()+pos*N; auto lck=access(access_mode,pos); auto mask=this->match_really_occupied(&g,last); while(mask){ auto n=unchecked_countr_zero(mask); f(&g,n,p+n); mask&=mask-1; } } )
```

<a id="sym-1763756"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements::__anon20d023681a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1799 · function

```
boost::unordered::detail::foa::concurrent_table::for_all_elements::__anon20d023681a02(group_type& g)
```

Лямбда AST · строки 1799–1809

```
1799 Захват лямбды — [&,this]
1800 Объявляет — auto pos=static_cast<std::size_t>(&g-first);
1801 Объявляет — auto p=this->arrays.elements()+pos*N;
1802 Объявляет — auto lck=access(access_mode,pos);
1803 Объявляет — auto mask=this->match_really_occupied(&g,last);
1804 Цикл с условием — while(mask)
1805   Объявляет — auto n=unchecked_countr_zero(mask);
1806   Вызывает f(&g,n,p+n)
1807   Обновляет mask операцией &= с mask-1
```

<a id="sym-1763757"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1814 · function

```
bool boost::unordered::detail::foa::concurrent_table::for_all_elements_while(GroupAccessMode access_mode,ExecutionPolicy && policy,F f) const
```

AST · строки 1814–1834

```
1817 Если (!this->arrays.elements())
1817   Возвращает true
1818 Объявляет — auto first=this->arrays.groups(), last=first+this->arrays.groups_size_mask+1;
1820 Возвращает std::all_of(std::forward<ExecutionPolicy>(policy),first,last, [&,this](group_type& g){ auto pos=static_cast<std::size_t>(&g-first); auto p=this->arrays.elements()+pos*N; auto lck=access(access_mode,pos); auto mask=this->match_really_occupied(&g,last); while(mask){ auto n=unchecked_countr_zero(mask); if(!f(p+n))return false; mask&=mask-1; } return true; } )
```

<a id="sym-1763758"></a>

## boost::unordered::detail::foa::concurrent_table::for_all_elements_while::__anon20d023681b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1821 · function

```
boost::unordered::detail::foa::concurrent_table::for_all_elements_while::__anon20d023681b02(group_type& g)
```

Лямбда AST · строки 1821–1832

```
1821 Захват лямбды — [&,this]
1822 Объявляет — auto pos=static_cast<std::size_t>(&g-first);
1823 Объявляет — auto p=this->arrays.elements()+pos*N;
1824 Объявляет — auto lck=access(access_mode,pos);
1825 Объявляет — auto mask=this->match_really_occupied(&g,last);
1826 Цикл с условием — while(mask)
1827   Объявляет — auto n=unchecked_countr_zero(mask);
1828   Если (!f(p+n))
1828     Возвращает false
1829   Обновляет mask операцией &= с mask-1
1831 Возвращает true
```

<a id="sym-1763759"></a>

## boost::unordered::detail::foa::concurrent_table::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1840 · function

```
void boost::unordered::detail::foa::concurrent_table::serialize(Archive & ar,unsigned int version)
```

Передаёт управление core::split_member с аргументами ar,*this,version. Сам вызов записан как отдельная инструкция.

AST · строки 1840–1843

```
1842 Вызывает core::split_member(ar,*this,version)
```

<a id="sym-1763760"></a>

## boost::unordered::detail::foa::concurrent_table::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1846 · function

```
void boost::unordered::detail::foa::concurrent_table::save(Archive & ar,unsigned int version) const
```

Передаёт управление save с аргументами  ar,version, std::integral_constant<bool,std::is_same<key_type,value_type>::value>{}. Сам вызов записан как отдельная инструкция.

AST · строки 1846–1851

```
1848 Вызывает save( ar,version, std::integral_constant<bool,std::is_same<key_type,value_type>::value>{})
```

<a id="sym-1763761"></a>

## boost::unordered::detail::foa::concurrent_table::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1854 · function

```
void boost::unordered::detail::foa::concurrent_table::save(Archive & ar,unsigned int,std::true_type) const
```

AST · строки 1854–1868

```
1856 Объявляет — auto lck=exclusive_access();
1857 Объявляет — const std::size_t s=super::size();
1858 Объявляет — const serialization_version<value_type> value_version;
1860 Операция — ar<<core::make_nvp("count",s)
1861 Операция — ar<<core::make_nvp("value_version",value_version)
1863 Вызывает super::for_all_elements([&,this](element_type* p){ auto& x=type_policy::value_from(*p); core::save_construct_data_adl(ar,std::addressof(x),value_version); ar<<serialization::make_nvp("item",x); })
```

<a id="sym-1763762"></a>

## boost::unordered::detail::foa::concurrent_table::save::__anon20d023681c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1863 · function

```
boost::unordered::detail::foa::concurrent_table::save::__anon20d023681c02(element_type* p)
```

Лямбда AST · строки 1863–1867

```
1863 Захват лямбды — [&,this]
1864 Объявляет — auto& x=type_policy::value_from(*p);
1865 Вызывает core::save_construct_data_adl(ar,std::addressof(x),value_version)
1866 Операция — ar<<serialization::make_nvp("item",x)
```

<a id="sym-1763763"></a>

## boost::unordered::detail::foa::concurrent_table::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1871 · function

```
void boost::unordered::detail::foa::concurrent_table::save(Archive & ar,unsigned int,std::false_type) const
```

AST · строки 1871–1901

```
1873 Операция — using raw_key_type=typename std::remove_const<key_type>::type;
1874 Операция — using raw_mapped_type=typename std::remove_const< typename TypePolicy::mapped_type>::type;
1877 Объявляет — auto lck=exclusive_access();
1878 Объявляет — const std::size_t s=super::size();
1879 Объявляет — const serialization_version<raw_key_type> key_version;
1880 Объявляет — const serialization_version<raw_mapped_type> mapped_version;
1882 Операция — ar<<core::make_nvp("count",s)
1883 Операция — ar<<core::make_nvp("key_version",key_version)
1884 Операция — ar<<core::make_nvp("mapped_version",mapped_version)
1886 Вызывает super::for_all_elements([&,this](element_type* p){ /* To remain lib-independent from Boost.Serialization and not rely on * the user having included the serialization code for std::pair * (boost/serialization/utility.hpp), we serialize the key and the * mapped value separately. */ auto& x=type_policy::value_from(*p); core::save_construct_data_adl( ar,std::addressof(x.first),key_version); ar<<serialization::make_nvp("key",x.first); core::save_construct_data_adl( ar,std::addressof(x.second),mapped_version); ar<<serialization::make_nvp("mapped",x.second); })
```

<a id="sym-1763764"></a>

## boost::unordered::detail::foa::concurrent_table::save::__anon20d023681d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1886 · function

```
boost::unordered::detail::foa::concurrent_table::save::__anon20d023681d02(element_type* p)
```

Лямбда AST · строки 1886–1900

```
1886 Захват лямбды — [&,this]
1893 Объявляет — auto& x=type_policy::value_from(*p);
1894 Вызывает core::save_construct_data_adl( ar,std::addressof(x.first),key_version)
1896 Операция — ar<<serialization::make_nvp("key",x.first)
1897 Вызывает core::save_construct_data_adl( ar,std::addressof(x.second),mapped_version)
1899 Операция — ar<<serialization::make_nvp("mapped",x.second)
```

<a id="sym-1763765"></a>

## boost::unordered::detail::foa::concurrent_table::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1904 · function

```
void boost::unordered::detail::foa::concurrent_table::load(Archive & ar,unsigned int version)
```

Передаёт управление load с аргументами  ar,version, std::integral_constant<bool,std::is_same<key_type,value_type>::value>{}. Сам вызов записан как отдельная инструкция.

AST · строки 1904–1909

```
1906 Вызывает load( ar,version, std::integral_constant<bool,std::is_same<key_type,value_type>::value>{})
```

<a id="sym-1763766"></a>

## boost::unordered::detail::foa::concurrent_table::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1912 · function

```
void boost::unordered::detail::foa::concurrent_table::load(Archive & ar,unsigned int,std::true_type)
```

AST · строки 1912–1935

```
1914 Объявляет — auto lck=exclusive_access();
1915 Объявляет — std::size_t s;
1916 Объявляет — serialization_version<value_type> value_version;
1918 Операция — ar>>core::make_nvp("count",s)
1919 Операция — ar>>core::make_nvp("value_version",value_version)
1921 Вызывает super::clear()
1922 Вызывает super::reserve(s)
1924 Цикл — for(std::size_t n=0;n<s;++n)
1925   Объявляет — archive_constructed<value_type> value("item",ar,value_version);
1926   Объявляет — auto& x=value.get();
1927   Объявляет — auto hash=this->hash_for(x);
1928   Объявляет — auto pos0=this->position_for(hash);
1930   Если (this->find(x,pos0,hash))
1930     Вызывает throw_exception(bad_archive_exception())
1931   Объявляет — auto loc=this->unchecked_emplace_at(pos0,hash,std::move(x));
1932   Вызывает ar.reset_object_address( std::addressof(type_policy::value_from(*loc.p)),std::addressof(x))
```

<a id="sym-1763767"></a>

## boost::unordered::detail::foa::concurrent_table::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/concurrent_table.hpp, строка 1938 · function

```
void boost::unordered::detail::foa::concurrent_table::load(Archive & ar,unsigned int,std::false_type)
```

AST · строки 1938–1973

```
1940 Операция — using raw_key_type=typename std::remove_const<key_type>::type;
1941 Операция — using raw_mapped_type=typename std::remove_const< typename type_policy::mapped_type>::type;
1944 Объявляет — auto lck=exclusive_access();
1945 Объявляет — std::size_t s;
1946 Объявляет — serialization_version<raw_key_type> key_version;
1947 Объявляет — serialization_version<raw_mapped_type> mapped_version;
1949 Операция — ar>>core::make_nvp("count",s)
1950 Операция — ar>>core::make_nvp("key_version",key_version)
1951 Операция — ar>>core::make_nvp("mapped_version",mapped_version)
1953 Вызывает super::clear()
1954 Вызывает super::reserve(s)
1956 Цикл — for(std::size_t n=0;n<s;++n)
1957   Объявляет — archive_constructed<raw_key_type> key("key",ar,key_version);
1958   Объявляет — archive_constructed<raw_mapped_type> mapped("mapped",ar,mapped_version);
1959   Объявляет — auto& k=key.get();
1960   Объявляет — auto& m=mapped.get();
1961   Объявляет — auto hash=this->hash_for(k);
1962   Объявляет — auto pos0=this->position_for(hash);
1964   Если (this->find(k,pos0,hash))
1964     Вызывает throw_exception(bad_archive_exception())
1965   Объявляет — auto loc=this->unchecked_emplace_at(pos0,hash,std::move(k),std::move(m));
1966   Вызывает ar.reset_object_address( std::addressof(type_policy::value_from(*loc.p).first), std::addressof(k))
1969   Вызывает ar.reset_object_address( std::addressof(type_policy::value_from(*loc.p).second), std::addressof(m))
```

<a id="sym-1763768"></a>

## boost::unordered::detail::foa::group15::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 230 · function

```
void boost::unordered::detail::foa::group15::initialize()
```

AST · строки 230–234

```
232 Вызывает _mm_store_si128( reinterpret_cast<__m128i*>(m),_mm_setzero_si128())
```

<a id="sym-1763769"></a>

## boost::unordered::detail::foa::group15::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 236 · function

```
void boost::unordered::detail::foa::group15::set(std::size_t pos,std::size_t hash)
```

AST · строки 236–240

```
238 Вызывает BOOST_ASSERT(pos<N)
239 Записывает в at(pos) значение reduced_hash(hash)
```

<a id="sym-1763770"></a>

## boost::unordered::detail::foa::group15::set_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 242 · function

```
void boost::unordered::detail::foa::group15::set_sentinel()
```

AST · строки 242–245

```
244 Записывает в at(N-1) значение sentinel_
```

<a id="sym-1763771"></a>

## boost::unordered::detail::foa::group15::is_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 247 · function

```
bool boost::unordered::detail::foa::group15::is_sentinel(std::size_t pos) const
```

AST · строки 247–251

```
249 Вызывает BOOST_ASSERT(pos<N)
250 Возвращает at(pos)==sentinel_
```

<a id="sym-1763772"></a>

## boost::unordered::detail::foa::group15::is_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 253 · function

```
bool boost::unordered::detail::foa::group15::is_sentinel(unsigned char * pc)
```

AST · строки 253–256

```
255 Возвращает *pc==sentinel_
```

<a id="sym-1763773"></a>

## boost::unordered::detail::foa::group15::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 258 · function

```
void boost::unordered::detail::foa::group15::reset(std::size_t pos)
```

AST · строки 258–262

```
260 Вызывает BOOST_ASSERT(pos<N)
261 Записывает в at(pos) значение available_
```

<a id="sym-1763774"></a>

## boost::unordered::detail::foa::group15::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 264 · function

```
void boost::unordered::detail::foa::group15::reset(unsigned char * pc)
```

AST · строки 264–267

```
266 Записывает в *reinterpret_cast<slot_type*>(pc) значение available_
```

<a id="sym-1763775"></a>

## boost::unordered::detail::foa::group15::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 269 · function

```
int boost::unordered::detail::foa::group15::match(std::size_t hash) const
```

AST · строки 269–273

```
271 Возвращает _mm_movemask_epi8( _mm_cmpeq_epi8(load_metadata(),_mm_set1_epi32(match_word(hash))))&0x7FFF
```

<a id="sym-1763776"></a>

## boost::unordered::detail::foa::group15::is_not_overflowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 275 · function

```
bool boost::unordered::detail::foa::group15::is_not_overflowed(std::size_t hash) const
```

AST · строки 275–280

```
277 Объявляет — static constexpr unsigned char shift[]={1,2,4,8,16,32,64,128};
279 Возвращает !(overflow()&shift[hash%8])
```

<a id="sym-1763777"></a>

## boost::unordered::detail::foa::group15::mark_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 282 · function

```
void boost::unordered::detail::foa::group15::mark_overflow(std::size_t hash)
```

AST · строки 282–285

```
284 Обновляет overflow() операцией |= с static_cast<unsigned char>(1<<(hash%8))
```

<a id="sym-1763778"></a>

## boost::unordered::detail::foa::group15::maybe_caused_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 287 · function

```
bool boost::unordered::detail::foa::group15::maybe_caused_overflow(unsigned char * pc)
```

AST · строки 287–292

```
289 Объявляет — std::size_t pos=reinterpret_cast<uintptr_t>(pc)%sizeof(group15);
290 Объявляет — group15 *pg=reinterpret_cast<group15*>(pc-pos);
291 Возвращает !pg->is_not_overflowed(*pc)
```

<a id="sym-1763779"></a>

## boost::unordered::detail::foa::group15::match_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 294 · function

```
int boost::unordered::detail::foa::group15::match_available() const
```

AST · строки 294–298

```
296 Возвращает _mm_movemask_epi8( _mm_cmpeq_epi8(load_metadata(),_mm_setzero_si128()))&0x7FFF
```

<a id="sym-1763780"></a>

## boost::unordered::detail::foa::group15::is_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 300 · function

```
bool boost::unordered::detail::foa::group15::is_occupied(std::size_t pos) const
```

AST · строки 300–304

```
302 Вызывает BOOST_ASSERT(pos<N)
303 Возвращает at(pos)!=available_
```

<a id="sym-1763781"></a>

## boost::unordered::detail::foa::group15::is_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 306 · function

```
bool boost::unordered::detail::foa::group15::is_occupied(unsigned char * pc)
```

AST · строки 306–309

```
308 Возвращает *reinterpret_cast<slot_type*>(pc)!=available_
```

<a id="sym-1763782"></a>

## boost::unordered::detail::foa::group15::match_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 311 · function

```
int boost::unordered::detail::foa::group15::match_occupied() const
```

AST · строки 311–314

```
313 Возвращает (~match_available())&0x7FFF
```

<a id="sym-1763783"></a>

## boost::unordered::detail::foa::group15::load_metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 323 · function

```
__m128i boost::unordered::detail::foa::group15::load_metadata() const
```

AST · строки 323–338

```
325 Ветка препроцессора — #if defined(BOOST_UNORDERED_THREAD_SANITIZER)
330   Возвращает _mm_set_epi8( (char)m[15],(char)m[14],(char)m[13],(char)m[12], (char)m[11],(char)m[10],(char)m[ 9],(char)m[ 8], (char)m[ 7],(char)m[ 6],(char)m[ 5],(char)m[ 4], (char)m[ 3],(char)m[ 2],(char)m[ 1],(char)m[ 0])
335   Ветка препроцессора — #else
336     Возвращает _mm_load_si128(reinterpret_cast<const __m128i*>(m))
```

<a id="sym-1763784"></a>

## boost::unordered::detail::foa::group15::match_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 340 · function

```
int boost::unordered::detail::foa::group15::match_word(std::size_t hash)
```

AST · строки 340–390

```
342 Объявляет — static constexpr boost::uint32_t word[]= { 0x08080808u,0x09090909u,0x02020202u,0x03030303u,0x04040404u,0x05050505u, 0x06060606u,0x07070707u,0x08080808u,0x09090909u,0x0A0A0A0Au,0x0B0B0B0Bu, 0x0C0C0C0Cu,0x0D0D0D0Du,0x0E0E0E0Eu,0x0F0F0F0Fu,0x10101010u,0x11111111u, 0x12121212u,0x13131313u,0x14141414u,0x15151515u,0x16161616u,0x17171717u, 0x18181818u,0x19191919u,0x1A1A1A1Au,0x1B1B1B1Bu,0x1C1C1C1Cu,0x1D1D1D1Du, 0x1E1E1E1Eu,0x1F1F1F1Fu,0x20202020u,0x21212121u,0x22222222u,0x23232323u, 0x24242424u,0x25252525u,0x26262626u,0x27272727u,0x28282828u,0x29292929u, 0x2A2A2A2Au,0x2B2B2B2Bu,0x2C2C2C2Cu,0x2D2D2D2Du,0x2E2E2E2Eu,0x2F2F2F2Fu, 0x30303030u,0x31313131u,0x32323232u,0x33333333u,0x34343434u,0x35353535u, 0x36363636u,0x37373737u,0x38383838u,0x39393939u,0x3A3A3A3Au,0x3B3B3B3Bu, 0x3C3C3C3Cu,0x3D3D3D3Du,0x3E3E3E3Eu,0x3F3F3F3Fu,0x40404040u,0x41414141u, 0x42424242u,0x43434343u,0x44444444u,0x45454545u,0x46464646u,0x47474747u, 0x48484848u,0x49494949u,0x4A4A4A4Au,0x4B4B4B4Bu,0x4C4C4C4Cu,0x4D4D4D4Du, 0x4E4E4E4Eu,0x4F4F4F4Fu,0x50505050u,0x51515151u,0x52525252u,0x53535353u, 0x54545454u,0x55555555u,0x56565656u,0x57575757u,0x58585858u,0x59595959u, 0x5A5A5A5Au,0x5B5B5B5Bu,0x5C5C5C5Cu,0x5D5D5D5Du,0x5E5E5E5Eu,0x5F5F5F5Fu, 0x60606060u,0x61616161u,0x62626262u,0x63636363u,0x64646464u,0x65656565u, 0x66666666u,0x67676767u,0x68686868u,0x69696969u,0x6A6A6A6Au,0x6B6B6B6Bu, 0x6C6C6C6Cu,0x6D6D6D6Du,0x6E6E6E6Eu,0x6F6F6F6Fu,0x70707070u,0x71717171u, 0x72727272u,0x73737373u,0x74747474u,0x75757575u,0x76767676u,0x77777777u, 0x78787878u,0x79797979u,0x7A7A7A7Au,0x7B7B7B7Bu,0x7C7C7C7Cu,0x7D7D7D7Du, 0x7E7E7E7Eu,0x7F7F7F7Fu,0x80808080u,0x81818181u,0x82828282u,0x83838383u, 0x84848484u,0x85858585u,0x86868686u,0x87878787u,0x88888888u,0x89898989u, 0x8A8A8A8Au,0x8B8B8B8Bu,0x8C8C8C8Cu,0x8D8D8D8Du,0x8E8E8E8Eu,0x8F8F8F8Fu, 0x90909090u,0x91919191u,0x92929292u,0x93939393u,0x94949494u,0x95959595u, 0x96969696u,0x97979797u,0x98989898u,0x99999999u,0x9A9A9A9Au,0x9B9B9B9Bu, 0x9C9C9C9Cu,0x9D9D9D9Du,0x9E9E9E9Eu,0x9F9F9F9Fu,0xA0A0A0A0u,0xA1A1A1A1u, 0xA2A2A2A2u,0xA3A3A3A3u,0xA4A4A4A4u,0xA5A5A5A5u,0xA6A6A6A6u,0xA7A7A7A7u, 0xA8A8A8A8u,0xA9A9A9A9u,0xAAAAAAAAu,0xABABABABu,0xACACACACu,0xADADADADu, 0xAEAEAEAEu,0xAFAFAFAFu,0xB0B0B0B0u,0xB1B1B1B1u,0xB2B2B2B2u,0xB3B3B3B3u, 0xB4B4B4B4u,0xB5B5B5B5u,0xB6B6B6B6u,0xB7B7B7B7u,0xB8B8B8B8u,0xB9B9B9B9u, 0xBABABABAu,0xBBBBBBBBu,0xBCBCBCBCu,0xBDBDBDBDu,0xBEBEBEBEu,0xBFBFBFBFu, 0xC0C0C0C0u,0xC1C1C1C1u,0xC2C2C2C2u,0xC3C3C3C3u,0xC4C4C4C4u,0xC5C5C5C5u, 0xC6C6C6C6u,0xC7C7C7C7u,0xC8C8C8C8u,0xC9C9C9C9u,0xCACACACAu,0xCBCBCBCBu, 0xCCCCCCCCu,0xCDCDCDCDu,0xCECECECEu,0xCFCFCFCFu,0xD0D0D0D0u,0xD1D1D1D1u, 0xD2D2D2D2u,0xD3D3D3D3u,0xD4D4D4D4u,0xD5D5D5D5u,0xD6D6D6D6u,0xD7D7D7D7u, 0xD8D8D8D8u,0xD9D9D9D9u,0xDADADADAu,0xDBDBDBDBu,0xDCDCDCDCu,0xDDDDDDDDu, 0xDEDEDEDEu,0xDFDFDFDFu,0xE0E0E0E0u,0xE1E1E1E1u,0xE2E2E2E2u,0xE3E3E3E3u, 0xE4E4E4E4u,0xE5E5E5E5u,0xE6E6E6E6u,0xE7E7E7E7u,0xE8E8E8E8u,0xE9E9E9E9u, 0xEAEAEAEAu,0xEBEBEBEBu,0xECECECECu,0xEDEDEDEDu,0xEEEEEEEEu,0xEFEFEFEFu, 0xF0F0F0F0u,0xF1F1F1F1u,0xF2F2F2F2u,0xF3F3F3F3u,0xF4F4F4F4u,0xF5F5F5F5u, 0xF6F6F6F6u,0xF7F7F7F7u,0xF8F8F8F8u,0xF9F9F9F9u,0xFAFAFAFAu,0xFBFBFBFBu, 0xFCFCFCFCu,0xFDFDFDFDu,0xFEFEFEFEu,0xFFFFFFFFu, };
389 Возвращает (int)word[narrow_cast<unsigned char>(hash)]
```

<a id="sym-1763785"></a>

## boost::unordered::detail::foa::group15::reduced_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 392 · function

```
unsigned char boost::unordered::detail::foa::group15::reduced_hash(std::size_t hash)
```

AST · строки 392–395

```
394 Возвращает narrow_cast<unsigned char>(match_word(hash))
```

<a id="sym-1763786"></a>

## boost::unordered::detail::foa::group15::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 397 · function

```
slot_type & boost::unordered::detail::foa::group15::at(std::size_t pos)
```

Возвращает результат индексирования m значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа m.

Границы Ctags · строки 397–400

```
399 Возвращает m[pos]
```

<a id="sym-1763787"></a>

## boost::unordered::detail::foa::group15::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 402 · function

```
const slot_type & boost::unordered::detail::foa::group15::at(std::size_t pos) const
```

Возвращает результат индексирования m значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа m.

Границы Ctags · строки 402–405

```
404 Возвращает m[pos]
```

<a id="sym-1763788"></a>

## boost::unordered::detail::foa::group15::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 407 · function

```
slot_type & boost::unordered::detail::foa::group15::overflow()
```

Возвращает результат at с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 407–410

```
409 Возвращает at(N)
```

<a id="sym-1763789"></a>

## boost::unordered::detail::foa::group15::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 412 · function

```
const slot_type & boost::unordered::detail::foa::group15::overflow() const
```

Возвращает результат at с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 412–415

```
414 Возвращает at(N)
```

<a id="sym-1763790"></a>

## boost::unordered::detail::foa::group15::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 433 · function

```
void boost::unordered::detail::foa::group15::initialize()
```

AST · строки 433–436

```
435 Вызывает vst1q_u8(reinterpret_cast<uint8_t*>(m),vdupq_n_u8(0))
```

<a id="sym-1763791"></a>

## boost::unordered::detail::foa::group15::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 438 · function

```
void boost::unordered::detail::foa::group15::set(std::size_t pos,std::size_t hash)
```

AST · строки 438–442

```
440 Вызывает BOOST_ASSERT(pos<N)
441 Записывает в at(pos) значение reduced_hash(hash)
```

<a id="sym-1763792"></a>

## boost::unordered::detail::foa::group15::set_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 444 · function

```
void boost::unordered::detail::foa::group15::set_sentinel()
```

AST · строки 444–447

```
446 Записывает в at(N-1) значение sentinel_
```

<a id="sym-1763793"></a>

## boost::unordered::detail::foa::group15::is_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 449 · function

```
bool boost::unordered::detail::foa::group15::is_sentinel(std::size_t pos) const
```

AST · строки 449–453

```
451 Вызывает BOOST_ASSERT(pos<N)
452 Возвращает pos==N-1&&at(N-1)==sentinel_
```

<a id="sym-1763794"></a>

## boost::unordered::detail::foa::group15::is_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 455 · function

```
bool boost::unordered::detail::foa::group15::is_sentinel(unsigned char * pc)
```

AST · строки 455–458

```
457 Возвращает *reinterpret_cast<slot_type*>(pc)==sentinel_
```

<a id="sym-1763795"></a>

## boost::unordered::detail::foa::group15::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 460 · function

```
void boost::unordered::detail::foa::group15::reset(std::size_t pos)
```

AST · строки 460–464

```
462 Вызывает BOOST_ASSERT(pos<N)
463 Записывает в at(pos) значение available_
```

<a id="sym-1763796"></a>

## boost::unordered::detail::foa::group15::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 466 · function

```
void boost::unordered::detail::foa::group15::reset(unsigned char * pc)
```

AST · строки 466–469

```
468 Записывает в *reinterpret_cast<slot_type*>(pc) значение available_
```

<a id="sym-1763797"></a>

## boost::unordered::detail::foa::group15::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 471 · function

```
int boost::unordered::detail::foa::group15::match(std::size_t hash) const
```

AST · строки 471–475

```
473 Возвращает simde_mm_movemask_epi8(vceqq_u8( load_metadata(),vdupq_n_u8(reduced_hash(hash))))&0x7FFF
```

<a id="sym-1763798"></a>

## boost::unordered::detail::foa::group15::is_not_overflowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 477 · function

```
bool boost::unordered::detail::foa::group15::is_not_overflowed(std::size_t hash) const
```

AST · строки 477–482

```
479 Объявляет — static constexpr unsigned char shift[]={1,2,4,8,16,32,64,128};
481 Возвращает !(overflow()&shift[hash%8])
```

<a id="sym-1763799"></a>

## boost::unordered::detail::foa::group15::mark_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 484 · function

```
void boost::unordered::detail::foa::group15::mark_overflow(std::size_t hash)
```

AST · строки 484–487

```
486 Обновляет overflow() операцией |= с static_cast<unsigned char>(1<<(hash%8))
```

<a id="sym-1763800"></a>

## boost::unordered::detail::foa::group15::maybe_caused_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 489 · function

```
bool boost::unordered::detail::foa::group15::maybe_caused_overflow(unsigned char * pc)
```

AST · строки 489–494

```
491 Объявляет — std::size_t pos=reinterpret_cast<uintptr_t>(pc)%sizeof(group15);
492 Объявляет — group15 *pg=reinterpret_cast<group15*>(pc-pos);
493 Возвращает !pg->is_not_overflowed(*pc)
```

<a id="sym-1763801"></a>

## boost::unordered::detail::foa::group15::match_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 496 · function

```
int boost::unordered::detail::foa::group15::match_available() const
```

AST · строки 496–500

```
498 Возвращает simde_mm_movemask_epi8(vceqq_u8( load_metadata(),vdupq_n_u8(0)))&0x7FFF
```

<a id="sym-1763802"></a>

## boost::unordered::detail::foa::group15::is_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 502 · function

```
bool boost::unordered::detail::foa::group15::is_occupied(std::size_t pos) const
```

AST · строки 502–506

```
504 Вызывает BOOST_ASSERT(pos<N)
505 Возвращает at(pos)!=available_
```

<a id="sym-1763803"></a>

## boost::unordered::detail::foa::group15::is_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 508 · function

```
bool boost::unordered::detail::foa::group15::is_occupied(unsigned char * pc)
```

AST · строки 508–511

```
510 Возвращает *reinterpret_cast<slot_type*>(pc)!=available_
```

<a id="sym-1763804"></a>

## boost::unordered::detail::foa::group15::match_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 513 · function

```
int boost::unordered::detail::foa::group15::match_occupied() const
```

AST · строки 513–517

```
515 Возвращает simde_mm_movemask_epi8(vcgtq_u8( load_metadata(),vdupq_n_u8(0)))&0x7FFF
```

<a id="sym-1763805"></a>

## boost::unordered::detail::foa::group15::load_metadata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 526 · function

```
uint8x16_t boost::unordered::detail::foa::group15::load_metadata() const
```

AST · строки 526–540

```
528 Ветка препроцессора — #if defined(BOOST_UNORDERED_THREAD_SANITIZER)
533   Объявляет — alignas(16) uint8_t data[16]={ m[ 0],m[ 1],m[ 2],m[ 3],m[ 4],m[ 5],m[ 6],m[ 7], m[ 8],m[ 9],m[10],m[11],m[12],m[13],m[14],m[15]};
536   Возвращает vld1q_u8(data)
537   Ветка препроцессора — #else
538     Возвращает vld1q_u8(reinterpret_cast<const uint8_t*>(m))
```

<a id="sym-1763806"></a>

## boost::unordered::detail::foa::group15::reduced_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 542 · function

```
unsigned char boost::unordered::detail::foa::group15::reduced_hash(std::size_t hash)
```

AST · строки 542–564

```
544 Объявляет — static constexpr unsigned char table[]={ 8,9,2,3,4,5,6,7,8,9,10,11,12,13,14,15, 16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31, 32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47, 48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63, 64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79, 80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95, 96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111, 112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127, 128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143, 144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159, 160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175, 176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191, 192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207, 208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223, 224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239, 240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255, };
563 Возвращает table[(unsigned char)hash]
```

<a id="sym-1763807"></a>

## boost::unordered::detail::foa::group15::simde_mm_movemask_epi8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 571 · function

```
int boost::unordered::detail::foa::group15::simde_mm_movemask_epi8(uint8x16_t a)
```

AST · строки 571–590

```
573 Объявляет — static constexpr uint8_t md[16]={ 1 << 0, 1 << 1, 1 << 2, 1 << 3, 1 << 4, 1 << 5, 1 << 6, 1 << 7, 1 << 0, 1 << 1, 1 << 2, 1 << 3, 1 << 4, 1 << 5, 1 << 6, 1 << 7, };
580 Объявляет — uint8x16_t masked=vandq_u8(vld1q_u8(md),a);
581 Объявляет — uint8x8x2_t tmp=vzip_u8(vget_low_u8(masked),vget_high_u8(masked));
582 Объявляет — uint16x8_t x=vreinterpretq_u16_u8(vcombine_u8(tmp.val[0],tmp.val[1]));
584 Ветка препроцессора — #if defined(__ARM_ARCH_ISA_A64)
585   Возвращает vaddvq_u16(x)
586   Ветка препроцессора — #else
587     Объявляет — uint64x2_t t64=vpaddlq_u32(vpaddlq_u16(x));
588     Возвращает int(vgetq_lane_u64(t64,0))+int(vgetq_lane_u64(t64,1))
```

<a id="sym-1763808"></a>

## boost::unordered::detail::foa::group15::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 592 · function

```
slot_type & boost::unordered::detail::foa::group15::at(std::size_t pos)
```

Возвращает результат индексирования m значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа m.

Границы Ctags · строки 592–595

```
594 Возвращает m[pos]
```

<a id="sym-1763809"></a>

## boost::unordered::detail::foa::group15::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 597 · function

```
const slot_type & boost::unordered::detail::foa::group15::at(std::size_t pos) const
```

Возвращает результат индексирования m значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа m.

Границы Ctags · строки 597–600

```
599 Возвращает m[pos]
```

<a id="sym-1763810"></a>

## boost::unordered::detail::foa::group15::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 602 · function

```
slot_type & boost::unordered::detail::foa::group15::overflow()
```

Возвращает результат at с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 602–605

```
604 Возвращает at(N)
```

<a id="sym-1763811"></a>

## boost::unordered::detail::foa::group15::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 607 · function

```
const slot_type & boost::unordered::detail::foa::group15::overflow() const
```

Возвращает результат at с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 607–610

```
609 Возвращает at(N)
```

<a id="sym-1763812"></a>

## boost::unordered::detail::foa::group15::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 629 · function

```
void boost::unordered::detail::foa::group15::initialize()
```

AST · строки 629–629

```
629 Записывает в m[0] значение 0
629 Записывает в m[1] значение 0
```

<a id="sym-1763813"></a>

## boost::unordered::detail::foa::group15::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 631 · function

```
void boost::unordered::detail::foa::group15::set(std::size_t pos,std::size_t hash)
```

AST · строки 631–635

```
633 Вызывает BOOST_ASSERT(pos<N)
634 Вызывает set_impl(pos,reduced_hash(hash))
```

<a id="sym-1763814"></a>

## boost::unordered::detail::foa::group15::set_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 637 · function

```
void boost::unordered::detail::foa::group15::set_sentinel()
```

Передаёт управление set_impl с аргументами N-1,sentinel_. Сам вызов записан как отдельная инструкция.

AST · строки 637–640

```
639 Вызывает set_impl(N-1,sentinel_)
```

<a id="sym-1763815"></a>

## boost::unordered::detail::foa::group15::is_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 642 · function

```
bool boost::unordered::detail::foa::group15::is_sentinel(std::size_t pos) const
```

AST · строки 642–650

```
644 Вызывает BOOST_ASSERT(pos<N)
645 Возвращает pos==N-1&& (m[0] & boost::uint64_t(0x4000400040004000ull))== boost::uint64_t(0x4000ull)&& (m[1] & boost::uint64_t(0x4000400040004000ull))==0
```

<a id="sym-1763816"></a>

## boost::unordered::detail::foa::group15::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 652 · function

```
void boost::unordered::detail::foa::group15::reset(std::size_t pos)
```

AST · строки 652–656

```
654 Вызывает BOOST_ASSERT(pos<N)
655 Вызывает set_impl(pos,available_)
```

<a id="sym-1763817"></a>

## boost::unordered::detail::foa::group15::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 658 · function

```
void boost::unordered::detail::foa::group15::reset(unsigned char * pc)
```

AST · строки 658–663

```
660 Объявляет — std::size_t pos=reinterpret_cast<uintptr_t>(pc)%sizeof(group15);
661 Обновляет pc операцией -= с pos
662 Вызывает reinterpret_cast<group15*>(pc)->reset(pos)
```

<a id="sym-1763818"></a>

## boost::unordered::detail::foa::group15::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 665 · function

```
int boost::unordered::detail::foa::group15::match(std::size_t hash) const
```

AST · строки 665–668

```
667 Возвращает match_impl(reduced_hash(hash))
```

<a id="sym-1763819"></a>

## boost::unordered::detail::foa::group15::is_not_overflowed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 670 · function

```
bool boost::unordered::detail::foa::group15::is_not_overflowed(std::size_t hash) const
```

AST · строки 670–673

```
672 Возвращает !(reinterpret_cast<const boost::uint16_t*>(m)[hash%8] & 0x8000u)
```

<a id="sym-1763820"></a>

## boost::unordered::detail::foa::group15::mark_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 675 · function

```
void boost::unordered::detail::foa::group15::mark_overflow(std::size_t hash)
```

AST · строки 675–678

```
677 Обновляет reinterpret_cast<boost::uint16_t*>(m)[hash%8] операцией |= с 0x8000u
```

<a id="sym-1763821"></a>

## boost::unordered::detail::foa::group15::maybe_caused_overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 680 · function

```
bool boost::unordered::detail::foa::group15::maybe_caused_overflow(unsigned char * pc)
```

AST · строки 680–687

```
682 Объявляет — std::size_t pos=reinterpret_cast<uintptr_t>(pc)%sizeof(group15);
683 Объявляет — group15 *pg=reinterpret_cast<group15*>(pc-pos);
684 Объявляет — boost::uint64_t x=((pg->m[0])>>pos)&0x000100010001ull;
685 Объявляет — boost::uint32_t y=narrow_cast<boost::uint32_t>(x|(x>>15)|(x>>30));
686 Возвращает !pg->is_not_overflowed(y)
```

<a id="sym-1763822"></a>

## boost::unordered::detail::foa::group15::match_available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 689 · function

```
int boost::unordered::detail::foa::group15::match_available() const
```

AST · строки 689–695

```
691 Объявляет — boost::uint64_t x=~(m[0]|m[1]);
692 Объявляет — boost::uint32_t y=static_cast<boost::uint32_t>(x&(x>>32));
693 Обновляет y операцией &= с y>>16
694 Возвращает y&0x7FFF
```

<a id="sym-1763823"></a>

## boost::unordered::detail::foa::group15::is_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 697 · function

```
bool boost::unordered::detail::foa::group15::is_occupied(std::size_t pos) const
```

AST · строки 697–702

```
699 Вызывает BOOST_ASSERT(pos<N)
700 Объявляет — boost::uint64_t x=m[0]|m[1];
701 Возвращает (x&(0x0001000100010001ull<<pos))!=0
```

<a id="sym-1763824"></a>

## boost::unordered::detail::foa::group15::match_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 704 · function

```
int boost::unordered::detail::foa::group15::match_occupied() const
```

AST · строки 704–710

```
706 Объявляет — boost::uint64_t x=m[0]|m[1];
707 Объявляет — boost::uint32_t y=narrow_cast<boost::uint32_t>(x|(x>>32));
708 Обновляет y операцией |= с y>>16
709 Возвращает y&0x7FFF
```

<a id="sym-1763825"></a>

## boost::unordered::detail::foa::group15::reduced_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 719 · function

```
unsigned char boost::unordered::detail::foa::group15::reduced_hash(std::size_t hash)
```

AST · строки 719–741

```
721 Объявляет — static constexpr unsigned char table[]={ 8,9,2,3,4,5,6,7,8,9,10,11,12,13,14,15, 16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31, 32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47, 48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63, 64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79, 80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95, 96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111, 112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127, 128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143, 144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159, 160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175, 176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191, 192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207, 208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223, 224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239, 240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255, };
740 Возвращает table[narrow_cast<unsigned char>(hash)]
```

<a id="sym-1763826"></a>

## boost::unordered::detail::foa::group15::set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 743 · function

```
void boost::unordered::detail::foa::group15::set_impl(std::size_t pos,std::size_t n)
```

AST · строки 743–748

```
745 Вызывает BOOST_ASSERT(n<256)
746 Вызывает set_impl(m[0],pos,n&0xFu)
747 Вызывает set_impl(m[1],pos,n>>4)
```

<a id="sym-1763827"></a>

## boost::unordered::detail::foa::group15::set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 750 · function

```
void boost::unordered::detail::foa::group15::set_impl(word_type & x,std::size_t pos,std::size_t n)
```

AST · строки 750–774

```
752 Объявляет — static constexpr boost::uint64_t mask[]= { 0x0000000000000000ull,0x0000000000000001ull,0x0000000000010000ull, 0x0000000000010001ull,0x0000000100000000ull,0x0000000100000001ull, 0x0000000100010000ull,0x0000000100010001ull,0x0001000000000000ull, 0x0001000000000001ull,0x0001000000010000ull,0x0001000000010001ull, 0x0001000100000000ull,0x0001000100000001ull,0x0001000100010000ull, 0x0001000100010001ull, };
761 Объявляет — static constexpr boost::uint64_t imask[]= { 0x0001000100010001ull,0x0001000100010000ull,0x0001000100000001ull, 0x0001000100000000ull,0x0001000000010001ull,0x0001000000010000ull, 0x0001000000000001ull,0x0001000000000000ull,0x0000000100010001ull, 0x0000000100010000ull,0x0000000100000001ull,0x0000000100000000ull, 0x0000000000010001ull,0x0000000000010000ull,0x0000000000000001ull, 0x0000000000000000ull, };
771 Вызывает BOOST_ASSERT(pos<16&&n<16)
772 Обновляет x операцией |= с mask[n]<<pos
773 Обновляет x операцией &= с ~(imask[n]<<pos)
```

<a id="sym-1763828"></a>

## boost::unordered::detail::foa::group15::match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 776 · function

```
int boost::unordered::detail::foa::group15::match_impl(std::size_t n) const
```

AST · строки 776–794

```
778 Объявляет — static constexpr boost::uint64_t mask[]= { 0x0000000000000000ull,0x000000000000ffffull,0x00000000ffff0000ull, 0x00000000ffffffffull,0x0000ffff00000000ull,0x0000ffff0000ffffull, 0x0000ffffffff0000ull,0x0000ffffffffffffull,0xffff000000000000ull, 0xffff00000000ffffull,0xffff0000ffff0000ull,0xffff0000ffffffffull, 0xffffffff00000000ull,0xffffffff0000ffffull,0xffffffffffff0000ull, 0xffffffffffffffffull, };
788 Вызывает BOOST_ASSERT(n<256)
789 Объявляет — boost::uint64_t x=m[0]^mask[n&0xFu];
790 Записывает в x значение ~((m[1]^mask[n>>4])|x)
791 Объявляет — boost::uint32_t y=static_cast<boost::uint32_t>(x&(x>>32));
792 Обновляет y операцией &= с y>>16
793 Возвращает y&0x7FFF
```

<a id="sym-1763829"></a>

## boost::unordered::detail::foa::pow2_size_policy::size_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 831 · function

```
std::size_t boost::unordered::detail::foa::pow2_size_policy::size_index(std::size_t n)
```

AST · строки 831–838

```
836 Возвращает sizeof(std::size_t)*CHAR_BIT- (n<=2?1:((std::size_t)(boost::core::bit_width(n-1))))
```

<a id="sym-1763830"></a>

## boost::unordered::detail::foa::pow2_size_policy::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 840 · function

```
std::size_t boost::unordered::detail::foa::pow2_size_policy::size(std::size_t size_index_)
```

AST · строки 840–843

```
842 Возвращает std::size_t(1)<<(sizeof(std::size_t)*CHAR_BIT-size_index_)
```

<a id="sym-1763831"></a>

## boost::unordered::detail::foa::pow2_size_policy::min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 845 · function

```
std::size_t boost::unordered::detail::foa::pow2_size_policy::min_size()
```

AST · строки 845–845

```
845 Возвращает 2
```

<a id="sym-1763832"></a>

## boost::unordered::detail::foa::pow2_size_policy::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 847 · function

```
std::size_t boost::unordered::detail::foa::pow2_size_policy::position(std::size_t hash,std::size_t size_index_)
```

AST · строки 847–850

```
849 Возвращает hash>>size_index_
```

<a id="sym-1763833"></a>

## boost::unordered::detail::foa::size_index_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 856 · function

```
std::size_t boost::unordered::detail::foa::size_index_for(std::size_t n)
```

Возвращает результат SizePolicy::size_index с аргументами n/Group::N+1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–860

```
859 Возвращает SizePolicy::size_index(n/Group::N+1)
```

<a id="sym-1763834"></a>

## boost::unordered::detail::foa::pow2_quadratic_prober::pow2_quadratic_prober

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 869 · function

```
boost::unordered::detail::foa::pow2_quadratic_prober::pow2_quadratic_prober(std::size_t pos_)
```

AST · строки 869–869

```
869 Инициализирует — :pos{pos_}
869 Пустое тело функции.
```

<a id="sym-1763835"></a>

## boost::unordered::detail::foa::pow2_quadratic_prober::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 871 · function

```
std::size_t boost::unordered::detail::foa::pow2_quadratic_prober::get() const
```

AST · строки 871–871

```
871 Возвращает pos
```

<a id="sym-1763836"></a>

## boost::unordered::detail::foa::pow2_quadratic_prober::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 872 · function

```
std::size_t boost::unordered::detail::foa::pow2_quadratic_prober::length() const
```

AST · строки 872–872

```
872 Возвращает step+1
```

<a id="sym-1763837"></a>

## boost::unordered::detail::foa::pow2_quadratic_prober::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 879 · function

```
bool boost::unordered::detail::foa::pow2_quadratic_prober::next(std::size_t mask)
```

AST · строки 879–884

```
881 Обновляет step операцией += с 1
882 Записывает в pos значение (pos+step)&mask
883 Возвращает step<=mask
```

<a id="sym-1763838"></a>

## boost::unordered::detail::foa::no_mix::mix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 901 · function

```
std::size_t boost::unordered::detail::foa::no_mix::mix(const Hash & h,const T & x)
```

Возвращает результат h с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает h(x)
```

<a id="sym-1763839"></a>

## boost::unordered::detail::foa::mulx_mix::mix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 910 · function

```
std::size_t boost::unordered::detail::foa::mulx_mix::mix(const Hash & h,const T & x)
```

AST · строки 910–913

```
912 Возвращает mulx(h(x))
```

<a id="sym-1763840"></a>

## boost::unordered::detail::foa::unchecked_countr_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 920 · function

```
unsigned int boost::unordered::detail::foa::unchecked_countr_zero(int x)
```

AST · строки 920–930

```
922 Ветка препроцессора — #if defined(BOOST_MSVC)
923   Объявляет — unsigned long r;
924   Вызывает _BitScanForward(&r,(unsigned long)x)
925   Возвращает (unsigned int)r
926   Ветка препроцессора — #else
927     Вызывает BOOST_UNORDERED_ASSUME(x!=0)
928     Возвращает (unsigned int)boost::core::countr_zero((unsigned int)x)
```

<a id="sym-1763841"></a>

## boost::unordered::detail::foa::dummy_groups

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 942 · function

```
Group * boost::unordered::detail::foa::dummy_groups()
```

AST с фрагментами · строки 942–957

```
952 Объявляет — static constexpr typename Group::dummy_group_type storage[Size]={typename Group::dummy_group_type(),};
955 Возвращает reinterpret_cast<Group*>( const_cast<typename Group::dummy_group_type*>(storage))
```

<a id="sym-1763842"></a>

## boost::unordered::detail::foa::to_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 963 · function

```
Ptr boost::unordered::detail::foa::to_pointer(Ptr2 p)
```

AST · строки 963–967

```
965 Если (!p)
965   Возвращает nullptr
966 Возвращает boost::pointer_traits<Ptr>::pointer_to(*p)
```

<a id="sym-1763843"></a>

## boost::unordered::detail::foa::to_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 970 · function

```
Ptr boost::unordered::detail::foa::to_pointer(Ptr p)
```

AST · строки 970–973

```
972 Возвращает p
```

<a id="sym-1763844"></a>

## boost::unordered::detail::foa::arrays_holder::arrays_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 978 · function

```
boost::unordered::detail::foa::arrays_holder::arrays_holder(const Arrays & arrays,const Allocator & al)
```

AST · строки 978–980

```
978 Инициализирует — : arrays_{arrays},al_{al}
980 Пустое тело функции.
```

<a id="sym-1763845"></a>

## boost::unordered::detail::foa::arrays_holder::arrays_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 983 · prototype

```
boost::unordered::detail::foa::arrays_holder::arrays_holder(arrays_holder const &)
```

Комментарий исходника

```
not defined but VS in pre-C++17 mode needs to see it for RVO
```

<a id="sym-1763846"></a>

## boost::unordered::detail::foa::arrays_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 984 · prototype

```
arrays_holder & boost::unordered::detail::foa::arrays_holder::operator =(arrays_holder const &)
```

Явное объявление · строки 984–984

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1763847"></a>

## boost::unordered::detail::foa::arrays_holder::~arrays_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 986 · function

```
boost::unordered::detail::foa::arrays_holder::~arrays_holder()
```

AST с фрагментами · строки 986–991

```
988 Если (!released_)
989   Вызывает arrays_.delete_(typename Arrays::allocator_type(al_),arrays_)
```

<a id="sym-1763848"></a>

## boost::unordered::detail::foa::arrays_holder::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 993 · function

```
const Arrays & boost::unordered::detail::foa::arrays_holder::release()
```

Границы Ctags · строки 993–997

```
995 Записывает в released_ значение true
996 Возвращает arrays_
```

<a id="sym-1763849"></a>

## boost::unordered::detail::foa::table_arrays::table_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1026 · function

```
boost::unordered::detail::foa::table_arrays::table_arrays(std::size_t gsi,std::size_t gsm,group_type_pointer pg,value_type_pointer pe)
```

AST · строки 1026–1029

```
1028 Инициализирует — : groups_size_index{gsi},groups_size_mask{gsm},groups_{pg},elements_{pe}
1029 Пустое тело функции.
```

<a id="sym-1763850"></a>

## boost::unordered::detail::foa::table_arrays::elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1031 · function

```
value_type * boost::unordered::detail::foa::table_arrays::elements() const
```

Возвращает результат boost::to_address с аргументами elements_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1031–1031

```
1031 Возвращает boost::to_address(elements_)
```

<a id="sym-1763851"></a>

## boost::unordered::detail::foa::table_arrays::groups

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1032 · function

```
group_type * boost::unordered::detail::foa::table_arrays::groups() const
```

Возвращает результат boost::to_address с аргументами groups_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1032–1032

```
1032 Возвращает boost::to_address(groups_)
```

<a id="sym-1763852"></a>

## boost::unordered::detail::foa::table_arrays::set_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1034 · function

```
void boost::unordered::detail::foa::table_arrays::set_arrays(table_arrays & arrays,allocator_type al,std::size_t n)
```

Возвращает результат set_arrays с аргументами  arrays,al,n,std::is_same<group_type*,group_type_pointer>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1038

```
1036 Возвращает set_arrays( arrays,al,n,std::is_same<group_type*,group_type_pointer>{})
```

<a id="sym-1763853"></a>

## boost::unordered::detail::foa::table_arrays::set_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1040 · function

```
void boost::unordered::detail::foa::table_arrays::set_arrays(table_arrays & arrays,allocator_type al,std::size_t,std::false_type)
```

AST · строки 1040–1065

```
1044 Операция — using storage_traits=boost::allocator_traits<allocator_type>;
1045 Объявляет — auto groups_size_index=arrays.groups_size_index;
1046 Объявляет — auto groups_size=size_policy::size(groups_size_index);
1048 Объявляет — auto sal=allocator_type(al);
1049 Записывает в arrays.elements_ значение storage_traits::allocate(sal,buffer_size(groups_size))
1055 Объявляет — auto p=reinterpret_cast<unsigned char*>(arrays.elements()+groups_size*N-1);
1056 Обновляет p операцией += с (uintptr_t(sizeof(group_type))- reinterpret_cast<uintptr_t>(p))%sizeof(group_type)
1058 Записывает в arrays.groups_ значение group_type_pointer_traits::pointer_to(*reinterpret_cast<group_type*>(p))
1061 Вызывает initialize_groups( arrays.groups(),groups_size, is_trivially_default_constructible<group_type>{})
1064 Вызывает arrays.groups()[groups_size-1].set_sentinel()
```

<a id="sym-1763854"></a>

## boost::unordered::detail::foa::table_arrays::set_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1067 · function

```
void boost::unordered::detail::foa::table_arrays::set_arrays(table_arrays & arrays,allocator_type al,std::size_t n,std::true_type)
```

AST · строки 1067–1077

```
1071 Если (!n)
1072   Записывает в arrays.groups_ значение dummy_groups<group_type,size_policy::min_size()>()
1074 Иначе
1075   Вызывает set_arrays(arrays,al,n,std::false_type{})
```

<a id="sym-1763855"></a>

## boost::unordered::detail::foa::table_arrays::new_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1079 · function

```
table_arrays boost::unordered::detail::foa::table_arrays::new_(allocator_type al,std::size_t n)
```

AST · строки 1079–1087

```
1081 Объявляет — auto groups_size_index=size_index_for<group_type,size_policy>(n);
1082 Объявляет — auto groups_size=size_policy::size(groups_size_index);
1083 Объявляет — table_arrays arrays{groups_size_index,groups_size-1,nullptr,nullptr};
1085 Вызывает set_arrays(arrays,al,n)
1086 Возвращает arrays
```

<a id="sym-1763856"></a>

## boost::unordered::detail::foa::table_arrays::delete_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1089 · function

```
void boost::unordered::detail::foa::table_arrays::delete_(allocator_type al,table_arrays & arrays)
```

AST · строки 1089–1098

```
1091 Операция — using storage_traits=boost::allocator_traits<allocator_type>;
1093 Объявляет — auto sal=allocator_type(al);
1094 Если (arrays.elements())
1095   Вызывает storage_traits::deallocate( sal,arrays.elements_,buffer_size(arrays.groups_size_mask+1))
```

<a id="sym-1763857"></a>

## boost::unordered::detail::foa::table_arrays::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1102 · function

```
std::size_t boost::unordered::detail::foa::table_arrays::buffer_size(std::size_t groups_size)
```

AST · строки 1102–1112

```
1104 Объявляет — auto buffer_bytes= /* space for elements (we subtract 1 because of the sentinel) */ sizeof(value_type)*(groups_size*N-1)+ /* space for groups + padding for group alignment */ sizeof(group_type)*(groups_size+1)-1;
1111 Возвращает (buffer_bytes+sizeof(value_type)-1)/sizeof(value_type)
```

<a id="sym-1763858"></a>

## boost::unordered::detail::foa::table_arrays::initialize_groups

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1114 · function

```
void boost::unordered::detail::foa::table_arrays::initialize_groups(group_type * pg,std::size_t size,std::true_type)
```

AST · строки 1114–1125

```
1123 Вызывает std::memset( reinterpret_cast<unsigned char*>(pg),0,sizeof(group_type)*size)
```

<a id="sym-1763859"></a>

## boost::unordered::detail::foa::table_arrays::initialize_groups

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1127 · function

```
void boost::unordered::detail::foa::table_arrays::initialize_groups(group_type * pg,std::size_t size,std::false_type)
```

AST · строки 1127–1131

```
1130 Цикл с условием — while(size--!=0)
1130   Операция — ::new (pg++) group_type()
```

<a id="sym-1763860"></a>

## boost::unordered::detail::foa::if_constexpr_void_else::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1187 · function

```
void boost::unordered::detail::foa::if_constexpr_void_else::operator ()() const
```

AST · строки 1187–1187

```
1187 Пустое тело функции.
```

<a id="sym-1763861"></a>

## boost::unordered::detail::foa::if_constexpr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1190 · function

```
void boost::unordered::detail::foa::if_constexpr(F f,G g={})
```

AST · строки 1190–1193

```
1192 Вызывает std::get<B?0:1>(std::forward_as_tuple(f,g))()
```

<a id="sym-1763862"></a>

## boost::unordered::detail::foa::copy_assign_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1196 · function

```
void boost::unordered::detail::foa::copy_assign_if(T & x,const T & y)
```

Выполняет присваивание x из y. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1196–1196

```
1196 Записывает в x значение y
```

<a id="sym-1763863"></a>

## boost::unordered::detail::foa::copy_assign_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1199 · function

```
void boost::unordered::detail::foa::copy_assign_if(T &,const T &)
```

AST · строки 1199–1199

```
1199 Пустое тело функции.
```

<a id="sym-1763864"></a>

## boost::unordered::detail::foa::move_assign_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1202 · function

```
void boost::unordered::detail::foa::move_assign_if(T & x,T & y)
```

AST · строки 1202–1202

```
1202 Записывает в x значение std::move(y)
```

<a id="sym-1763865"></a>

## boost::unordered::detail::foa::move_assign_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1205 · function

```
void boost::unordered::detail::foa::move_assign_if(T &,T &)
```

AST · строки 1205–1205

```
1205 Пустое тело функции.
```

<a id="sym-1763866"></a>

## boost::unordered::detail::foa::swap_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1208 · function

```
void boost::unordered::detail::foa::swap_if(T & x,T & y)
```

AST · строки 1208–1208

```
1208 Объявляет — using std::swap;
1208 Вызывает swap(x,y)
```

<a id="sym-1763867"></a>

## boost::unordered::detail::foa::swap_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1211 · function

```
void boost::unordered::detail::foa::swap_if(T &,T &)
```

AST · строки 1211–1211

```
1211 Пустое тело функции.
```

<a id="sym-1763868"></a>

## boost::unordered::detail::foa::alloc_has_construct::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1238 · prototype

```
decltype(std::declval<Allocator2 &> ().construct (std::declval<Ptr> (),std::declval<Args &&> ()...),std::true_type{} ) boost::unordered::detail::foa::alloc_has_construct::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763869"></a>

## boost::unordered::detail::foa::alloc_has_construct::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1240 · prototype

```
std::false_type boost::unordered::detail::foa::alloc_has_construct::check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1763870"></a>

## boost::unordered::detail::foa::table_locator::table_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1263 · prototype

```
boost::unordered::detail::foa::table_locator::table_locator()
```

Явное объявление · строки 1263–1263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1763871"></a>

## boost::unordered::detail::foa::table_locator::table_locator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1264 · function

```
boost::unordered::detail::foa::table_locator::table_locator(Group * pg_,unsigned int n_,Element * p_)
```

AST · строки 1264–1264

```
1264 Инициализирует — :pg{pg_},n{n_},p{p_}
1264 Пустое тело функции.
```

<a id="sym-1763872"></a>

## boost::unordered::detail::foa::table_locator::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1266 · function

```
boost::unordered::detail::foa::table_locator::operator bool() const
```

Результат определяет оператор != для левого операнда p и правого операнда nullptr.

Границы Ctags · строки 1266–1266

```
1266 Возвращает p!=nullptr
```

<a id="sym-1763873"></a>

## boost::unordered::detail::foa::alloc_cted_insert_type::alloc_cted_insert_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1293 · function

```
boost::unordered::detail::foa::alloc_cted_insert_type::alloc_cted_insert_type(const Allocator & al_,Args &&...args)
```

AST · строки 1293–1295

```
1293 Инициализирует — :val{al_,std::forward<Args>(args)...}
1294 Пустое тело функции.
```

<a id="sym-1763874"></a>

## boost::unordered::detail::foa::alloc_cted_insert_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1297 · function

```
insert_type & boost::unordered::detail::foa::alloc_cted_insert_type::value()
```

Возвращает результат val.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1297–1297

```
1297 Возвращает val.value()
```

<a id="sym-1763875"></a>

## boost::unordered::detail::foa::alloc_make_insert_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1302 · function

```
alloc_cted_insert_type<TypePolicy,Allocator,Args...> boost::unordered::detail::foa::alloc_make_insert_type(const Allocator & al,Args &&...args)
```

AST · строки 1302–1305

```
1304 Возвращает {al,std::forward<Args>(args)...}
```

<a id="sym-1763876"></a>

## boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::alloc_cted_or_fwded_key_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1315 · function

```
boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::alloc_cted_or_fwded_key_type(const Allocator & al_,KFwdRef k)
```

AST · строки 1315–1318

```
1316 Инициализирует — : val(al_, std::forward<KFwdRef>(k))
1317 Пустое тело функции.
```

<a id="sym-1763877"></a>

## boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::move_or_fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1320 · function

```
key_type && boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::move_or_fwd()
```

Границы Ctags · строки 1320–1320

```
1320 Возвращает std::move(val.value())
```

<a id="sym-1763878"></a>

## boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::BOOST_UNORDERED_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1329 · prototype

```
boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::BOOST_UNORDERED_STATIC_ASSERT(std::is_reference<KFwdRef>::value)
```

[Одноимённые определения макроса](macros.md#macro-153)

Комментарий исходника

```
This specialization acts as a forwarding-reference wrapper
```

<a id="sym-1763879"></a>

## boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::alloc_cted_or_fwded_key_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1333 · function

```
boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::alloc_cted_or_fwded_key_type(const Allocator &,KFwdRef k)
```

AST · строки 1333–1336

```
1334 Инициализирует — : ref(std::forward<KFwdRef>(k))
1335 Пустое тело функции.
```

<a id="sym-1763880"></a>

## boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::move_or_fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1338 · function

```
KFwdRef boost::unordered::detail::foa::alloc_cted_or_fwded_key_type::move_or_fwd()
```

AST · строки 1338–1338

```
1338 Возвращает std::forward<KFwdRef>(ref)
```

<a id="sym-1763881"></a>

## boost::unordered::detail::foa::table_core::table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1467 · function

```
boost::unordered::detail::foa::table_core::table_core(std::size_t n=default_bucket_count,const Hash & h_=Hash (),const Pred & pred_=Pred (),const Allocator & al_=Allocator ())
```

AST · строки 1467–1473

```
1469 Инициализирует — : hash_base{empty_init,h_},pred_base{empty_init,pred_}, allocator_base{empty_init,al_},arrays(new_arrays(n)), size_ctrl{initial_max_load(),0}
1473 Пустое тело функции.
```

<a id="sym-1763882"></a>

## boost::unordered::detail::foa::table_core::table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1484 · function

```
boost::unordered::detail::foa::table_core::table_core(Hash && h_,Pred && pred_,Allocator && al_,ArraysFn arrays_fn,const size_ctrl_type & size_ctrl_)
```

AST · строки 1484–1491

```
1486 Инициализирует — : hash_base{empty_init,std::move(h_)}, pred_base{empty_init,std::move(pred_)}, allocator_base{empty_init,std::move(al_)}, arrays(arrays_fn()),size_ctrl(size_ctrl_)
1491 Пустое тело функции.
```

<a id="sym-1763883"></a>

## boost::unordered::detail::foa::table_core::table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1493 · function

```
boost::unordered::detail::foa::table_core::table_core(const table_core & x)
```

AST · строки 1493–1494

```
1493 Инициализирует — : table_core{x,alloc_traits::select_on_container_copy_construction(x.al())}
1494 Пустое тело функции.
```

<a id="sym-1763884"></a>

## boost::unordered::detail::foa::table_core::table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1497 · function

```
boost::unordered::detail::foa::table_core::table_core(table_core && x,arrays_holder_type && ah,ArraysFn arrays_fn)
```

AST · строки 1497–1506

```
1497 Инициализирует — : table_core( std::move(x.h()),std::move(x.pred()),std::move(x.al()), arrays_fn,x.size_ctrl)
1502 Записывает в x.arrays значение ah.release()
1503 Записывает в x.size_ctrl.ml значение x.initial_max_load()
1504 Записывает в x.size_ctrl.size значение 0
1505 Вызывает BOOST_UNORDERED_SWAP_STATS(cstats,x.cstats)
```

<a id="sym-1763885"></a>

## boost::unordered::detail::foa::table_core::__anone212ea470102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1515 · function

```
boost::unordered::detail::foa::table_core::__anone212ea470102
```

Лямбда AST · строки 1515–1515

```
1515 Захват лямбды — [&x]
1515 Возвращает x.arrays
```

<a id="sym-1763886"></a>

## boost::unordered::detail::foa::table_core::table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1508 · function

```
boost::unordered::detail::foa::table_core::table_core(table_core && x)
```

AST · строки 1508–1516

```
1513 Инициализирует — : table_core{ std::move(x),x.make_empty_arrays(),[&x]{return x.arrays;}}
1516 Пустое тело функции.
```

<a id="sym-1763887"></a>

## boost::unordered::detail::foa::table_core::table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1518 · function

```
boost::unordered::detail::foa::table_core::table_core(const table_core & x,const Allocator & al_)
```

AST · строки 1518–1522

```
1518 Инициализирует — : table_core{std::size_t(std::ceil(float(x.size())/mlf)),x.h(),x.pred(),al_}
1521 Вызывает copy_elements_from(x)
```

<a id="sym-1763888"></a>

## boost::unordered::detail::foa::table_core::table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1524 · function

```
boost::unordered::detail::foa::table_core::table_core(table_core && x,const Allocator & al_)
```

AST · строки 1524–1546

```
1524 Инициализирует — : table_core{std::move(x.h()),std::move(x.pred()),al_}
1527 Если (al()==x.al())
1528   Объявляет — using std::swap;
1529   Вызывает swap(arrays,x.arrays)
1530   Вызывает swap(size_ctrl,x.size_ctrl)
1531   Вызывает BOOST_UNORDERED_SWAP_STATS(cstats,x.cstats)
1533 Иначе
1534   Вызывает reserve(x.size())
1535   Объявляет — clear_on_exit c{x};
1536   Операция — (void)c
1537   Вызывает BOOST_UNORDERED_RESET_STATS_OF(x)
1542   Вызывает x.for_all_elements([this](element_type* p){ unchecked_insert(type_policy::move(type_policy::value_from(*p))); })
```

<a id="sym-1763889"></a>

## boost::unordered::detail::foa::table_core::table_core::__anone212ea470202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1542 · function

```
boost::unordered::detail::foa::table_core::table_core::__anone212ea470202(element_type* p)
```

Лямбда AST · строки 1542–1544

```
1542 Захват лямбды — [this]
1543 Вызывает unchecked_insert(type_policy::move(type_policy::value_from(*p)))
```

<a id="sym-1763890"></a>

## boost::unordered::detail::foa::table_core::~table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1548 · function

```
boost::unordered::detail::foa::table_core::~table_core()
```

AST · строки 1548–1554

```
1550 Вызывает for_all_elements([this](element_type* p){ destroy_element(p); })
1553 Вызывает delete_arrays(arrays)
```

<a id="sym-1763891"></a>

## boost::unordered::detail::foa::table_core::~table_core::__anone212ea470302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1550 · function

```
boost::unordered::detail::foa::table_core::~table_core::__anone212ea470302(element_type* p)
```

Лямбда AST · строки 1550–1552

```
1550 Захват лямбды — [this]
1551 Вызывает destroy_element(p)
```

<a id="sym-1763892"></a>

## boost::unordered::detail::foa::table_core::initial_max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1556 · function

```
std::size_t boost::unordered::detail::foa::table_core::initial_max_load() const
```

AST · строки 1556–1567

```
1558 Объявляет — static constexpr std::size_t small_capacity=2*N-1;
1560 Объявляет — auto capacity_=capacity();
1561 Если (capacity_<=small_capacity)
1562   Возвращает capacity_
1564 Иначе
1565   Возвращает (std::size_t)(mlf*(float)(capacity_))
```

<a id="sym-1763893"></a>

## boost::unordered::detail::foa::table_core::make_empty_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1569 · function

```
arrays_holder_type boost::unordered::detail::foa::table_core::make_empty_arrays() const
```

Возвращает результат make_arrays с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1569–1572

```
1571 Возвращает make_arrays(0)
```

<a id="sym-1763894"></a>

## boost::unordered::detail::foa::table_core::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1574 · function

```
table_core & boost::unordered::detail::foa::table_core::operator =(const table_core & x)
```

Границы Ctags с фрагментами · строки 1574–1612

```
1576 Вызывает BOOST_UNORDERED_STATIC_ASSERT_HASH_PRED(Hash, Pred)
1578 Объявляет — static constexpr auto pocca= alloc_traits::propagate_on_container_copy_assignment::value;
1581 Если (this!=std::addressof(x))
1585   Объявляет — hasher tmp_h=x.h();
1586   Объявляет — key_equal tmp_p=x.pred();
1588   Вызывает clear()
1594   Объявляет — using std::swap;
1595   Вызывает swap(h(),tmp_h)
1596   Вызывает swap(pred(),tmp_p)
1598   Вызывает if_constexpr<pocca>([&,this]{ if(al()!=x.al()){ auto ah=x.make_arrays(std::size_t(std::ceil(float(x.size())/mlf))); delete_arrays(arrays); arrays=ah.release(); size_ctrl.ml=initial_max_load(); } copy_assign_if<pocca>(al(),x.al()); })
1608   Вызывает noshrink_reserve(x.size())
1609   Вызывает copy_elements_from(x)
1611 Возвращает *this
```

<a id="sym-1763895"></a>

## boost::unordered::detail::foa::table_core::operator =::__anone212ea470402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1598 · function

```
boost::unordered::detail::foa::table_core::operator =::__anone212ea470402
```

Лямбда AST · строки 1598–1606

```
1598 Захват лямбды — [&,this]
1599 Если (al()!=x.al())
1600   Объявляет — auto ah=x.make_arrays(std::size_t(std::ceil(float(x.size())/mlf)));
1601   Вызывает delete_arrays(arrays)
1602   Записывает в arrays значение ah.release()
1603   Записывает в size_ctrl.ml значение initial_max_load()
1605 Вызывает copy_assign_if<pocca>(al(),x.al())
```

<a id="sym-1763896"></a>

## boost::unordered::detail::foa::table_core::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1619 · function

```
table_core & boost::unordered::detail::foa::table_core::operator =(table_core && x)
```

Границы Ctags с фрагментами · строки 1619–1678

```
1624 Вызывает BOOST_UNORDERED_STATIC_ASSERT_HASH_PRED(Hash, Pred)
1626 Объявляет — static constexpr auto pocma= alloc_traits::propagate_on_container_move_assignment::value;
1629 Если (this!=std::addressof(x))
1640   Объявляет — using std::swap;
1642   Вызывает clear()
1644   Если (pocma||al()==x.al())
1645     Объявляет — auto ah=x.make_empty_arrays();
1646     Вызывает swap(h(),x.h())
1647     Вызывает swap(pred(),x.pred())
1648     Вызывает delete_arrays(arrays)
1649     Вызывает move_assign_if<pocma>(al(),x.al())
1650     Записывает в arrays значение x.arrays
1651     Записывает в size_ctrl.ml значение std::size_t(x.size_ctrl.ml)
1652     Записывает в size_ctrl.size значение std::size_t(x.size_ctrl.size)
1653     Вызывает BOOST_UNORDERED_COPY_STATS(cstats,x.cstats)
1654     Записывает в x.arrays значение ah.release()
1655     Записывает в x.size_ctrl.ml значение x.initial_max_load()
1656     Записывает в x.size_ctrl.size значение 0
1657     Вызывает BOOST_UNORDERED_RESET_STATS_OF(x)
1659   Иначе
1660     Вызывает swap(h(),x.h())
1661     Вызывает swap(pred(),x.pred())
1664     Вызывает noshrink_reserve(x.size())
1665     Объявляет — clear_on_exit c{x};
1666     Операция — (void)c
1667     Вызывает BOOST_UNORDERED_RESET_STATS_OF(x)
1672     Вызывает x.for_all_elements([this](element_type* p){ unchecked_insert(type_policy::move(type_policy::value_from(*p))); })
1677 Возвращает *this
```

<a id="sym-1763897"></a>

## boost::unordered::detail::foa::table_core::operator =::__anone212ea470502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1672 · function

```
boost::unordered::detail::foa::table_core::operator =::__anone212ea470502(element_type* p)
```

Лямбда AST · строки 1672–1674

```
1672 Захват лямбды — [this]
1673 Вызывает unchecked_insert(type_policy::move(type_policy::value_from(*p)))
```

<a id="sym-1763898"></a>

## boost::unordered::detail::foa::table_core::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1684 · function

```
allocator_type boost::unordered::detail::foa::table_core::get_allocator() const
```

Возвращает результат al без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1684–1684

```
1684 Возвращает al()
```

<a id="sym-1763899"></a>

## boost::unordered::detail::foa::table_core::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1686 · function

```
bool boost::unordered::detail::foa::table_core::empty() const
```

AST · строки 1686–1686

```
1686 Возвращает size()==0
```

<a id="sym-1763900"></a>

## boost::unordered::detail::foa::table_core::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1687 · function

```
std::size_t boost::unordered::detail::foa::table_core::size() const
```

AST · строки 1687–1687

```
1687 Возвращает size_ctrl.size
```

<a id="sym-1763901"></a>

## boost::unordered::detail::foa::table_core::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1688 · function

```
std::size_t boost::unordered::detail::foa::table_core::max_size() const
```

AST · строки 1688–1688

```
1688 Возвращает SIZE_MAX
```

<a id="sym-1763902"></a>

## boost::unordered::detail::foa::table_core::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1691 · function

```
BOOST_FORCEINLINE void boost::unordered::detail::foa::table_core::erase(group_type * pg,unsigned int pos,element_type * p)
```

AST · строки 1691–1695

```
1693 Вызывает destroy_element(p)
1694 Вызывает recover_slot(pg,pos)
```

<a id="sym-1763903"></a>

## boost::unordered::detail::foa::table_core::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1698 · function

```
BOOST_FORCEINLINE void boost::unordered::detail::foa::table_core::erase(unsigned char * pc,element_type * p)
```

AST · строки 1698–1702

```
1700 Вызывает destroy_element(p)
1701 Вызывает recover_slot(pc)
```

<a id="sym-1763904"></a>

## boost::unordered::detail::foa::table_core::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1705 · function

```
BOOST_FORCEINLINE locator boost::unordered::detail::foa::table_core::find(const Key & x) const
```

AST · строки 1705–1709

```
1707 Объявляет — auto hash=hash_for(x);
1708 Возвращает find(x,position_for(hash),hash)
```

<a id="sym-1763905"></a>

## boost::unordered::detail::foa::table_core::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1718 · function

```
BOOST_FORCEINLINE locator boost::unordered::detail::foa::table_core::find(const Key & x,std::size_t pos0,std::size_t hash) const
```

AST · строки 1718–1753

```
1721 Вызывает BOOST_UNORDERED_STATS_COUNTER(num_cmps)
1722 Объявляет — prober pb(pos0);
1723 Тело цикла — do
1724   Объявляет — auto pos=pb.get();
1725   Объявляет — auto pg=arrays.groups()+pos;
1726   Объявляет — auto mask=pg->match(hash);
1727   Если (mask)
1728     Объявляет — auto elements=arrays.elements();
1729     Вызывает BOOST_UNORDERED_ASSUME(elements!=nullptr)
1730     Объявляет — auto p=elements+pos*N;
1731     Вызывает BOOST_UNORDERED_PREFETCH_ELEMENTS(p,N)
1732     Тело цикла — do
1733       Вызывает BOOST_UNORDERED_INCREMENT_STATS_COUNTER(num_cmps)
1734       Объявляет — auto n=unchecked_countr_zero(mask);
1735       Если (BOOST_LIKELY(bool(pred()(x,key_from(p[n])))))
1736         Вызывает BOOST_UNORDERED_ADD_STATS( cstats.successful_lookup,(pb.length(),num_cmps))
1738         Возвращает {pg,n,p+n}
1740       Обновляет mask операцией &= с mask-1
1732     Условие продолжения — (mask)
1743   Если (BOOST_LIKELY(pg->is_not_overflowed(hash)))
1744     Вызывает BOOST_UNORDERED_ADD_STATS( cstats.unsuccessful_lookup,(pb.length(),num_cmps))
1746     Возвращает {}
1723 Условие продолжения — (BOOST_LIKELY(pb.next(arrays.groups_size_mask)))
1750 Вызывает BOOST_UNORDERED_ADD_STATS( cstats.unsuccessful_lookup,(pb.length(),num_cmps))
1752 Возвращает {}
```

<a id="sym-1763906"></a>

## boost::unordered::detail::foa::table_core::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1759 · function

```
void boost::unordered::detail::foa::table_core::swap(table_core & x)
```

AST с фрагментами · строки 1759–1782

```
1764 Вызывает BOOST_UNORDERED_STATIC_ASSERT_HASH_PRED(Hash, Pred)
1766 Объявляет — static constexpr auto pocs= alloc_traits::propagate_on_container_swap::value;
1769 Объявляет — using std::swap;
1770 Вызывает if_constexpr<pocs>([&,this]{ swap_if<pocs>(al(),x.al()); }, [&,this]{ /* else */ BOOST_ASSERT(al()==x.al()); (void)this; /* makes sure captured this is used */ })
1778 Вызывает swap(h(),x.h())
1779 Вызывает swap(pred(),x.pred())
1780 Вызывает swap(arrays,x.arrays)
1781 Вызывает swap(size_ctrl,x.size_ctrl)
```

<a id="sym-1763907"></a>

## boost::unordered::detail::foa::table_core::swap::__anone212ea470602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1770 · function

```
boost::unordered::detail::foa::table_core::swap::__anone212ea470602
```

Лямбда AST · строки 1770–1772

```
1770 Захват лямбды — [&,this]
1771 Вызывает swap_if<pocs>(al(),x.al())
```

<a id="sym-1763908"></a>

## boost::unordered::detail::foa::table_core::swap::__anone212ea470702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1773 · function

```
boost::unordered::detail::foa::table_core::swap::__anone212ea470702
```

Лямбда AST · строки 1773–1776

```
1773 Захват лямбды — [&,this]
1774 Вызывает BOOST_ASSERT(al()==x.al())
1775 Операция — (void)this
```

<a id="sym-1763909"></a>

## boost::unordered::detail::foa::table_core::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1784 · function

```
void boost::unordered::detail::foa::table_core::clear()
```

AST · строки 1784–1802

```
1786 Объявляет — auto p=arrays.elements();
1787 Если (p)
1788   Цикл — for(auto pg=arrays.groups(),last=pg+arrays.groups_size_mask+1; pg!=last;++pg,p+=N)
1790     Объявляет — auto mask=match_really_occupied(pg,last);
1791     Цикл с условием — while(mask)
1792       Вызывает destroy_element(p+unchecked_countr_zero(mask))
1793       Обновляет mask операцией &= с mask-1
1796     Вызывает pg->initialize()
1798   Вызывает arrays.groups()[arrays.groups_size_mask].set_sentinel()
1799   Записывает в size_ctrl.ml значение initial_max_load()
1800   Записывает в size_ctrl.size значение 0
```

<a id="sym-1763910"></a>

## boost::unordered::detail::foa::table_core::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1804 · function

```
hasher boost::unordered::detail::foa::table_core::hash_function() const
```

Возвращает результат h без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1804–1804

```
1804 Возвращает h()
```

<a id="sym-1763911"></a>

## boost::unordered::detail::foa::table_core::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1805 · function

```
key_equal boost::unordered::detail::foa::table_core::key_eq() const
```

Возвращает результат pred без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1805–1805

```
1805 Возвращает pred()
```

<a id="sym-1763912"></a>

## boost::unordered::detail::foa::table_core::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1807 · function

```
std::size_t boost::unordered::detail::foa::table_core::capacity() const
```

AST · строки 1807–1810

```
1809 Возвращает arrays.elements()?(arrays.groups_size_mask+1)*N-1:0
```

<a id="sym-1763913"></a>

## boost::unordered::detail::foa::table_core::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1812 · function

```
float boost::unordered::detail::foa::table_core::load_factor() const
```

AST · строки 1812–1816

```
1814 Если (capacity()==0)
1814   Возвращает 0
1815 Иначе
1815   Возвращает float(size())/float(capacity())
```

<a id="sym-1763914"></a>

## boost::unordered::detail::foa::table_core::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1818 · function

```
float boost::unordered::detail::foa::table_core::max_load_factor() const
```

AST · строки 1818–1818

```
1818 Возвращает mlf
```

<a id="sym-1763915"></a>

## boost::unordered::detail::foa::table_core::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1820 · function

```
std::size_t boost::unordered::detail::foa::table_core::max_load() const
```

AST · строки 1820–1820

```
1820 Возвращает size_ctrl.ml
```

<a id="sym-1763916"></a>

## boost::unordered::detail::foa::table_core::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1822 · function

```
void boost::unordered::detail::foa::table_core::rehash(std::size_t n)
```

AST · строки 1822–1829

```
1824 Объявляет — auto m=size_t(std::ceil(float(size())/mlf));
1825 Если (m>n)
1825   Записывает в n значение m
1826 Если (n)
1826   Записывает в n значение capacity_for(n)
1828 Если (n!=capacity())
1828   Вызывает unchecked_rehash(n)
```

<a id="sym-1763917"></a>

## boost::unordered::detail::foa::table_core::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1831 · function

```
void boost::unordered::detail::foa::table_core::reserve(std::size_t n)
```

AST · строки 1831–1834

```
1833 Вызывает rehash(std::size_t(std::ceil(float(n)/mlf)))
```

<a id="sym-1763918"></a>

## boost::unordered::detail::foa::table_core::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1837 · function

```
stats boost::unordered::detail::foa::table_core::get_stats() const
```

AST · строки 1837–1858

```
1839 Объявляет — auto insertion=cstats.insertion.get_summary();
1840 Объявляет — auto successful_lookup=cstats.successful_lookup.get_summary();
1841 Объявляет — auto unsuccessful_lookup=cstats.unsuccessful_lookup.get_summary();
1842 Возвращает { { insertion.count, insertion.sequence_summary[0] }, { successful_lookup.count, successful_lookup.sequence_summary[0], successful_lookup.sequence_summary[1] }, { unsuccessful_lookup.count, unsuccessful_lookup.sequence_summary[0], unsuccessful_lookup.sequence_summary[1] }, }
```

<a id="sym-1763919"></a>

## boost::unordered::detail::foa::table_core::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1860 · function

```
void boost::unordered::detail::foa::table_core::reset_stats()
```

AST · строки 1860–1865

```
1862 Вызывает cstats.insertion.reset()
1863 Вызывает cstats.successful_lookup.reset()
1864 Вызывает cstats.unsuccessful_lookup.reset()
```

<a id="sym-1763920"></a>

## boost::unordered::detail::foa::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1868 · function

```
bool boost::unordered::detail::foa::operator ==(const table_core & x,const table_core & y)
```

AST · строки 1868–1878

```
1870 Возвращает x.size()==y.size()&& x.for_all_elements_while([&](element_type* p){ auto loc=y.find(key_from(*p)); return loc&& const_cast<const value_type&>(type_policy::value_from(*p))== const_cast<const value_type&>(type_policy::value_from(*loc.p)); })
```

<a id="sym-1763921"></a>

## boost::unordered::detail::foa::table_core::operator ==::__anone212ea470802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1872 · function

```
boost::unordered::detail::foa::table_core::operator ==::__anone212ea470802(element_type* p)
```

Лямбда AST · строки 1872–1877

```
1872 Захват лямбды — [&]
1873 Объявляет — auto loc=y.find(key_from(*p));
1874 Возвращает loc&& const_cast<const value_type&>(type_policy::value_from(*p))== const_cast<const value_type&>(type_policy::value_from(*loc.p))
```

<a id="sym-1763922"></a>

## boost::unordered::detail::foa::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1880 · function

```
bool boost::unordered::detail::foa::operator !=(const table_core & x,const table_core & y)
```

AST · строки 1880–1883

```
1882 Возвращает !(x==y)
```

<a id="sym-1763923"></a>

## boost::unordered::detail::foa::table_core::clear_on_exit::~clear_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1887 · function

```
boost::unordered::detail::foa::table_core::clear_on_exit::~clear_on_exit()
```

Передаёт управление x.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1887–1887

```
1887 Вызывает x.clear()
```

<a id="sym-1763924"></a>

## boost::unordered::detail::foa::table_core::h

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1891 · function

```
Hash & boost::unordered::detail::foa::table_core::h()
```

Возвращает результат hash_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1891–1891

```
1891 Возвращает hash_base::get()
```

<a id="sym-1763925"></a>

## boost::unordered::detail::foa::table_core::h

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1892 · function

```
const Hash & boost::unordered::detail::foa::table_core::h() const
```

Возвращает результат hash_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1892–1892

```
1892 Возвращает hash_base::get()
```

<a id="sym-1763926"></a>

## boost::unordered::detail::foa::table_core::pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1893 · function

```
Pred & boost::unordered::detail::foa::table_core::pred()
```

Возвращает результат pred_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1893–1893

```
1893 Возвращает pred_base::get()
```

<a id="sym-1763927"></a>

## boost::unordered::detail::foa::table_core::pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1894 · function

```
const Pred & boost::unordered::detail::foa::table_core::pred() const
```

Возвращает результат pred_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1894–1894

```
1894 Возвращает pred_base::get()
```

<a id="sym-1763928"></a>

## boost::unordered::detail::foa::table_core::al

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1895 · function

```
Allocator & boost::unordered::detail::foa::table_core::al()
```

Возвращает результат allocator_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1895–1895

```
1895 Возвращает allocator_base::get()
```

<a id="sym-1763929"></a>

## boost::unordered::detail::foa::table_core::al

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1896 · function

```
const Allocator & boost::unordered::detail::foa::table_core::al() const
```

Возвращает результат allocator_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1896–1896

```
1896 Возвращает allocator_base::get()
```

<a id="sym-1763930"></a>

## boost::unordered::detail::foa::table_core::construct_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1899 · function

```
void boost::unordered::detail::foa::table_core::construct_element(element_type * p,Args &&...args)
```

AST · строки 1899–1902

```
1901 Вызывает type_policy::construct(al(),p,std::forward<Args>(args)...)
```

<a id="sym-1763931"></a>

## boost::unordered::detail::foa::table_core::construct_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1905 · function

```
void boost::unordered::detail::foa::table_core::construct_element(element_type * p,try_emplace_args_t,Args &&...args)
```

AST · строки 1905–1911

```
1907 Вызывает construct_element_from_try_emplace_args( p, std::integral_constant<bool,std::is_same<key_type,value_type>::value>{}, std::forward<Args>(args)...)
```

<a id="sym-1763932"></a>

## boost::unordered::detail::foa::table_core::destroy_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1913 · function

```
void boost::unordered::detail::foa::table_core::destroy_element(element_type * p)
```

AST · строки 1913–1916

```
1915 Вызывает type_policy::destroy(al(),p)
```

<a id="sym-1763933"></a>

## boost::unordered::detail::foa::table_core::destroy_element_on_exit::~destroy_element_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1920 · function

```
boost::unordered::detail::foa::table_core::destroy_element_on_exit::~destroy_element_on_exit()
```

Передаёт управление this_->destroy_element с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 1920–1920

```
1920 Вызывает this_->destroy_element(p)
```

<a id="sym-1763934"></a>

## boost::unordered::detail::foa::table_core::key_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1926 · function

```
decltype(type_policy::extract (x)) boost::unordered::detail::foa::table_core::key_from(const T & x)
```

Возвращает результат type_policy::extract с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1926–1930

```
1929 Возвращает type_policy::extract(x)
```

<a id="sym-1763935"></a>

## boost::unordered::detail::foa::table_core::key_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1933 · function

```
const Key & boost::unordered::detail::foa::table_core::key_from(try_emplace_args_t,const Key & x,const Args &...)
```

Границы Ctags · строки 1933–1937

```
1936 Возвращает x
```

<a id="sym-1763936"></a>

## boost::unordered::detail::foa::table_core::hash_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1940 · function

```
std::size_t boost::unordered::detail::foa::table_core::hash_for(const Key & x) const
```

AST · строки 1940–1943

```
1942 Возвращает mix_policy::mix(h(),x)
```

<a id="sym-1763937"></a>

## boost::unordered::detail::foa::table_core::position_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1945 · function

```
std::size_t boost::unordered::detail::foa::table_core::position_for(std::size_t hash) const
```

Возвращает результат position_for с аргументами hash,arrays. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1945–1948

```
1947 Возвращает position_for(hash,arrays)
```

<a id="sym-1763938"></a>

## boost::unordered::detail::foa::table_core::position_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1950 · function

```
std::size_t boost::unordered::detail::foa::table_core::position_for(std::size_t hash,const arrays_type & arrays_)
```

Возвращает результат size_policy::position с аргументами hash,arrays_.groups_size_index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1950–1954

```
1953 Возвращает size_policy::position(hash,arrays_.groups_size_index)
```

<a id="sym-1763939"></a>

## boost::unordered::detail::foa::table_core::match_really_occupied

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1956 · function

```
int boost::unordered::detail::foa::table_core::match_really_occupied(group_type * pg,group_type * last)
```

AST · строки 1956–1960

```
1959 Возвращает pg->match_occupied()&~(int(pg==last-1)<<(N-1))
```

<a id="sym-1763940"></a>

## boost::unordered::detail::foa::table_core::unchecked_emplace_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1963 · function

```
locator boost::unordered::detail::foa::table_core::unchecked_emplace_at(std::size_t pos0,std::size_t hash,Args &&...args)
```

AST · строки 1963–1970

```
1966 Объявляет — auto res=nosize_unchecked_emplace_at( arrays,pos0,hash,std::forward<Args>(args)...);
1968 Операция — ++size_ctrl.size
1969 Возвращает res
```

<a id="sym-1763941"></a>

## boost::unordered::detail::foa::table_core::unchecked_rehash_for_growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1972 · function

```
BOOST_NOINLINE void boost::unordered::detail::foa::table_core::unchecked_rehash_for_growth()
```

AST · строки 1972–1976

```
1974 Объявляет — auto new_arrays_=new_arrays_for_growth();
1975 Вызывает unchecked_rehash(new_arrays_)
```

<a id="sym-1763942"></a>

## boost::unordered::detail::foa::table_core::unchecked_emplace_with_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 1980 · function

```
BOOST_NOINLINE locator boost::unordered::detail::foa::table_core::unchecked_emplace_with_rehash(std::size_t hash,Args &&...args)
```

AST с фрагментами · строки 1980–2000

```
1982 Объявляет — auto new_arrays_=new_arrays_for_growth();
1983 Объявляет — locator it;
1984 Операция — BOOST_TRY{ /* strong exception guarantee -> try insertion before rehash */ it=nosize_unchecked_emplace_at( new_arrays_,position_for(hash,new_arrays_), hash,std::forward<Args>(args)...)
```

<a id="sym-1763943"></a>

## boost::unordered::detail::foa::table_core::noshrink_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2002 · function

```
void boost::unordered::detail::foa::table_core::noshrink_reserve(std::size_t n)
```

AST · строки 2002–2018

```
2005 Вызывает BOOST_ASSERT(empty())
2007 Если (n)
2008   Записывает в n значение std::size_t(std::ceil(float(n)/mlf))
2009   Записывает в n значение capacity_for(n)
2011   Если (n>capacity())
2012     Объявляет — auto new_arrays_=new_arrays(n);
2013     Вызывает delete_arrays(arrays)
2014     Записывает в arrays значение new_arrays_
2015     Записывает в size_ctrl.ml значение initial_max_load()
```

<a id="sym-1763944"></a>

## boost::unordered::detail::foa::table_core::for_all_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2021 · function

```
void boost::unordered::detail::foa::table_core::for_all_elements(F f) const
```

Передаёт управление for_all_elements с аргументами arrays,f. Сам вызов записан как отдельная инструкция.

AST · строки 2021–2024

```
2023 Вызывает for_all_elements(arrays,f)
```

<a id="sym-1763945"></a>

## boost::unordered::detail::foa::table_core::for_all_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2027 · function

```
decltype(f (nullptr),void ()) boost::unordered::detail::foa::table_core::for_all_elements(const arrays_type & arrays_,F f)
```

AST · строки 2027–2031

```
2030 Вызывает for_all_elements_while(arrays_,[&](element_type* p){f(p);return true;})
```

<a id="sym-1763946"></a>

## boost::unordered::detail::foa::table_core::for_all_elements::__anone212ea470902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2030 · function

```
boost::unordered::detail::foa::table_core::for_all_elements::__anone212ea470902(element_type* p)
```

Лямбда AST · строки 2030–2030

```
2030 Захват лямбды — [&]
2030 Вызывает f(p)
2030 Возвращает true
```

<a id="sym-1763947"></a>

## boost::unordered::detail::foa::table_core::for_all_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2034 · function

```
decltype(f (nullptr,0,nullptr),void ()) boost::unordered::detail::foa::table_core::for_all_elements(const arrays_type & arrays_,F f)
```

AST · строки 2034–2040

```
2037 Вызывает for_all_elements_while( arrays_,[&](group_type* pg,unsigned int n,element_type* p) {f(pg,n,p);return true;})
```

<a id="sym-1763948"></a>

## boost::unordered::detail::foa::table_core::for_all_elements::__anone212ea470a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2039 · function

```
boost::unordered::detail::foa::table_core::for_all_elements::__anone212ea470a02(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 2039–2039

```
2038 Захват лямбды — [&]
2039 Вызывает f(pg,n,p)
2039 Возвращает true
```

<a id="sym-1763949"></a>

## boost::unordered::detail::foa::table_core::for_all_elements_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2043 · function

```
bool boost::unordered::detail::foa::table_core::for_all_elements_while(F f) const
```

Возвращает результат for_all_elements_while с аргументами arrays,f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2043–2046

```
2045 Возвращает for_all_elements_while(arrays,f)
```

<a id="sym-1763950"></a>

## boost::unordered::detail::foa::table_core::for_all_elements_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2049 · function

```
decltype(f (nullptr),bool ()) boost::unordered::detail::foa::table_core::for_all_elements_while(const arrays_type & arrays_,F f)
```

AST · строки 2049–2054

```
2052 Возвращает for_all_elements_while( arrays_,[&](group_type*,unsigned int,element_type* p){return f(p);})
```

<a id="sym-1763951"></a>

## boost::unordered::detail::foa::table_core::for_all_elements_while::__anone212ea470b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2053 · function

```
boost::unordered::detail::foa::table_core::for_all_elements_while::__anone212ea470b02(group_type*,unsigned int,element_type* p)
```

Лямбда AST · строки 2053–2053

```
2053 Захват лямбды — [&]
2053 Возвращает f(p)
```

<a id="sym-1763952"></a>

## boost::unordered::detail::foa::table_core::for_all_elements_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2057 · function

```
decltype(f (nullptr,0,nullptr),bool ()) boost::unordered::detail::foa::table_core::for_all_elements_while(const arrays_type & arrays_,F f)
```

AST · строки 2057–2073

```
2060 Объявляет — auto p=arrays_.elements();
2061 Если (p)
2062   Цикл — for(auto pg=arrays_.groups(),last=pg+arrays_.groups_size_mask+1; pg!=last;++pg,p+=N)
2064     Объявляет — auto mask=match_really_occupied(pg,last);
2065     Цикл с условием — while(mask)
2066       Объявляет — auto n=unchecked_countr_zero(mask);
2067       Если (!f(pg,n,p+n))
2067         Возвращает false
2068       Обновляет mask операцией &= с mask-1
2072 Возвращает true
```

<a id="sym-1763953"></a>

## boost::unordered::detail::foa::table_core::table_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2100 · function

```
boost::unordered::detail::foa::table_core::table_core(Hash && h_,Pred && pred_,const Allocator & al_)
```

AST · строки 2100–2106

```
2100 Инициализирует — : hash_base{empty_init,std::move(h_)}, pred_base{empty_init,std::move(pred_)}, allocator_base{empty_init,al_},arrays(new_arrays(0)), size_ctrl{initial_max_load(),0}
2105 Пустое тело функции.
```

<a id="sym-1763954"></a>

## boost::unordered::detail::foa::table_core::new_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2112 · function

```
arrays_type boost::unordered::detail::foa::table_core::new_arrays(std::size_t n) const
```

AST с фрагментами · строки 2112–2115

```
2114 Возвращает arrays_type::new_(typename arrays_type::allocator_type(al()),n)
```

<a id="sym-1763955"></a>

## boost::unordered::detail::foa::table_core::new_arrays_for_growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2117 · function

```
arrays_type boost::unordered::detail::foa::table_core::new_arrays_for_growth() const
```

AST · строки 2117–2131

```
2129 Возвращает new_arrays(std::size_t( std::ceil(static_cast<float>(size()+size()/61+1)/mlf)))
```

<a id="sym-1763956"></a>

## boost::unordered::detail::foa::table_core::delete_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2133 · function

```
void boost::unordered::detail::foa::table_core::delete_arrays(arrays_type & arrays_)
```

AST с фрагментами · строки 2133–2136

```
2135 Фрагмент с неоднозначным синтаксисом — arrays_type::delete_(typename arrays_type::allocator_type(al()),arrays_)
2135 Операция — ;
```

<a id="sym-1763957"></a>

## boost::unordered::detail::foa::table_core::make_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2138 · function

```
arrays_holder_type boost::unordered::detail::foa::table_core::make_arrays(std::size_t n) const
```

AST · строки 2138–2141

```
2140 Возвращает {new_arrays(n),al()}
```

<a id="sym-1763958"></a>

## boost::unordered::detail::foa::table_core::construct_element_from_try_emplace_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2144 · function

```
void boost::unordered::detail::foa::table_core::construct_element_from_try_emplace_args(element_type * p,std::false_type,Key && x,Args &&...args)
```

AST · строки 2144–2152

```
2147 Вызывает type_policy::construct( this->al(),p, std::piecewise_construct, std::forward_as_tuple(std::forward<Key>(x)), std::forward_as_tuple(std::forward<Args>(args)...))
```

<a id="sym-1763959"></a>

## boost::unordered::detail::foa::table_core::construct_element_from_try_emplace_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2159 · function

```
void boost::unordered::detail::foa::table_core::construct_element_from_try_emplace_args(element_type * p,std::true_type,Key && x)
```

AST · строки 2159–2163

```
2162 Вызывает type_policy::construct(this->al(),p,std::forward<Key>(x))
```

<a id="sym-1763960"></a>

## boost::unordered::detail::foa::table_core::copy_elements_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2165 · function

```
void boost::unordered::detail::foa::table_core::copy_elements_from(const table_core & x)
```

AST · строки 2165–2177

```
2167 Вызывает BOOST_ASSERT(empty())
2168 Вызывает BOOST_ASSERT(this!=std::addressof(x))
2169 Если (arrays.groups_size_mask==x.arrays.groups_size_mask)
2170   Вызывает fast_copy_elements_from(x)
2172 Иначе
2173   Вызывает x.for_all_elements([this](const element_type* p){ unchecked_insert(*p); })
```

<a id="sym-1763961"></a>

## boost::unordered::detail::foa::table_core::copy_elements_from::__anone212ea470c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2173 · function

```
boost::unordered::detail::foa::table_core::copy_elements_from::__anone212ea470c02(const element_type* p)
```

Лямбда AST · строки 2173–2175

```
2173 Захват лямбды — [this]
2174 Вызывает unchecked_insert(*p)
```

<a id="sym-1763962"></a>

## boost::unordered::detail::foa::table_core::fast_copy_elements_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2179 · function

```
void boost::unordered::detail::foa::table_core::fast_copy_elements_from(const table_core & x)
```

AST · строки 2179–2187

```
2181 Если (arrays.elements()&&x.arrays.elements())
2182   Вызывает copy_elements_array_from(x)
2183   Вызывает copy_groups_array_from(x)
2184   Записывает в size_ctrl.ml значение std::size_t(x.size_ctrl.ml)
2185   Записывает в size_ctrl.size значение std::size_t(x.size_ctrl.size)
```

<a id="sym-1763963"></a>

## boost::unordered::detail::foa::table_core::copy_elements_array_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2189 · function

```
void boost::unordered::detail::foa::table_core::copy_elements_array_from(const table_core & x)
```

AST · строки 2189–2200

```
2191 Вызывает copy_elements_array_from( x, std::integral_constant< bool, is_trivially_copy_constructible<element_type>::value&&( is_std_allocator<Allocator>::value|| !alloc_has_construct<Allocator,value_type*,const value_type&>::value) >{} )
```

<a id="sym-1763964"></a>

## boost::unordered::detail::foa::table_core::copy_elements_array_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2202 · function

```
void boost::unordered::detail::foa::table_core::copy_elements_array_from(const table_core & x,std::true_type)
```

AST · строки 2202–2212

```
2208 Вызывает std::memcpy( reinterpret_cast<unsigned char*>(arrays.elements()), reinterpret_cast<unsigned char*>(x.arrays.elements()), x.capacity()*sizeof(value_type))
```

<a id="sym-1763965"></a>

## boost::unordered::detail::foa::table_core::copy_elements_array_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2214 · function

```
void boost::unordered::detail::foa::table_core::copy_elements_array_from(const table_core & x,std::false_type)
```

AST с фрагментами · строки 2214–2234

```
2217 Объявляет — std::size_t num_constructed=0;
2218 Операция — BOOST_TRY{ x.for_all_elements([&,this](const element_type* p){ construct_element(arrays.elements()+(p-x.arrays.elements()),*p); ++num_constructed; })
```

<a id="sym-1763966"></a>

## boost::unordered::detail::foa::table_core::copy_elements_array_from::__anone212ea470d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2219 · function

```
boost::unordered::detail::foa::table_core::copy_elements_array_from::__anone212ea470d02()
```

Лямбда AST · строки 2219–2222

```
2219 Захват лямбды — [&,this]
2220 Вызывает construct_element(arrays.elements()+(p-x.arrays.elements()),*p)
2221 Операция — ++num_constructed
```

<a id="sym-1763967"></a>

## boost::unordered::detail::foa::table_core::copy_elements_array_from::__anone212ea470e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2226 · function

```
boost::unordered::detail::foa::table_core::copy_elements_array_from::__anone212ea470e02(const element_type* p)
```

Лямбда AST · строки 2226–2229

```
2226 Захват лямбды — [&,this]
2227 Вызывает destroy_element(arrays.elements()+(p-x.arrays.elements()))
2228 Возвращает --num_constructed!=0
```

<a id="sym-1763968"></a>

## boost::unordered::detail::foa::table_core::copy_groups_array_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2236 · function

```
void boost::unordered::detail::foa::table_core::copy_groups_array_from(const table_core & x)
```

Передаёт управление copy_groups_array_from с аргументами x,is_trivially_copy_assignable<group_type>{}. Сам вызов записан как отдельная инструкция.

AST · строки 2236–2238

```
2237 Вызывает copy_groups_array_from(x,is_trivially_copy_assignable<group_type>{})
```

<a id="sym-1763969"></a>

## boost::unordered::detail::foa::table_core::copy_groups_array_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2240 · function

```
void boost::unordered::detail::foa::table_core::copy_groups_array_from(const table_core & x,std::true_type)
```

AST · строки 2240–2246

```
2243 Вызывает std::memcpy( arrays.groups(),x.arrays.groups(), (arrays.groups_size_mask+1)*sizeof(group_type))
```

<a id="sym-1763970"></a>

## boost::unordered::detail::foa::table_core::copy_groups_array_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2248 · function

```
void boost::unordered::detail::foa::table_core::copy_groups_array_from(const table_core & x,std::false_type)
```

AST · строки 2248–2256

```
2251 Объявляет — auto pg=arrays.groups();
2252 Объявляет — auto xpg=x.arrays.groups();
2253 Цикл — for(std::size_t i=0;i<arrays.groups_size_mask+1;++i)
2254   Записывает в pg[i] значение xpg[i]
```

<a id="sym-1763971"></a>

## boost::unordered::detail::foa::table_core::recover_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2258 · function

```
void boost::unordered::detail::foa::table_core::recover_slot(unsigned char * pc)
```

AST · строки 2258–2267

```
2264 Обновляет size_ctrl.ml операцией -= с group_type::maybe_caused_overflow(pc)
2265 Вызывает group_type::reset(pc)
2266 Операция — --size_ctrl.size
```

<a id="sym-1763972"></a>

## boost::unordered::detail::foa::table_core::recover_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2269 · function

```
void boost::unordered::detail::foa::table_core::recover_slot(group_type * pg,std::size_t pos)
```

AST · строки 2269–2272

```
2271 Вызывает recover_slot(reinterpret_cast<unsigned char*>(pg)+pos)
```

<a id="sym-1763973"></a>

## boost::unordered::detail::foa::table_core::capacity_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2274 · function

```
std::size_t boost::unordered::detail::foa::table_core::capacity_for(std::size_t n)
```

AST · строки 2274–2277

```
2276 Возвращает size_policy::size(size_index_for<group_type,size_policy>(n))*N-1
```

<a id="sym-1763974"></a>

## boost::unordered::detail::foa::table_core::unchecked_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2279 · function

```
BOOST_NOINLINE void boost::unordered::detail::foa::table_core::unchecked_rehash(std::size_t n)
```

AST · строки 2279–2283

```
2281 Объявляет — auto new_arrays_=new_arrays(n);
2282 Вызывает unchecked_rehash(new_arrays_)
```

<a id="sym-1763975"></a>

## boost::unordered::detail::foa::table_core::unchecked_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2285 · function

```
BOOST_NOINLINE void boost::unordered::detail::foa::table_core::unchecked_rehash(arrays_type & new_arrays_)
```

AST с фрагментами · строки 2285–2320

```
2287 Объявляет — std::size_t num_destroyed=0;
2288 Операция — BOOST_TRY{ for_all_elements([&,this](element_type* p){ nosize_transfer_element(p,new_arrays_,num_destroyed); })
```

<a id="sym-1763976"></a>

## boost::unordered::detail::foa::table_core::unchecked_rehash::__anone212ea470f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2289 · function

```
boost::unordered::detail::foa::table_core::unchecked_rehash::__anone212ea470f02()
```

Лямбда AST · строки 2289–2291

```
2289 Захват лямбды — [&,this]
2290 Вызывает nosize_transfer_element(p,new_arrays_,num_destroyed)
```

<a id="sym-1763977"></a>

## boost::unordered::detail::foa::table_core::unchecked_rehash::__anone212ea471002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2296 · function

```
boost::unordered::detail::foa::table_core::unchecked_rehash::__anone212ea471002(group_type* pg,unsigned int n,element_type*)
```

Лямбда AST · строки 2296–2299

```
2296 Захват лямбды — [&,this]
2297 Вызывает recover_slot(pg,n)
2298 Возвращает --num_destroyed!=0
```

<a id="sym-1763978"></a>

## boost::unordered::detail::foa::table_core::unchecked_rehash::__anone212ea471102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2302 · function

```
boost::unordered::detail::foa::table_core::unchecked_rehash::__anone212ea471102(element_type* p)
```

Лямбда AST · строки 2302–2304

```
2302 Захват лямбды — [this]
2303 Вызывает destroy_element(p)
```

<a id="sym-1763979"></a>

## boost::unordered::detail::foa::table_core::unchecked_rehash::__anone212ea471202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2313 · function

```
boost::unordered::detail::foa::table_core::unchecked_rehash::__anone212ea471202(element_type* p)
```

Лямбда AST · строки 2313–2315

```
2313 Захват лямбды — [this]
2314 Вызывает destroy_element(p)
```

<a id="sym-1763980"></a>

## boost::unordered::detail::foa::table_core::unchecked_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2323 · function

```
void boost::unordered::detail::foa::table_core::unchecked_insert(Value && x)
```

AST · строки 2323–2327

```
2325 Объявляет — auto hash=hash_for(key_from(x));
2326 Вызывает unchecked_emplace_at(position_for(hash),hash,std::forward<Value>(x))
```

<a id="sym-1763981"></a>

## boost::unordered::detail::foa::table_core::nosize_transfer_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2329 · function

```
void boost::unordered::detail::foa::table_core::nosize_transfer_element(element_type * p,const arrays_type & arrays_,std::size_t & num_destroyed)
```

AST · строки 2329–2339

```
2332 Вызывает nosize_transfer_element( p,hash_for(key_from(*p)),arrays_,num_destroyed, std::integral_constant< /* std::move_if_noexcept semantics */ bool, std::is_nothrow_move_constructible<init_type>::value|| !std::is_same<element_type,value_type>::value|| !std::is_copy_constructible<element_type>::value>{})
```

<a id="sym-1763982"></a>

## boost::unordered::detail::foa::table_core::nosize_transfer_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2341 · function

```
void boost::unordered::detail::foa::table_core::nosize_transfer_element(element_type * p,std::size_t hash,const arrays_type & arrays_,std::size_t & num_destroyed,std::true_type)
```

AST · строки 2341–2353

```
2348 Операция — ++num_destroyed
2349 Объявляет — destroy_element_on_exit d{this,p};
2350 Операция — (void)d
2351 Вызывает nosize_unchecked_emplace_at( arrays_,position_for(hash,arrays_),hash,type_policy::move(*p))
```

<a id="sym-1763983"></a>

## boost::unordered::detail::foa::table_core::nosize_transfer_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2355 · function

```
void boost::unordered::detail::foa::table_core::nosize_transfer_element(element_type * p,std::size_t hash,const arrays_type & arrays_,std::size_t &,std::false_type)
```

AST · строки 2355–2362

```
2359 Вызывает nosize_unchecked_emplace_at( arrays_,position_for(hash,arrays_),hash, const_cast<const element_type&>(*p))
```

<a id="sym-1763984"></a>

## boost::unordered::detail::foa::table_core::nosize_unchecked_emplace_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/core.hpp, строка 2365 · function

```
locator boost::unordered::detail::foa::table_core::nosize_unchecked_emplace_at(const arrays_type & arrays_,std::size_t pos0,std::size_t hash,Args &&...args)
```

AST · строки 2365–2383

```
2369 Цикл — for(prober pb(pos0);;pb.next(arrays_.groups_size_mask))
2370   Объявляет — auto pos=pb.get();
2371   Объявляет — auto pg=arrays_.groups()+pos;
2372   Объявляет — auto mask=pg->match_available();
2373   Если (BOOST_LIKELY(mask!=0))
2374     Объявляет — auto n=unchecked_countr_zero(mask);
2375     Объявляет — auto p=arrays_.elements()+pos*N+n;
2376     Вызывает construct_element(p,std::forward<Args>(args)...)
2377     Вызывает pg->set(n,hash)
2378     Вызывает BOOST_UNORDERED_ADD_STATS(cstats.insertion,(pb.length()))
2379     Возвращает {pg,n,p}
2381   Иначе
2381     Вызывает pg->mark_overflow(hash)
```

<a id="sym-1763985"></a>

## boost::unordered::detail::foa::welfords_algorithm::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 42 · function

```
int boost::unordered::detail::foa::welfords_algorithm::operator ()(T && x,sequence_stats_data & d) const
```

AST · строки 42–54

```
44 Операция — static_assert( noexcept(static_cast<double>(x)), "Argument conversion to double must not throw.");
48 Записывает в d.m_prior значение d.m
49 Обновляет d.m операцией += с (static_cast<double>(x)-d.m)/static_cast<double>(n)
50 Обновляет d.s операцией += с (n!=1)* (static_cast<double>(x)-d.m_prior)*(static_cast<double>(x)-d.m)
53 Возвращает 0
```

<a id="sym-1763986"></a>

## boost::unordered::detail::foa::cumulative_stats::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 80 · function

```
void boost::unordered::detail::foa::cumulative_stats::reset()
```

AST · строки 80–80

```
80 Записывает в *this значение cumulative_stats()
```

<a id="sym-1763987"></a>

## boost::unordered::detail::foa::cumulative_stats::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 83 · function

```
void boost::unordered::detail::foa::cumulative_stats::add(Ts &&...xs)
```

AST · строки 83–96

```
85 Операция — static_assert( sizeof...(Ts)==N,"A sample must be provided for each sequence.");
88 Если (BOOST_UNLIKELY(++n==0))
89   Вызывает reset()
90   Записывает в n значение 1
92 Вызывает mp11::tuple_transform( welfords_algorithm{n}, std::forward_as_tuple(std::forward<Ts>(xs)...), data)
```

<a id="sym-1763988"></a>

## boost::unordered::detail::foa::cumulative_stats::get_summary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 98 · function

```
summary boost::unordered::detail::foa::cumulative_stats::get_summary() const
```

AST · строки 98–109

```
100 Объявляет — summary res;
101 Записывает в res.count значение n
102 Цикл — for(std::size_t i=0;i<N;++i)
103   Объявляет — double average=data[i].m, variance=n!=0?data[i].s/static_cast<double>(n):0.0, /* biased */ deviation=std::sqrt(variance);
106   Записывает в res.sequence_summary[i] значение {average,variance,deviation}
108 Возвращает res
```

<a id="sym-1763989"></a>

## boost::unordered::detail::foa::concurrent_cumulative_stats::concurrent_cumulative_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 127 · function

```
boost::unordered::detail::foa::concurrent_cumulative_stats::concurrent_cumulative_stats()
```

AST · строки 127–127

```
127 Инициализирует — :super{}
127 Пустое тело функции.
```

<a id="sym-1763990"></a>

## boost::unordered::detail::foa::concurrent_cumulative_stats::concurrent_cumulative_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 128 · function

```
boost::unordered::detail::foa::concurrent_cumulative_stats::concurrent_cumulative_stats(const concurrent_cumulative_stats & x)
```

AST · строки 128–129

```
128 Инициализирует — : concurrent_cumulative_stats{x,lock_guard{x.mut}}
129 Пустое тело функции.
```

<a id="sym-1763991"></a>

## boost::unordered::detail::foa::concurrent_cumulative_stats::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 132 · function

```
concurrent_cumulative_stats & boost::unordered::detail::foa::concurrent_cumulative_stats::operator =(const concurrent_cumulative_stats & x)
```

AST · строки 132–138

```
134 Объявляет — auto x1=x;
135 Объявляет — lock_guard lck{mut};
136 Записывает в static_cast<super&>(*this) значение x1
137 Возвращает *this
```

<a id="sym-1763992"></a>

## boost::unordered::detail::foa::concurrent_cumulative_stats::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 140 · function

```
void boost::unordered::detail::foa::concurrent_cumulative_stats::reset()
```

AST · строки 140–144

```
142 Объявляет — lock_guard lck{mut};
143 Вызывает super::reset()
```

<a id="sym-1763993"></a>

## boost::unordered::detail::foa::concurrent_cumulative_stats::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 147 · function

```
void boost::unordered::detail::foa::concurrent_cumulative_stats::add(Ts &&...xs)
```

AST · строки 147–151

```
149 Объявляет — lock_guard lck{mut};
150 Вызывает super::add(std::forward<Ts>(xs)...)
```

<a id="sym-1763994"></a>

## boost::unordered::detail::foa::concurrent_cumulative_stats::get_summary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 153 · function

```
summary boost::unordered::detail::foa::concurrent_cumulative_stats::get_summary() const
```

AST · строки 153–157

```
155 Объявляет — lock_guard lck{mut};
156 Возвращает super::get_summary()
```

<a id="sym-1763995"></a>

## boost::unordered::detail::foa::concurrent_cumulative_stats::concurrent_cumulative_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/cumulative_stats.hpp, строка 160 · function

```
boost::unordered::detail::foa::concurrent_cumulative_stats::concurrent_cumulative_stats(const super & x,lock_guard &&)
```

AST · строки 160–160

```
160 Инициализирует — :super{x}
160 Пустое тело функции.
```

<a id="sym-1763996"></a>

## boost::unordered::detail::foa::element_type::element_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/element_type.hpp, строка 32 · prototype

```
boost::unordered::detail::foa::element_type::element_type()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1763997"></a>

## boost::unordered::detail::foa::element_type::element_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/element_type.hpp, строка 33 · function

```
boost::unordered::detail::foa::element_type::element_type(pointer p_)
```

AST · строки 33–33

```
33 Инициализирует — :p(p_)
33 Пустое тело функции.
```

<a id="sym-1763998"></a>

## boost::unordered::detail::foa::element_type::element_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/element_type.hpp, строка 34 · prototype

```
boost::unordered::detail::foa::element_type::element_type(element_type const &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1763999"></a>

## boost::unordered::detail::foa::element_type::element_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/element_type.hpp, строка 35 · function

```
boost::unordered::detail::foa::element_type::element_type(element_type && rhs)
```

AST · строки 35–39

```
37 Записывает в p значение rhs.p
38 Записывает в rhs.p значение nullptr
```

<a id="sym-1764000"></a>

## boost::unordered::detail::foa::element_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/element_type.hpp, строка 41 · prototype

```
element_type & boost::unordered::detail::foa::element_type::operator =(element_type const &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

