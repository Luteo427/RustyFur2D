# Записи 1631001–1632000

[По модулям](README.md) · [Предыдущий том](symbols-1631.md) · [Следующий том](symbols-1633.md)

<a id="sym-1631001"></a>

## boost::container::dtl::tree::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 721 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const stored_allocator_type & boost::container::dtl::tree::get_stored_allocator() const
```

Возвращает результат this->node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 721–722

```
722 Возвращает this->node_alloc()
```

<a id="sym-1631002"></a>

## boost::container::dtl::tree::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 725 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stored_allocator_type & boost::container::dtl::tree::get_stored_allocator()
```

Возвращает результат this->node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 725–726

```
726 Возвращает this->node_alloc()
```

<a id="sym-1631003"></a>

## boost::container::dtl::tree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 729 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::tree::begin()
```

AST · строки 729–730

```
730 Возвращает iterator(this->icont().begin())
```

<a id="sym-1631004"></a>

## boost::container::dtl::tree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 733 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::tree::begin() const
```

Возвращает результат this->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–734

```
734 Возвращает this->cbegin()
```

<a id="sym-1631005"></a>

## boost::container::dtl::tree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 737 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::tree::end()
```

AST · строки 737–738

```
738 Возвращает iterator(this->icont().end())
```

<a id="sym-1631006"></a>

## boost::container::dtl::tree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 741 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::tree::end() const
```

Возвращает результат this->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–742

```
742 Возвращает this->cend()
```

<a id="sym-1631007"></a>

## boost::container::dtl::tree::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 745 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::dtl::tree::rbegin()
```

AST · строки 745–746

```
746 Возвращает reverse_iterator(end())
```

<a id="sym-1631008"></a>

## boost::container::dtl::tree::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 750 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::dtl::tree::rbegin() const
```

Возвращает результат this->crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–751

```
751 Возвращает this->crbegin()
```

<a id="sym-1631009"></a>

## boost::container::dtl::tree::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 754 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::dtl::tree::rend()
```

AST · строки 754–755

```
755 Возвращает reverse_iterator(begin())
```

<a id="sym-1631010"></a>

## boost::container::dtl::tree::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 758 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::dtl::tree::rend() const
```

Возвращает результат this->crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–759

```
759 Возвращает this->crend()
```

<a id="sym-1631011"></a>

## boost::container::dtl::tree::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 767 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::tree::cbegin() const
```

AST · строки 767–768

```
768 Возвращает const_iterator(this->non_const_icont().begin())
```

<a id="sym-1631012"></a>

## boost::container::dtl::tree::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 776 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::tree::cend() const
```

AST · строки 776–777

```
777 Возвращает const_iterator(this->non_const_icont().end())
```

<a id="sym-1631013"></a>

## boost::container::dtl::tree::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 786 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::dtl::tree::crbegin() const
```

AST · строки 786–787

```
787 Возвращает const_reverse_iterator(cend())
```

<a id="sym-1631014"></a>

## boost::container::dtl::tree::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 796 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::dtl::tree::crend() const
```

AST · строки 796–797

```
797 Возвращает const_reverse_iterator(cbegin())
```

<a id="sym-1631015"></a>

## boost::container::dtl::tree::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 800 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::tree::empty() const
```

AST · строки 800–801

```
801 Возвращает !this->size()
```

<a id="sym-1631016"></a>

## boost::container::dtl::tree::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 804 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::tree::size() const
```

AST · строки 804–805

```
805 Возвращает this->icont().size()
```

<a id="sym-1631017"></a>

## boost::container::dtl::tree::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 808 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::tree::max_size() const
```

Возвращает результат AllocHolder::max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–809

```
809 Возвращает AllocHolder::max_size()
```

<a id="sym-1631018"></a>

## boost::container::dtl::tree::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 811 · function

```
void boost::container::dtl::tree::swap(ThisType & x)
```

Передаёт управление AllocHolder::swap с аргументами x. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 811–814

```
814 Вызывает AllocHolder::swap(x)
```

<a id="sym-1631019"></a>

## boost::container::dtl::tree::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 821 · function

```
std::pair<iterator,bool> boost::container::dtl::tree::insert_unique_check(const key_type & key,insert_commit_data & data)
```

AST · строки 821–827

```
824 Объявляет — std::pair<iiterator, bool> ret = this->icont().insert_unique_check(key, data);
826 Возвращает std::pair<iterator, bool>(iterator(ret.first), ret.second)
```

<a id="sym-1631020"></a>

## boost::container::dtl::tree::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 829 · function

```
std::pair<iterator,bool> boost::container::dtl::tree::insert_unique_check(const_iterator hint,const key_type & key,insert_commit_data & data)
```

AST · строки 829–836

```
832 Вызывает BOOST_ASSERT((priv_is_linked)(hint))
833 Объявляет — std::pair<iiterator, bool> ret = this->icont().insert_unique_check(hint.get(), key, data);
835 Возвращает std::pair<iterator, bool>(iterator(ret.first), ret.second)
```

<a id="sym-1631021"></a>

## boost::container::dtl::tree::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 839 · function

```
iterator boost::container::dtl::tree::insert_unique_commit(BOOST_FWD_REF (MovableConvertible)v,insert_commit_data & data)
```

AST · строки 839–847

```
842 Объявляет — NodePtr tmp = AllocHolder::create_node(boost::forward<MovableConvertible>(v));
843 Объявляет — scoped_node_destroy_deallocator<NodeAlloc> destroy_deallocator(tmp, this->node_alloc());
844 Объявляет — iterator ret(this->icont().insert_unique_commit(*tmp, data));
845 Вызывает destroy_deallocator.release()
846 Возвращает ret
```

<a id="sym-1631022"></a>

## boost::container::dtl::tree::insert_unique_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 850 · function

```
std::pair<iterator,bool> boost::container::dtl::tree::insert_unique_convertible(BOOST_FWD_REF (MovableConvertible)v)
```

AST · строки 850–859

```
852 Объявляет — insert_commit_data data;
853 Объявляет — std::pair<iterator,bool> ret = this->insert_unique_check(key_of_value_t()(v), data);
855 Если (ret.second)
856   Записывает в ret.first значение this->insert_unique_commit(boost::forward<MovableConvertible>(v), data)
858 Возвращает ret
```

<a id="sym-1631023"></a>

## boost::container::dtl::tree::insert_unique_hint_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 862 · function

```
iterator boost::container::dtl::tree::insert_unique_hint_convertible(const_iterator hint,BOOST_FWD_REF (MovableConvertible)v)
```

AST · строки 862–871

```
864 Вызывает BOOST_ASSERT((priv_is_linked)(hint))
865 Объявляет — insert_commit_data data;
866 Объявляет — std::pair<iterator,bool> ret = this->insert_unique_check(hint, key_of_value_t()(v), data);
868 Если (!ret.second)
869   Возвращает ret.first
870 Возвращает this->insert_unique_commit(boost::forward<MovableConvertible>(v), data)
```

<a id="sym-1631024"></a>

## boost::container::dtl::tree::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 875 · function

```
void boost::container::dtl::tree::priv_move_assign(BOOST_RV_REF (tree)x,dtl::bool_<true>)
```

AST · строки 875–883

```
878 Вызывает this->clear()
880 Вызывает this->AllocHolder::move_assign_alloc(x)
882 Записывает в this->icont() значение boost::move(x.icont())
```

<a id="sym-1631025"></a>

## boost::container::dtl::tree::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 885 · function

```
void boost::container::dtl::tree::priv_move_assign(BOOST_RV_REF (tree)x,dtl::bool_<false>)
```

AST · строки 885–910

```
889 Если (this->node_alloc() == x.node_alloc())
890   Вызывает this->priv_move_assign(boost::move(x), dtl::true_())
892 Иначе
896   Объявляет — Icont other_tree(::boost::move(this->icont()));
899   Вызывает this->icont().clone_from (::boost::move(x.icont()) , RecyclingCloner<AllocHolder, true>(*this, other_tree) , Destroyer(this->node_alloc()))
905   Объявляет — NodePtr p;
906   Цикл с условием — while ((p = other_tree.unlink_leftmost_without_rebalance()))
907     Вызывает AllocHolder::destroy_node(p)
```

<a id="sym-1631026"></a>

## boost::container::dtl::tree::priv_insert_or_assign_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 913 · function

```
iiterator boost::container::dtl::tree::priv_insert_or_assign_commit(BOOST_FWD_REF (KeyConvertible)key,BOOST_FWD_REF (M)obj,insert_commit_data & data)
```

Границы Ctags · строки 913–921

```
916 Объявляет — NodePtr tmp = AllocHolder::create_node(boost::forward<KeyConvertible>(key), boost::forward<M>(obj));
917 Объявляет — scoped_node_destroy_deallocator<NodeAlloc> destroy_deallocator(tmp, this->node_alloc());
918 Объявляет — iiterator ret(this->icont().insert_unique_commit(*tmp, data));
919 Вызывает destroy_deallocator.release()
920 Возвращает ret
```

<a id="sym-1631027"></a>

## boost::container::dtl::tree::priv_is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 923 · function

```
bool boost::container::dtl::tree::priv_is_linked(const_iterator const position) const
```

AST · строки 923–930

```
925 Объявляет — iiterator const cur(position.get());
926 Возвращает cur == this->icont().end() || cur == this->icont().root() || iiterator(cur).go_parent().go_left() == cur || iiterator(cur).go_parent().go_right() == cur
```

<a id="sym-1631028"></a>

## boost::container::dtl::tree::push_back_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 933 · function

```
void boost::container::dtl::tree::push_back_impl(BOOST_FWD_REF (MovableConvertible)v)
```

AST · строки 933–938

```
935 Объявляет — NodePtr tmp(AllocHolder::create_node(boost::forward<MovableConvertible>(v)));
937 Вызывает this->icont().push_back(*tmp)
```

<a id="sym-1631029"></a>

## boost::container::dtl::tree::emplace_unique_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 940 · function

```
std::pair<iterator,bool> boost::container::dtl::tree::emplace_unique_node(NodePtr p)
```

AST · строки 940–955

```
942 Объявляет — value_type &v = p->get_data();
943 Объявляет — insert_commit_data data;
944 Объявляет — scoped_node_destroy_deallocator<NodeAlloc> destroy_deallocator(p, this->node_alloc());
945 Объявляет — std::pair<iterator,bool> ret = this->insert_unique_check(key_of_value_t()(v), data);
947 Если (!ret.second)
948   Возвращает ret
951 Вызывает destroy_deallocator.release()
952 Возвращает std::pair<iterator,bool> ( iterator(this->icont().insert_unique_commit(*p, data)) , true )
```

<a id="sym-1631030"></a>

## boost::container::dtl::tree::emplace_hint_unique_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 957 · function

```
iterator boost::container::dtl::tree::emplace_hint_unique_node(const_iterator hint,NodePtr p)
```

AST · строки 957–970

```
959 Вызывает BOOST_ASSERT((priv_is_linked)(hint))
960 Объявляет — value_type &v = p->get_data();
961 Объявляет — insert_commit_data data;
962 Объявляет — std::pair<iterator,bool> ret = this->insert_unique_check(hint, key_of_value_t()(v), data);
964 Если (!ret.second)
966   Вызывает Destroyer(this->node_alloc())(p)
967   Возвращает ret.first
969 Возвращает iterator(this->icont().insert_unique_commit(*p, data))
```

<a id="sym-1631031"></a>

## boost::container::dtl::tree::emplace_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 977 · function

```
std::pair<iterator,bool> boost::container::dtl::tree::emplace_unique(BOOST_FWD_REF (Args)...args)
```

AST · строки 977–978

```
978 Возвращает this->emplace_unique_node(AllocHolder::create_node(boost::forward<Args>(args)...))
```

<a id="sym-1631032"></a>

## boost::container::dtl::tree::emplace_hint_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 981 · function

```
iterator boost::container::dtl::tree::emplace_hint_unique(const_iterator hint,BOOST_FWD_REF (Args)...args)
```

AST · строки 981–982

```
982 Возвращает this->emplace_hint_unique_node(hint, AllocHolder::create_node(boost::forward<Args>(args)...))
```

<a id="sym-1631033"></a>

## boost::container::dtl::tree::emplace_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 985 · function

```
iterator boost::container::dtl::tree::emplace_equal(BOOST_FWD_REF (Args)...args)
```

AST · строки 985–992

```
987 Объявляет — NodePtr tmp(AllocHolder::create_node(boost::forward<Args>(args)...));
988 Объявляет — scoped_node_destroy_deallocator<NodeAlloc> destroy_deallocator(tmp, this->node_alloc());
989 Объявляет — iterator ret(this->icont().insert_equal(this->icont().end(), *tmp));
990 Вызывает destroy_deallocator.release()
991 Возвращает ret
```

<a id="sym-1631034"></a>

## boost::container::dtl::tree::emplace_hint_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 995 · function

```
iterator boost::container::dtl::tree::emplace_hint_equal(const_iterator hint,BOOST_FWD_REF (Args)...args)
```

AST · строки 995–1003

```
997 Вызывает BOOST_ASSERT((priv_is_linked)(hint))
998 Объявляет — NodePtr tmp(AllocHolder::create_node(boost::forward<Args>(args)...));
999 Объявляет — scoped_node_destroy_deallocator<NodeAlloc> destroy_deallocator(tmp, this->node_alloc());
1000 Объявляет — iterator ret(this->icont().insert_equal(hint.get(), *tmp));
1001 Вызывает destroy_deallocator.release()
1002 Возвращает ret
```

<a id="sym-1631035"></a>

## boost::container::dtl::tree::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1006 · function

```
std::pair<iterator,bool> boost::container::dtl::tree::try_emplace(const_iterator hint,BOOST_FWD_REF (KeyType)key,BOOST_FWD_REF (Args)...args)
```

AST · строки 1006–1019

```
1009 Объявляет — insert_commit_data data;
1010 Объявляет — const key_type & k = key;
1011 Объявляет — std::pair<iiterator, bool> ret = hint == const_iterator() ? this->icont().insert_unique_check( k, data) : this->icont().insert_unique_check(hint.get(), k, data);
1014 Если (ret.second)
1015   Записывает в ret.first значение this->icont().insert_unique_commit (*AllocHolder::create_node(try_emplace_t(), boost::forward<KeyType>(key), boost::forward<Args>(args)...), data)
1018 Возвращает std::pair<iterator, bool>(iterator(ret.first), ret.second)
```

<a id="sym-1631036"></a>

## boost::container::dtl::tree::insert_unique_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1077 · function

```
void boost::container::dtl::tree::insert_unique_range(InputIterator first,InputIterator last)
```

AST · строки 1077–1081

```
1079 Цикл — for( ; first != last; ++first)
1080   Вызывает this->insert_unique_convertible(*first)
```

<a id="sym-1631037"></a>

## boost::container::dtl::tree::insert_equal_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1084 · function

```
iterator boost::container::dtl::tree::insert_equal_convertible(BOOST_FWD_REF (MovableConvertible)v)
```

AST · строки 1084–1091

```
1086 Объявляет — NodePtr tmp(AllocHolder::create_node(boost::forward<MovableConvertible>(v)));
1087 Объявляет — scoped_node_destroy_deallocator<NodeAlloc> destroy_deallocator(tmp, this->node_alloc());
1088 Объявляет — iterator ret(this->icont().insert_equal(this->icont().end(), *tmp));
1089 Вызывает destroy_deallocator.release()
1090 Возвращает ret
```

<a id="sym-1631038"></a>

## boost::container::dtl::tree::insert_equal_hint_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1094 · function

```
iterator boost::container::dtl::tree::insert_equal_hint_convertible(const_iterator hint,BOOST_FWD_REF (MovableConvertible)v)
```

AST · строки 1094–1102

```
1096 Вызывает BOOST_ASSERT((priv_is_linked)(hint))
1097 Объявляет — NodePtr tmp(AllocHolder::create_node(boost::forward<MovableConvertible>(v)));
1098 Объявляет — scoped_node_destroy_deallocator<NodeAlloc> destroy_deallocator(tmp, this->node_alloc());
1099 Объявляет — iterator ret(this->icont().insert_equal(hint.get(), *tmp));
1100 Вызывает destroy_deallocator.release()
1101 Возвращает ret
```

<a id="sym-1631039"></a>

## boost::container::dtl::tree::insert_equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1108 · function

```
BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG (insert_equal,value_type,iterator,this->insert_equal_hint_convertible,const_iterator,const_iterator)void boost::container::dtl::tree::insert_equal_range(InputIterator first,InputIterator last)
```

AST · строки 1108–1112

```
1110 Цикл — for( ; first != last; ++first)
1111   Вызывает this->insert_equal_convertible(*first)
```

<a id="sym-1631040"></a>

## boost::container::dtl::tree::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1115 · function

```
std::pair<iterator,bool> boost::container::dtl::tree::insert_or_assign(const_iterator hint,BOOST_FWD_REF (KeyType)key,BOOST_FWD_REF (M)obj)
```

AST · строки 1115–1129

```
1117 Объявляет — insert_commit_data data;
1118 Объявляет — const key_type & k = key;
1119 Объявляет — std::pair<iiterator, bool> ret = hint == const_iterator() ? this->icont().insert_unique_check(k, data) : this->icont().insert_unique_check(hint.get(), k, data);
1122 Если (ret.second)
1123   Записывает в ret.first значение this->priv_insert_or_assign_commit(boost::forward<KeyType>(key), boost::forward<M>(obj), data)
1125 Иначе
1126   Записывает в ret.first->get_data().second значение boost::forward<M>(obj)
1128 Возвращает std::pair<iterator, bool>(iterator(ret.first), ret.second)
```

<a id="sym-1631041"></a>

## boost::container::dtl::tree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1131 · function

```
iterator boost::container::dtl::tree::erase(const_iterator position)
```

AST · строки 1131–1135

```
1133 Вызывает BOOST_ASSERT(position != this->cend() && (priv_is_linked)(position))
1134 Возвращает iterator(this->icont().erase_and_dispose(position.get(), Destroyer(this->node_alloc())))
```

<a id="sym-1631042"></a>

## boost::container::dtl::tree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1137 · function

```
size_type boost::container::dtl::tree::erase(const key_type & k)
```

AST · строки 1137–1138

```
1138 Возвращает AllocHolder::erase_key(k, alloc_version())
```

<a id="sym-1631043"></a>

## boost::container::dtl::tree::erase_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1140 · function

```
size_type boost::container::dtl::tree::erase_unique(const key_type & k)
```

AST · строки 1140–1147

```
1142 Объявляет — iterator i = this->find(k);
1143 Объявляет — size_type ret = static_cast<size_type>(i != this->end());
1144 Если (ret)
1145   Вызывает this->erase(i)
1146 Возвращает ret
```

<a id="sym-1631044"></a>

## boost::container::dtl::tree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1155 · function

```
boost::container::dtl::tree::erase(const K & k)
```

AST · строки 1155–1156

```
1156 Возвращает AllocHolder::erase_key(k, KeyNodeCompare(key_comp()), alloc_version())
```

<a id="sym-1631045"></a>

## boost::container::dtl::tree::erase_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1164 · function

```
boost::container::dtl::tree::erase_unique(const K & k)
```

AST · строки 1164–1172

```
1166 Объявляет — iterator i = this->find(k);
1167 Объявляет — size_type ret = static_cast<size_type>(i != this->end());
1169 Если (ret)
1170   Вызывает this->erase(i)
1171 Возвращает ret
```

<a id="sym-1631046"></a>

## boost::container::dtl::tree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1174 · function

```
iterator boost::container::dtl::tree::erase(const_iterator first,const_iterator last)
```

AST · строки 1174–1179

```
1176 Вызывает BOOST_ASSERT(first == last || (first != this->cend() && (priv_is_linked)(first)))
1177 Вызывает BOOST_ASSERT(first == last || (priv_is_linked)(last))
1178 Возвращает iterator(AllocHolder::erase_range(first.get(), last.get(), alloc_version()))
```

<a id="sym-1631047"></a>

## boost::container::dtl::tree::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1181 · function

```
node_type boost::container::dtl::tree::extract(const key_type & k)
```

AST · строки 1181–1188

```
1183 Объявляет — iterator const it = this->find(k);
1184 Если (this->end() != it)
1185   Возвращает this->extract(it)
1187 Возвращает node_type()
```

<a id="sym-1631048"></a>

## boost::container::dtl::tree::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1190 · function

```
node_type boost::container::dtl::tree::extract(const_iterator position)
```

AST с фрагментами · строки 1190–1196

```
1192 Вызывает BOOST_ASSERT(position != this->cend() && (priv_is_linked)(position))
1193 Объявляет — iiterator const iit(position.get());
1194 Вызывает this->icont().erase(iit)
1195 Возвращает node_type(iit.operator->(), this->node_alloc())
```

<a id="sym-1631049"></a>

## boost::container::dtl::tree::insert_unique_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1198 · function

```
insert_return_type boost::container::dtl::tree::insert_unique_node(BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 1198–1201

```
1200 Возвращает this->insert_unique_node(this->end(), boost::move(nh))
```

<a id="sym-1631050"></a>

## boost::container::dtl::tree::insert_unique_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1203 · function

```
insert_return_type boost::container::dtl::tree::insert_unique_node(const_iterator hint,BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 1203–1224

```
1205 Объявляет — insert_return_type irt;
1206 Если (!nh.empty())
1207   Объявляет — insert_commit_data data;
1208   Объявляет — std::pair<iterator,bool> ret = this->insert_unique_check(hint, key_of_value_t()(nh.value()), data);
1210   Если (ret.second)
1211     Записывает в irt.inserted значение true
1212     Записывает в irt.position значение iterator(this->icont().insert_unique_commit(*nh.get(), data))
1213     Вызывает nh.release()
1215   Иначе
1216     Записывает в irt.position значение ret.first
1217     Записывает в irt.node значение boost::move(nh)
1220 Иначе
1221   Записывает в irt.position значение this->end()
1223 Возвращает BOOST_MOVE_RET(insert_return_type, irt)
```

<a id="sym-1631051"></a>

## boost::container::dtl::tree::insert_equal_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1226 · function

```
iterator boost::container::dtl::tree::insert_equal_node(BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 1226–1235

```
1228 Если (nh.empty())
1229   Возвращает this->end()
1231 Иначе
1232   Объявляет — NodePtr const p(nh.release());
1233   Возвращает iterator(this->icont().insert_equal(*p))
```

<a id="sym-1631052"></a>

## boost::container::dtl::tree::insert_equal_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1237 · function

```
iterator boost::container::dtl::tree::insert_equal_node(const_iterator hint,BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 1237–1246

```
1239 Если (nh.empty())
1240   Возвращает this->end()
1242 Иначе
1243   Объявляет — NodePtr const p(nh.release());
1244   Возвращает iterator(this->icont().insert_equal(hint.get(), *p))
```

<a id="sym-1631053"></a>

## boost::container::dtl::tree::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1249 · function

```
void boost::container::dtl::tree::merge_unique(tree<T,KeyOfValue,C2,Allocator,Options> & source)
```

AST · строки 1249–1250

```
1250 Возвращает this->icont().merge_unique(source.icont())
```

<a id="sym-1631054"></a>

## boost::container::dtl::tree::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1253 · function

```
void boost::container::dtl::tree::merge_equal(tree<T,KeyOfValue,C2,Allocator,Options> & source)
```

AST · строки 1253–1254

```
1254 Возвращает this->icont().merge_equal(source.icont())
```

<a id="sym-1631055"></a>

## boost::container::dtl::tree::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1255 · function

```
void boost::container::dtl::tree::clear()
```

AST · строки 1255–1256

```
1256 Вызывает AllocHolder::clear(alloc_version())
```

<a id="sym-1631056"></a>

## boost::container::dtl::tree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1261 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::tree::find(const key_type & k)
```

AST · строки 1261–1262

```
1262 Возвращает iterator(this->icont().find(k))
```

<a id="sym-1631057"></a>

## boost::container::dtl::tree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1265 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::tree::find(const key_type & k) const
```

AST · строки 1265–1266

```
1266 Возвращает const_iterator(this->non_const_icont().find(k))
```

<a id="sym-1631058"></a>

## boost::container::dtl::tree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1271 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,iterator>::type boost::container::dtl::tree::find(const K & k)
```

AST · строки 1271–1272

```
1272 Возвращает iterator(this->icont().find(k, KeyNodeCompare(key_comp())))
```

<a id="sym-1631059"></a>

## boost::container::dtl::tree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1277 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,const_iterator>::type boost::container::dtl::tree::find(const K & k) const
```

AST · строки 1277–1278

```
1278 Возвращает const_iterator(this->non_const_icont().find(k, KeyNodeCompare(key_comp())))
```

<a id="sym-1631060"></a>

## boost::container::dtl::tree::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1281 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::tree::count(const key_type & k) const
```

AST · строки 1281–1282

```
1282 Возвращает size_type(this->icont().count(k))
```

<a id="sym-1631061"></a>

## boost::container::dtl::tree::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1287 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,size_type>::type boost::container::dtl::tree::count(const K & k) const
```

AST · строки 1287–1288

```
1288 Возвращает size_type(this->icont().count(k, KeyNodeCompare(key_comp())))
```

<a id="sym-1631062"></a>

## boost::container::dtl::tree::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1291 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::tree::contains(const key_type & x) const
```

AST · строки 1291–1292

```
1292 Возвращает this->find(x) != this->cend()
```

<a id="sym-1631063"></a>

## boost::container::dtl::tree::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1297 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,bool>::type boost::container::dtl::tree::contains(const K & x) const
```

AST · строки 1297–1298

```
1298 Возвращает this->find(x) != this->cend()
```

<a id="sym-1631064"></a>

## boost::container::dtl::tree::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1301 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::tree::lower_bound(const key_type & k)
```

AST · строки 1301–1302

```
1302 Возвращает iterator(this->icont().lower_bound(k))
```

<a id="sym-1631065"></a>

## boost::container::dtl::tree::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1305 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::tree::lower_bound(const key_type & k) const
```

AST · строки 1305–1306

```
1306 Возвращает const_iterator(this->non_const_icont().lower_bound(k))
```

<a id="sym-1631066"></a>

## boost::container::dtl::tree::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1311 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,iterator>::type boost::container::dtl::tree::lower_bound(const K & k)
```

AST · строки 1311–1312

```
1312 Возвращает iterator(this->icont().lower_bound(k, KeyNodeCompare(key_comp())))
```

<a id="sym-1631067"></a>

## boost::container::dtl::tree::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1317 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,const_iterator>::type boost::container::dtl::tree::lower_bound(const K & k) const
```

AST · строки 1317–1318

```
1318 Возвращает const_iterator(this->non_const_icont().lower_bound(k, KeyNodeCompare(key_comp())))
```

<a id="sym-1631068"></a>

## boost::container::dtl::tree::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1321 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::tree::upper_bound(const key_type & k)
```

AST · строки 1321–1322

```
1322 Возвращает iterator(this->icont().upper_bound(k))
```

<a id="sym-1631069"></a>

## boost::container::dtl::tree::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1325 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::tree::upper_bound(const key_type & k) const
```

AST · строки 1325–1326

```
1326 Возвращает const_iterator(this->non_const_icont().upper_bound(k))
```

<a id="sym-1631070"></a>

## boost::container::dtl::tree::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1331 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,iterator>::type boost::container::dtl::tree::upper_bound(const K & k)
```

AST · строки 1331–1332

```
1332 Возвращает iterator(this->icont().upper_bound(k, KeyNodeCompare(key_comp())))
```

<a id="sym-1631071"></a>

## boost::container::dtl::tree::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1337 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,const_iterator>::type boost::container::dtl::tree::upper_bound(const K & k) const
```

AST · строки 1337–1338

```
1338 Возвращает const_iterator(this->non_const_icont().upper_bound(k, KeyNodeCompare(key_comp())))
```

<a id="sym-1631072"></a>

## boost::container::dtl::tree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1341 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<iterator,iterator> boost::container::dtl::tree::equal_range(const key_type & k)
```

AST · строки 1341–1345

```
1343 Объявляет — std::pair<iiterator, iiterator> ret = this->icont().equal_range(k);
1344 Возвращает std::pair<iterator,iterator>(iterator(ret.first), iterator(ret.second))
```

<a id="sym-1631073"></a>

## boost::container::dtl::tree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1348 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<const_iterator,const_iterator> boost::container::dtl::tree::equal_range(const key_type & k) const
```

AST · строки 1348–1354

```
1350 Объявляет — std::pair<iiterator, iiterator> ret = this->non_const_icont().equal_range(k);
1352 Возвращает std::pair<const_iterator,const_iterator> (const_iterator(ret.first), const_iterator(ret.second))
```

<a id="sym-1631074"></a>

## boost::container::dtl::tree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1359 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,std::pair<iterator,iterator>>::type boost::container::dtl::tree::equal_range(const K & k)
```

AST · строки 1359–1364

```
1361 Объявляет — std::pair<iiterator, iiterator> ret = this->icont().equal_range(k, KeyNodeCompare(key_comp()));
1363 Возвращает std::pair<iterator,iterator>(iterator(ret.first), iterator(ret.second))
```

<a id="sym-1631075"></a>

## boost::container::dtl::tree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1369 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,std::pair<const_iterator,const_iterator>>::type boost::container::dtl::tree::equal_range(const K & k) const
```

AST · строки 1369–1375

```
1371 Объявляет — std::pair<iiterator, iiterator> ret = this->non_const_icont().equal_range(k, KeyNodeCompare(key_comp()));
1373 Возвращает std::pair<const_iterator,const_iterator> (const_iterator(ret.first), const_iterator(ret.second))
```

<a id="sym-1631076"></a>

## boost::container::dtl::tree::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1378 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<iterator,iterator> boost::container::dtl::tree::lower_bound_range(const key_type & k)
```

AST · строки 1378–1383

```
1380 Объявляет — std::pair<iiterator, iiterator> ret = this->icont().lower_bound_range(k);
1382 Возвращает std::pair<iterator,iterator>(iterator(ret.first), iterator(ret.second))
```

<a id="sym-1631077"></a>

## boost::container::dtl::tree::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1386 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<const_iterator,const_iterator> boost::container::dtl::tree::lower_bound_range(const key_type & k) const
```

AST · строки 1386–1392

```
1388 Объявляет — std::pair<iiterator, iiterator> ret = this->non_const_icont().lower_bound_range(k);
1390 Возвращает std::pair<const_iterator,const_iterator> (const_iterator(ret.first), const_iterator(ret.second))
```

<a id="sym-1631078"></a>

## boost::container::dtl::tree::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1397 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,std::pair<iterator,iterator>>::type boost::container::dtl::tree::lower_bound_range(const K & k)
```

AST · строки 1397–1402

```
1399 Объявляет — std::pair<iiterator, iiterator> ret = this->icont().lower_bound_range(k, KeyNodeCompare(key_comp()));
1401 Возвращает std::pair<iterator,iterator>(iterator(ret.first), iterator(ret.second))
```

<a id="sym-1631079"></a>

## boost::container::dtl::tree::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1407 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,std::pair<const_iterator,const_iterator>>::type boost::container::dtl::tree::lower_bound_range(const K & k) const
```

AST · строки 1407–1413

```
1409 Объявляет — std::pair<iiterator, iiterator> ret = this->non_const_icont().lower_bound_range(k, KeyNodeCompare(key_comp()));
1411 Возвращает std::pair<const_iterator,const_iterator> (const_iterator(ret.first), const_iterator(ret.second))
```

<a id="sym-1631080"></a>

## boost::container::dtl::tree::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1415 · function

```
void boost::container::dtl::tree::rebalance()
```

AST · строки 1415–1416

```
1416 Вызывает intrusive_tree_proxy_t::rebalance(this->icont())
```

<a id="sym-1631081"></a>

## boost::container::dtl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1419 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator ==(const tree & x,const tree & y)
```

AST · строки 1419–1420

```
1420 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1631082"></a>

## boost::container::dtl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1423 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator <(const tree & x,const tree & y)
```

AST · строки 1423–1424

```
1424 Возвращает ::boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1631083"></a>

## boost::container::dtl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1427 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator !=(const tree & x,const tree & y)
```

AST · строки 1427–1428

```
1428 Возвращает !(x == y)
```

<a id="sym-1631084"></a>

## boost::container::dtl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1431 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator >(const tree & x,const tree & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1431–1432

```
1432 Возвращает y < x
```

<a id="sym-1631085"></a>

## boost::container::dtl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1435 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator <=(const tree & x,const tree & y)
```

AST · строки 1435–1436

```
1436 Возвращает !(y < x)
```

<a id="sym-1631086"></a>

## boost::container::dtl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1439 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator >=(const tree & x,const tree & y)
```

AST · строки 1439–1440

```
1440 Возвращает !(x < y)
```

<a id="sym-1631087"></a>

## boost::container::dtl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 1442 · function

```
void boost::container::dtl::swap(tree & x,tree & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1442–1445

```
1445 Вызывает x.swap(y)
```

<a id="sym-1631088"></a>

## boost::container::dtl::value_init::value_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/value_init.hpp, строка 34 · function

```
BOOST_CONTAINER_FORCEINLINE boost::container::dtl::value_init::value_init()
```

Границы Ctags · строки 34–36

```
36 Пустое тело функции.
```

<a id="sym-1631089"></a>

## boost::container::dtl::value_init::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/value_init.hpp, строка 38 · function

```
BOOST_CONTAINER_FORCEINLINE boost::container::dtl::value_init::operator T&()
```

AST · строки 38–38

```
38 Возвращает m_t
```

<a id="sym-1631090"></a>

## boost::container::dtl::value_init::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/value_init.hpp, строка 40 · function

```
BOOST_CONTAINER_FORCEINLINE T & boost::container::dtl::value_init::get()
```

Границы Ctags · строки 40–40

```
40 Возвращает m_t
```

<a id="sym-1631091"></a>

## boost::container::dtl::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 46 · function

```
boost::container::dtl::tuple::tuple()
```

AST · строки 46–48

```
47 Инициализирует — : inherited(), m_head()
48 Пустое тело функции.
```

<a id="sym-1631092"></a>

## boost::container::dtl::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 51 · function

```
boost::container::dtl::tuple::tuple(U && u,Args &&...args)
```

AST · строки 51–53

```
52 Инициализирует — : inherited(::boost::forward<Args>(args)...), m_head(::boost::forward<U>(u))
53 Пустое тело функции.
```

<a id="sym-1631093"></a>

## boost::container::dtl::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 57 · function

```
boost::container::dtl::tuple::tuple(const tuple<VValues...> & other)
```

AST · строки 57–59

```
58 Инициализирует — : inherited(other.tail()), m_head(other.head())
59 Пустое тело функции.
```

<a id="sym-1631094"></a>

## boost::container::dtl::tuple::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 62 · function

```
tuple & boost::container::dtl::tuple::operator =(const tuple<VValues...> & other)
```

Границы Ctags · строки 62–67

```
64 Записывает в m_head значение other.head()
65 Записывает в tail() значение other.tail()
66 Возвращает this
```

<a id="sym-1631095"></a>

## boost::container::dtl::tuple::head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 69 · function

```
add_reference<Head>::type boost::container::dtl::tuple::head()
```

AST · строки 69–69

```
69 Возвращает m_head
```

<a id="sym-1631096"></a>

## boost::container::dtl::tuple::head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 70 · function

```
add_reference<const Head>::type boost::container::dtl::tuple::head() const
```

AST · строки 70–70

```
70 Возвращает m_head
```

<a id="sym-1631097"></a>

## boost::container::dtl::tuple::tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 72 · function

```
inherited & boost::container::dtl::tuple::tail()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 72–72

```
72 Возвращает *this
```

<a id="sym-1631098"></a>

## boost::container::dtl::tuple::tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 73 · function

```
const inherited & boost::container::dtl::tuple::tail() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 73–73

```
73 Возвращает *this
```

<a id="sym-1631099"></a>

## boost::container::dtl::forward_as_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 81 · function

```
tuple<Values &&...> boost::container::dtl::forward_as_tuple_impl(Values &&...values)
```

AST · строки 81–82

```
82 Возвращает tuple<Values&&...>(::boost::forward<Values>(values)...)
```

<a id="sym-1631100"></a>

## boost::container::dtl::get_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 111 · function

```
type boost::container::dtl::get_impl::get(tuple<Head,Values...> & t)
```

AST · строки 111–111

```
111 Возвращает Next::get(t.tail())
```

<a id="sym-1631101"></a>

## boost::container::dtl::get_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 112 · function

```
const_type boost::container::dtl::get_impl::get(const tuple<Head,Values...> & t)
```

AST · строки 112–112

```
112 Возвращает Next::get(t.tail())
```

<a id="sym-1631102"></a>

## boost::container::dtl::get_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 121 · function

```
type boost::container::dtl::get_impl::get(tuple<Head,Values...> & t)
```

Возвращает результат t.head без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает t.head()
```

<a id="sym-1631103"></a>

## boost::container::dtl::get_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 122 · function

```
const_type boost::container::dtl::get_impl::get(const tuple<Head,Values...> & t)
```

Возвращает результат t.head без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает t.head()
```

<a id="sym-1631104"></a>

## boost::container::dtl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 126 · function

```
get_impl<I,tuple<Values...>>::type boost::container::dtl::get(tuple<Values...> & t)
```

AST · строки 126–127

```
127 Возвращает get_impl<I, tuple<Values...> >::get(t)
```

<a id="sym-1631105"></a>

## boost::container::dtl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/variadic_templates_tools.hpp, строка 130 · function

```
get_impl<I,tuple<Values...>>::const_type boost::container::dtl::get(const tuple<Values...> & t)
```

AST · строки 130–131

```
131 Возвращает get_impl<I, tuple<Values...> >::get(t)
```

<a id="sym-1631106"></a>

## boost::container::dtl::impl::has_version::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/version_type.hpp, строка 57 · prototype

```
two boost::container::dtl::impl::has_version::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631107"></a>

## boost::container::dtl::impl::has_version::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/version_type.hpp, строка 58 · prototype

```
char boost::container::dtl::impl::has_version::test(const typename U::version *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631108"></a>

## boost::container::dtl::impl::has_version::dummy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/version_type.hpp, строка 61 · function

```
void boost::container::dtl::impl::has_version::dummy()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1631109"></a>

## boost::container::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/workaround.hpp, строка 162 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::container::ignore(T1 const &)
```

AST · строки 162–163

```
163 Пустое тело функции.
```

<a id="sym-1631110"></a>

## boost::container::devector::to_internal_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 189 · function

```
size_type boost::container::devector::to_internal_capacity(size_type desired_capacity)
```

AST · строки 189–196

```
191 Объявляет — const size_type rounder = devector_min_free_fraction - 2u;
192 Объявляет — const size_type divisor = devector_min_free_fraction - 1u;
193 Объявляет — size_type const nc = ((desired_capacity + rounder) / divisor) * devector_min_free_fraction;
194 Вызывает BOOST_ASSERT(desired_capacity <= (nc - nc / devector_min_free_fraction))
195 Возвращает nc
```

<a id="sym-1631111"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 212 · function

```
boost::container::devector::devector()
```

Границы Ctags · строки 212–214

```
214 Пустое тело функции.
```

<a id="sym-1631112"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 224 · function

```
boost::container::devector::devector(const allocator_type & allocator)
```

AST · строки 224–226

```
225 Инициализирует — : m_(allocator)
226 Пустое тело функции.
```

<a id="sym-1631113"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 238 · function

```
boost::container::devector::devector(size_type n,reserve_only_tag_t,const allocator_type & allocator=allocator_type ())
```

AST · строки 238–240

```
239 Инициализирует — : m_(reserve_only_tag_t(), allocator, to_internal_capacity(n))
240 Пустое тело функции.
```

<a id="sym-1631114"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 254 · function

```
boost::container::devector::devector(size_type front_free_cap,size_type back_free_cap,reserve_only_tag_t,const allocator_type & allocator=allocator_type ())
```

AST · строки 254–256

```
255 Инициализирует — : m_(reserve_only_tag_t(), allocator, front_free_cap, back_free_cap)
256 Пустое тело функции.
```

<a id="sym-1631115"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 271 · function

```
boost::container::devector::devector(size_type n,const allocator_type & allocator=allocator_type ())
```

AST · строки 271–278

```
272 Инициализирует — : m_(reserve_uninitialized_t(), allocator, n)
274 Объявляет — allocation_guard buffer_guard(m_.buffer, m_.capacity, get_allocator_ref());
275 Вызывает boost::container::uninitialized_value_init_alloc_n(get_allocator_ref(), n, this->priv_raw_begin())
276 Вызывает buffer_guard.release()
277 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631116"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 291 · function

```
boost::container::devector::devector(size_type n,default_init_t,const allocator_type & allocator=allocator_type ())
```

AST · строки 291–298

```
292 Инициализирует — : m_(reserve_uninitialized_t(), allocator, n)
294 Объявляет — allocation_guard buffer_guard(m_.buffer, m_.capacity, get_allocator_ref());
295 Вызывает boost::container::uninitialized_default_init_alloc_n(get_allocator_ref(), n, this->priv_raw_begin())
296 Вызывает buffer_guard.release()
297 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631117"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 313 · function

```
boost::container::devector::devector(size_type n,const T & value,const allocator_type & allocator=allocator_type ())
```

AST · строки 313–318

```
314 Инициализирует — : m_(reserve_uninitialized_t(), allocator, n)
316 Вызывает construct_from_range(cvalue_iterator(value, n), cvalue_iterator())
317 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631118"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 343 · function

```
boost::container::devector::devector(InputIterator first,InputIterator last,const allocator_type & allocator=allocator_type ()BOOST_CONTAINER_DOCIGN (BOOST_MOVE_I typename dtl::disable_if_or<void BOOST_MOVE_I dtl::is_convertible<InputIterator BOOST_MOVE_I size_type> BOOST_MOVE_I dtl::is_not_input_iterator<InputIterator>>::type * =0))
```

AST с фрагментами · строки 343–364

```
351 Инициализирует — : m_(allocator)
353 Операция — BOOST_CONTAINER_TRY{ while (first != last) { this->emplace_back(*first++); } BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631119"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 369 · function

```
boost::container::devector::devector(ForwardIterator first,ForwardIterator last,const allocator_type & allocator=allocator_type ()BOOST_CONTAINER_DOCIGN (BOOST_MOVE_I typename dtl::disable_if_or<void BOOST_MOVE_I dtl::is_convertible<ForwardIterator BOOST_MOVE_I size_type> BOOST_MOVE_I dtl::is_input_iterator<ForwardIterator>>::type * =0))
```

AST · строки 369–381

```
377 Инициализирует — : m_(reserve_uninitialized_t(), allocator, boost::container::iterator_udistance(first, last))
379 Вызывает this->construct_from_range(first, last)
380 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631120"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 398 · function

```
boost::container::devector::devector(const devector & x)
```

AST · строки 398–403

```
399 Инициализирует — : m_(reserve_uninitialized_t(), allocator_traits_type::select_on_container_copy_construction(x.get_allocator_ref()), x.size())
401 Вызывает this->construct_from_range(x.begin(), x.end())
402 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631121"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 418 · function

```
boost::container::devector::devector(const devector & x,const allocator_type & allocator)
```

AST · строки 418–423

```
419 Инициализирует — : m_(reserve_uninitialized_t(), allocator, x.size())
421 Вызывает this->construct_from_range(x.begin(), x.end())
422 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631122"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 437 · function

```
boost::container::devector::devector(BOOST_RV_REF (devector)rhs)
```

Границы Ctags · строки 437–442

```
440 Вызывает BOOST_ASSERT( invariants_ok())
441 Вызывает BOOST_ASSERT(rhs.invariants_ok())
```

<a id="sym-1631123"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 456 · function

```
boost::container::devector::devector(BOOST_RV_REF (devector)rhs,const allocator_type & allocator)
```

Границы Ctags · строки 456–467

```
461 Записывает в rhs.m_.capacity значение 0u
462 Записывает в rhs.m_.buffer значение pointer()
463 Записывает в rhs.m_.front_idx значение 0
464 Записывает в rhs.m_.back_idx значение 0
465 Вызывает BOOST_ASSERT( invariants_ok())
466 Вызывает BOOST_ASSERT(rhs.invariants_ok())
```

<a id="sym-1631124"></a>

## boost::container::devector::devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 473 · function

```
boost::container::devector::devector(const std::initializer_list<T> & il,const allocator_type & allocator=allocator_type ())
```

AST · строки 473–478

```
474 Инициализирует — : m_(reserve_uninitialized_t(), allocator, il.size())
476 Вызывает this->construct_from_range(il.begin(), il.end())
477 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631125"></a>

## boost::container::devector::~devector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 487 · function

```
boost::container::devector::~devector()
```

AST · строки 487–491

```
489 Вызывает destroy_elements(m_.buffer + m_.front_idx, m_.buffer + m_.back_idx)
490 Вызывает deallocate_buffer()
```

<a id="sym-1631126"></a>

## boost::container::devector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 515 · function

```
devector & boost::container::devector::operator =(BOOST_COPY_ASSIGN_REF (devector)rhs)
```

Границы Ctags · строки 515–550

```
517 Объявляет — const devector &x = rhs;
518 Если (this == &x)
518   Возвращает *this
520 Объявляет — const bool do_propagate = allocator_traits_type::propagate_on_container_copy_assignment::value;
521 Вложенное определение — BOOST_IF_CONSTEXPR(do_propagate)
537 Объявляет — size_type n = x.size();
538 Если (m_.capacity >= n)
540   Вызывает this->overwrite_buffer(x.begin(), x.end())
542 Иначе
544   Вызывает this->allocate_and_copy_range(x.begin(), x.end())
547 Вызывает BOOST_ASSERT(invariants_ok())
549 Возвращает *this
```

<a id="sym-1631127"></a>

## boost::container::devector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 570 · function

```
devector & boost::container::devector::operator =(BOOST_RV_REF (devector)x)
```

Границы Ctags · строки 570–585

```
574 Если (BOOST_LIKELY(this != &x))
577   Объявляет — const bool can_steal_resources_alloc = allocator_traits_type::propagate_on_container_move_assignment::value || allocator_traits_type::is_always_equal::value;
580   Объявляет — dtl::bool_<can_steal_resources_alloc> flag;
581   Вызывает this->priv_move_assign(boost::move(x), flag)
583 Вызывает BOOST_ASSERT(invariants_ok())
584 Возвращает *this
```

<a id="sym-1631128"></a>

## boost::container::devector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 607 · function

```
devector & boost::container::devector::operator =(std::initializer_list<T> il)
```

Границы Ctags · строки 607–611

```
609 Вызывает this->assign(il.begin(), il.end())
610 Возвращает *this
```

<a id="sym-1631129"></a>

## boost::container::devector::overwrite_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 672 · prototype

```
boost::container::devector::overwrite_buffer(first,last)
```

Вхождение вызова · строки 672–672

```
672 В теле другой функции вызывается overwrite_buffer(first, last). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1631130"></a>

## boost::container::devector::allocate_and_copy_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 676 · prototype

```
boost::container::devector::allocate_and_copy_range(first,last)
```

Вхождение вызова · строки 676–676

```
676 В теле другой функции вызывается allocate_and_copy_range(first, last). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1631131"></a>

## boost::container::devector::BOOST_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 679 · prototype

```
boost::container::devector::BOOST_ASSERT(invariants_ok ())
```

[Одноимённые определения макроса](macros.md#macro-52)

Употребления имени в той же области · [строка 194](symbols-1632.md#sym-1631110) · [строка 277](symbols-1632.md#sym-1631115) · [строка 297](symbols-1632.md#sym-1631116) · [строка 317](symbols-1632.md#sym-1631117)

<a id="sym-1631132"></a>

## boost::container::devector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 704 · function

```
void boost::container::devector::assign(size_type n,const T & u)
```

AST · строки 704–709

```
706 Объявляет — cvalue_iterator first(u, n);
707 Объявляет — cvalue_iterator last;
708 Вызывает this->assign(first, last)
```

<a id="sym-1631133"></a>

## boost::container::devector::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 713 · function

```
void boost::container::devector::assign(std::initializer_list<T> il)
```

AST · строки 713–716

```
715 Вызывает this->assign(il.begin(), il.end())
```

<a id="sym-1631134"></a>

## boost::container::devector::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 725 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::devector::get_allocator() const
```

AST · строки 725–728

```
727 Возвращает static_cast<const allocator_type&>(m_)
```

<a id="sym-1631135"></a>

## boost::container::devector::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 731 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const allocator_type & boost::container::devector::get_stored_allocator() const
```

Границы Ctags · строки 731–734

```
733 Возвращает static_cast<const allocator_type&>(m_)
```

<a id="sym-1631136"></a>

## boost::container::devector::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 737 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type & boost::container::devector::get_stored_allocator()
```

Границы Ctags · строки 737–740

```
739 Возвращает static_cast<allocator_type&>(m_)
```

<a id="sym-1631137"></a>

## boost::container::devector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 751 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::devector::begin()
```

Границы Ctags · строки 751–754

```
753 Возвращает m_.buffer + m_.front_idx
```

<a id="sym-1631138"></a>

## boost::container::devector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 763 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::devector::begin() const
```

Границы Ctags · строки 763–766

```
765 Возвращает m_.buffer + m_.front_idx
```

<a id="sym-1631139"></a>

## boost::container::devector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 774 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::devector::end()
```

Границы Ctags · строки 774–777

```
776 Возвращает m_.buffer + m_.back_idx
```

<a id="sym-1631140"></a>

## boost::container::devector::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 785 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::devector::end() const
```

Границы Ctags · строки 785–788

```
787 Возвращает m_.buffer + m_.back_idx
```

<a id="sym-1631141"></a>

## boost::container::devector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 797 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::devector::rbegin()
```

Возвращает результат reverse_iterator с аргументами m_.buffer + m_.back_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 797–800

```
799 Возвращает reverse_iterator(m_.buffer + m_.back_idx)
```

<a id="sym-1631142"></a>

## boost::container::devector::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 810 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::devector::rbegin() const
```

Возвращает результат const_reverse_iterator с аргументами m_.buffer + m_.back_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–813

```
812 Возвращает const_reverse_iterator(m_.buffer + m_.back_idx)
```

<a id="sym-1631143"></a>

## boost::container::devector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 822 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::devector::rend()
```

Возвращает результат reverse_iterator с аргументами m_.buffer + m_.front_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 822–825

```
824 Возвращает reverse_iterator(m_.buffer + m_.front_idx)
```

<a id="sym-1631144"></a>

## boost::container::devector::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 834 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::devector::rend() const
```

Возвращает результат const_reverse_iterator с аргументами m_.buffer + m_.front_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 834–837

```
836 Возвращает const_reverse_iterator(m_.buffer + m_.front_idx)
```

<a id="sym-1631145"></a>

## boost::container::devector::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 846 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::devector::cbegin() const
```

AST · строки 846–849

```
848 Возвращает m_.buffer + m_.front_idx
```

<a id="sym-1631146"></a>

## boost::container::devector::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 856 · function

```
const_iterator boost::container::devector::cend() const
```

Границы Ctags · строки 856–859

```
858 Возвращает m_.buffer + m_.back_idx
```

<a id="sym-1631147"></a>

## boost::container::devector::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 869 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::devector::crbegin() const
```

Возвращает результат const_reverse_iterator с аргументами m_.buffer + m_.back_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–872

```
871 Возвращает const_reverse_iterator(m_.buffer + m_.back_idx)
```

<a id="sym-1631148"></a>

## boost::container::devector::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 881 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::devector::crend() const
```

Возвращает результат const_reverse_iterator с аргументами m_.buffer + m_.front_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 881–884

```
883 Возвращает const_reverse_iterator(m_.buffer + m_.front_idx)
```

<a id="sym-1631149"></a>

## boost::container::devector::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 894 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::devector::empty() const
```

Результат определяет оператор == для левого операнда m_.front_idx и правого операнда m_.back_idx.

Границы Ctags · строки 894–897

```
896 Возвращает m_.front_idx == m_.back_idx
```

<a id="sym-1631150"></a>

## boost::container::devector::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 905 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::devector::size() const
```

Возвращает результат size_type с аргументами m_.back_idx - m_.front_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 905–908

```
907 Возвращает size_type(m_.back_idx - m_.front_idx)
```

<a id="sym-1631151"></a>

## boost::container::devector::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 916 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::devector::max_size() const
```

AST · строки 916–921

```
918 Объявляет — size_type alloc_max = allocator_traits_type::max_size(get_allocator_ref());
919 Объявляет — size_type size_type_max = (size_type)-1;
920 Возвращает (alloc_max <= size_type_max) ? size_type(alloc_max) : size_type_max
```

<a id="sym-1631152"></a>

## boost::container::devector::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 933 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::devector::capacity() const
```

AST · строки 933–937

```
935 Объявляет — size_type const cap_reserve = m_.capacity/devector_min_free_fraction;
936 Возвращает m_.capacity > cap_reserve ? (m_.capacity - cap_reserve) : 0u
```

<a id="sym-1631153"></a>

## boost::container::devector::front_free_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 946 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::devector::front_free_capacity() const
```

AST · строки 946–949

```
948 Возвращает m_.front_idx
```

<a id="sym-1631154"></a>

## boost::container::devector::back_free_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 958 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::devector::back_free_capacity() const
```

Возвращает результат size_type с аргументами m_.capacity - m_.back_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–961

```
960 Возвращает size_type(m_.capacity - m_.back_idx)
```

<a id="sym-1631155"></a>

## boost::container::devector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 980 · function

```
void boost::container::devector::resize(size_type sz)
```

Передаёт управление this->resize_back с аргументами sz. Сам вызов записан как отдельная инструкция.

AST · строки 980–983

```
982 Вызывает this->resize_back(sz)
```

<a id="sym-1631156"></a>

## boost::container::devector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 989 · function

```
void boost::container::devector::resize(size_type sz,default_init_t)
```

Передаёт управление this->resize_back с аргументами sz, default_init. Сам вызов записан как отдельная инструкция.

AST · строки 989–992

```
991 Вызывает this->resize_back(sz, default_init)
```

<a id="sym-1631157"></a>

## boost::container::devector::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1010 · function

```
void boost::container::devector::resize(size_type sz,const T & c)
```

Передаёт управление this->resize_back с аргументами sz, c. Сам вызов записан как отдельная инструкция.

AST · строки 1010–1013

```
1012 Вызывает this->resize_back(sz, c)
```

<a id="sym-1631158"></a>

## boost::container::devector::resize_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1033 · function

```
void boost::container::devector::resize_front(size_type sz)
```

AST · строки 1033–1037

```
1035 Вызывает resize_front_impl(sz)
1036 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631159"></a>

## boost::container::devector::resize_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1056 · function

```
void boost::container::devector::resize_front(size_type sz,default_init_t)
```

AST · строки 1056–1060

```
1058 Вызывает resize_front_impl(sz, default_init)
1059 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631160"></a>

## boost::container::devector::resize_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1079 · function

```
void boost::container::devector::resize_front(size_type sz,const T & c)
```

AST · строки 1079–1083

```
1081 Вызывает resize_front_impl(sz, c)
1082 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631161"></a>

## boost::container::devector::resize_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1103 · function

```
void boost::container::devector::resize_back(size_type sz)
```

AST · строки 1103–1107

```
1105 Вызывает resize_back_impl(sz)
1106 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631162"></a>

## boost::container::devector::resize_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1126 · function

```
void boost::container::devector::resize_back(size_type sz,default_init_t)
```

AST · строки 1126–1130

```
1128 Вызывает resize_back_impl(sz, default_init)
1129 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631163"></a>

## boost::container::devector::resize_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1148 · function

```
void boost::container::devector::resize_back(size_type sz,const T & c)
```

AST · строки 1148–1152

```
1150 Вызывает resize_back_impl(sz, c)
1151 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631164"></a>

## boost::container::devector::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1170 · function

```
void boost::container::devector::reserve(size_type new_capacity)
```

AST · строки 1170–1181

```
1172 Если (this->capacity() < new_capacity)
1173   Объявляет — const size_type rounder = devector_min_free_fraction - 2u;
1174   Объявляет — const size_type divisor = devector_min_free_fraction - 1u;
1175   Объявляет — size_type const nc = ((new_capacity + rounder)/divisor)*devector_min_free_fraction;
1176   Вызывает BOOST_ASSERT(new_capacity <= (nc - nc / devector_min_free_fraction))
1177   Объявляет — size_type const sz = this->size();
1178   Вызывает reallocate_at(nc, (nc-sz)/2u)
1180 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631165"></a>

## boost::container::devector::reserve_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1199 · function

```
void boost::container::devector::reserve_front(size_type new_capacity)
```

AST · строки 1199–1206

```
1201 Если (front_capacity() >= new_capacity)
1201   Завершает вызов без значения
1203 Вызывает reallocate_at(new_capacity + back_free_capacity(), new_capacity - size())
1205 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631166"></a>

## boost::container::devector::reserve_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1224 · function

```
void boost::container::devector::reserve_back(size_type new_capacity)
```

AST · строки 1224–1231

```
1226 Если (back_capacity() >= new_capacity)
1226   Завершает вызов без значения
1228 Вызывает reallocate_at(new_capacity + front_free_capacity(), m_.front_idx)
1230 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631167"></a>

## boost::container::devector::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1245 · function

```
void boost::container::devector::shrink_to_fit()
```

AST · строки 1245–1249

```
1247 Если (this->front_capacity() || this->back_capacity())
1248   Вызывает this->reallocate_at(size(), 0)
```

<a id="sym-1631168"></a>

## boost::container::devector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1261 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::devector::operator [](size_type n)
```

AST · строки 1261–1265

```
1263 Вызывает BOOST_ASSERT(n < size())
1264 Возвращает m_.buffer[m_.front_idx + n]
```

<a id="sym-1631169"></a>

## boost::container::devector::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1275 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::devector::operator [](size_type n) const
```

AST · строки 1275–1279

```
1277 Вызывает BOOST_ASSERT(n < size())
1278 Возвращает m_.buffer[m_.front_idx + n]
```

<a id="sym-1631170"></a>

## boost::container::devector::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1293 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::devector::nth(size_type n)
```

Границы Ctags · строки 1293–1297

```
1295 Вызывает BOOST_ASSERT(n <= size())
1296 Возвращает iterator(m_.buffer + (m_.front_idx + n))
```

<a id="sym-1631171"></a>

## boost::container::devector::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1311 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::devector::nth(size_type n) const
```

Границы Ctags · строки 1311–1315

```
1313 Вызывает BOOST_ASSERT(n <= size())
1314 Возвращает const_iterator(m_.buffer + (m_.front_idx + n))
```

<a id="sym-1631172"></a>

## boost::container::devector::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1328 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::devector::index_of(iterator p)
```

Границы Ctags · строки 1328–1333

```
1330 Вызывает BOOST_ASSERT(p >= begin())
1331 Вызывает BOOST_ASSERT(p <= end())
1332 Возвращает static_cast<size_type>(p - this->begin())
```

<a id="sym-1631173"></a>

## boost::container::devector::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1346 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::devector::index_of(const_iterator p) const
```

AST · строки 1346–1351

```
1348 Вызывает BOOST_ASSERT(p >= cbegin())
1349 Вызывает BOOST_ASSERT(p <= cend())
1350 Возвращает static_cast<size_type>(p - this->cbegin())
```

<a id="sym-1631174"></a>

## boost::container::devector::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1361 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::devector::at(size_type n)
```

AST · строки 1361–1366

```
1363 Если (size() <= n)
1364   Вызывает throw_out_of_range("devector::at out of range")
1365 Возвращает (*this)[n]
```

<a id="sym-1631175"></a>

## boost::container::devector::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1376 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::devector::at(size_type n) const
```

AST · строки 1376–1381

```
1378 Если (size() <= n)
1379   Вызывает throw_out_of_range("devector::at out of range")
1380 Возвращает (*this)[n]
```

<a id="sym-1631176"></a>

## boost::container::devector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1391 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::devector::front()
```

Границы Ctags · строки 1391–1396

```
1393 Вызывает BOOST_ASSERT(!empty())
1395 Возвращает m_.buffer[m_.front_idx]
```

<a id="sym-1631177"></a>

## boost::container::devector::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1406 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::devector::front() const
```

Границы Ctags · строки 1406–1411

```
1408 Вызывает BOOST_ASSERT(!empty())
1410 Возвращает m_.buffer[m_.front_idx]
```

<a id="sym-1631178"></a>

## boost::container::devector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1421 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::devector::back()
```

Границы Ctags · строки 1421–1426

```
1423 Вызывает BOOST_ASSERT(!empty())
1425 Возвращает m_.buffer[m_.back_idx - 1u]
```

<a id="sym-1631179"></a>

## boost::container::devector::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1436 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::devector::back() const
```

Границы Ctags · строки 1436–1441

```
1438 Вызывает BOOST_ASSERT(!empty())
1440 Возвращает m_.buffer[m_.back_idx - 1u]
```

<a id="sym-1631180"></a>

## boost::container::devector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1451 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD T * boost::container::devector::data()
```

Границы Ctags · строки 1451–1454

```
1453 Возвращает boost::movelib::to_raw_pointer(m_.buffer) + m_.front_idx
```

<a id="sym-1631181"></a>

## boost::container::devector::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1464 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const T * boost::container::devector::data() const
```

Границы Ctags · строки 1464–1467

```
1466 Возвращает boost::movelib::to_raw_pointer(m_.buffer) + m_.front_idx
```

<a id="sym-1631182"></a>

## boost::container::devector::emplace_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1489 · function

```
reference boost::container::devector::emplace_front(Args &&...args)
```

AST · строки 1489–1504

```
1491 Если (BOOST_LIKELY(front_free_capacity() != 0))
1493   Объявляет — pointer const p = m_.buffer + (m_.front_idx - 1u);
1494   Вызывает this->alloc_construct(p, boost::forward<Args>(args)...)
1495   Операция — --m_.front_idx
1496   Вызывает BOOST_ASSERT(invariants_ok())
1497   Возвращает *p
1499 Иначе
1501   Операция — typedef dtl::insert_emplace_proxy<allocator_type, Args...> proxy_t;
1502   Возвращает *this->insert_range_slow_path(this->begin(), 1, proxy_t(::boost::forward<Args>(args)...))
```

<a id="sym-1631183"></a>

## boost::container::devector::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1526 · prototype

```
boost::container::devector::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_DEVECTOR_EMPLACE_FRONT)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1631184"></a>

## boost::container::devector::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1562 · prototype

```
void boost::container::devector::push_front(T && x)
```

Комментарий исходника

```
[MoveInsertable]: http://en.cppreference.com/w/cpp/concept/MoveInsertable

**Effects**: Move constructs a new element at the front of the devector using `x`.
Invalidates iterators if reallocation is needed.
(`front_free_capacity() == 0`)

**Requires**: `T` shall be [MoveInsertable] into `*this`.

**Exceptions**: Strong exception guarantee, not regarding the state of `x`.

**Complexity**: Amortized constant in the size of `*this`.
(Constant, if `front_free_capacity() > 0`)
```

<a id="sym-1631185"></a>

## boost::container::devector::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1577 · function

```
void boost::container::devector::pop_front()
```

Границы Ctags · строки 1577–1583

```
1579 Вызывает BOOST_ASSERT(!empty())
1580 Вызывает allocator_traits_type::destroy(get_allocator_ref(), boost::movelib::to_raw_pointer(m_.buffer + m_.front_idx))
1581 Операция — ++m_.front_idx
1582 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631186"></a>

## boost::container::devector::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1605 · function

```
reference boost::container::devector::emplace_back(Args &&...args)
```

AST · строки 1605–1618

```
1607 Если (BOOST_LIKELY(this->back_free_capacity() != 0))
1608   Объявляет — pointer const p = m_.buffer + m_.back_idx;
1609   Вызывает this->alloc_construct(p, boost::forward<Args>(args)...)
1610   Операция — ++m_.back_idx
1611   Вызывает BOOST_ASSERT(invariants_ok())
1612   Возвращает *p
1614 Иначе
1615   Операция — typedef dtl::insert_emplace_proxy<allocator_type, Args...> proxy_t;
1616   Возвращает *this->insert_range_slow_path(this->end(), 1, proxy_t(::boost::forward<Args>(args)...))
```

<a id="sym-1631187"></a>

## boost::container::devector::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1638 · prototype

```
boost::container::devector::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_DEVECTOR_EMPLACE_BACK)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1631188"></a>

## boost::container::devector::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1675 · prototype

```
void boost::container::devector::push_back(T && x)
```

Комментарий исходника

```
[MoveInsertable]: http://en.cppreference.com/w/cpp/concept/MoveInsertable

**Effects**: Move constructs a new element at the back of the devector using `x`.
Invalidates iterators if reallocation is needed.
(`back_free_capacity() == 0`)

**Requires**: `T` shall be [MoveInsertable] into `*this`.

**Exceptions**: Strong exception guarantee, not regarding the state of `x`.

**Complexity**: Amortized constant in the size of `*this`.
(Constant, if `back_free_capacity() > 0`)
```

<a id="sym-1631189"></a>

## boost::container::devector::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1690 · function

```
void boost::container::devector::pop_back()
```

Границы Ctags · строки 1690–1696

```
1692 Вызывает BOOST_ASSERT(! empty())
1693 Операция — --m_.back_idx
1694 Вызывает allocator_traits_type::destroy(get_allocator_ref(), boost::movelib::to_raw_pointer(m_.buffer + m_.back_idx))
1695 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631190"></a>

## boost::container::devector::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1719 · function

```
iterator boost::container::devector::emplace(const_iterator position,Args &&...args)
```

AST · строки 1719–1773

```
1721 Вызывает BOOST_ASSERT(position >= begin())
1722 Вызывает BOOST_ASSERT(position <= end())
1723 Операция — typedef dtl::insert_emplace_proxy<allocator_type, Args...> proxy_t;
1724 Объявляет — bool prefer_move_back;
1725 Если (position == end())
1726   Если (back_free_capacity())
1728     Объявляет — pointer const p = m_.buffer + m_.back_idx;
1729     Вызывает this->alloc_construct(p, boost::forward<Args>(args)...)
1730     Операция — ++m_.back_idx
1731     Возвращает iterator(p)
1733   Записывает в prefer_move_back значение true
1735 Иначе
1735   Если (position == begin())
1736     Если (front_free_capacity())
1738       Объявляет — pointer const p = m_.buffer + (m_.front_idx - 1);
1739       Вызывает this->alloc_construct(p, boost::forward<Args>(args)...)
1740       Операция — --m_.front_idx
1741       Возвращает iterator(p)
1743     Записывает в prefer_move_back значение false
1745   Иначе
1746     Объявляет — iterator nonconst_pos = unconst_iterator(position);
1747     Записывает в prefer_move_back значение should_move_back(position)
1749     Если (prefer_move_back)
1750       Если (back_free_capacity())
1751         Вызывает boost::container::expand_forward_and_insert_nonempty_middle_alloc ( get_allocator_ref() , boost::movelib::to_raw_pointer(nonconst_pos) , this->priv_raw_end() , 1, proxy_t(::boost::forward<Args>(args)...))
1756         Операция — ++m_.back_idx
1757         Возвращает nonconst_pos
1760     Иначе
1761       Если (front_free_capacity())
1762         Вызывает boost::container::expand_backward_and_insert_nonempty_middle_alloc (get_allocator_ref() , this->priv_raw_begin() , boost::movelib::to_raw_pointer(nonconst_pos) , 1, proxy_t(::boost::forward<Args>(args)...))
1767         Операция — --m_.front_idx
1768         Возвращает --nonconst_pos
1772 Возвращает this->insert_range_slow_path(position, 1, proxy_t(::boost::forward<Args>(args)...))
```

<a id="sym-1631191"></a>

## boost::container::devector::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1835 · prototype

```
boost::container::devector::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_DEVECTOR_EMPLACE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1631192"></a>

## boost::container::devector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1877 · prototype

```
iterator boost::container::devector::insert(const_iterator position,T && x)
```

Комментарий исходника

```
**Effects**: Move constructs a new element before the element pointed by `position`,
using `x` as constructor argument. Invalidates iterators if reallocation is needed.

**Requires**: `T` shall be [MoveInsertable] into `*this` and and [CopyAssignable].

**Returns**: Iterator pointing to the newly constructed element.

**Exceptions**: Strong exception guarantee if `T` is `NothrowConstructible`
and `NothrowAssignable` (not regarding the state of `x`),
Basic exception guarantee otherwise.

**Complexity**: Linear in the size of `*this`.

[MoveInsertable]: http://en.cppreference.com/w/cpp/concept/MoveInsertable
[CopyAssignable]: http://en.cppreference.com/w/cpp/concept/CopyAssignable
```

<a id="sym-1631193"></a>

## boost::container::devector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1898 · function

```
iterator boost::container::devector::insert(const_iterator position,size_type n,const T & x)
```

AST · строки 1898–1903

```
1900 Объявляет — cvalue_iterator first(x, n);
1901 Объявляет — cvalue_iterator last = first + n;
1902 Возвращает this->insert_range(position, first, last)
```

<a id="sym-1631194"></a>

## boost::container::devector::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1962 · prototype

```
iterator rit (this->+insert_index) boost::container::devector::begin()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2703](symbols-1632.md#sym-1631239) · [строка 2807](symbols-1632.md#sym-1631240)

<a id="sym-1631195"></a>

## boost::container::devector::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 1987 · function

```
iterator boost::container::devector::insert(const_iterator position,std::initializer_list<T> il)
```

AST · строки 1987–1990

```
1989 Возвращает this->insert(position, il.begin(), il.end())
```

<a id="sym-1631196"></a>

## boost::container::devector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2011 · function

```
iterator boost::container::devector::erase(const_iterator position)
```

Возвращает результат erase с аргументами position, position + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2011–2014

```
2013 Возвращает erase(position, position + 1)
```

<a id="sym-1631197"></a>

## boost::container::devector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2035 · function

```
iterator boost::container::devector::erase(const_iterator first,const_iterator last)
```

AST · строки 2035–2040

```
2037 Объявляет — iterator nc_first = unconst_iterator(first);
2038 Объявляет — iterator nc_last = unconst_iterator(last);
2039 Возвращает erase(nc_first, nc_last)
```

<a id="sym-1631198"></a>

## boost::container::devector::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2060 · function

```
iterator boost::container::devector::erase(iterator first,iterator last)
```

AST · строки 2060–2095

```
2062 Объявляет — size_type front_distance = pos_to_index(last);
2063 Объявляет — size_type back_distance = size_type(end() - first);
2064 Объявляет — size_type n = boost::container::iterator_udistance(first, last);
2066 Если (front_distance < back_distance)
2069   Вызывает boost::container::move_backward(begin(), first, last)
2071   Цикл — for (iterator i = begin(); i != begin() + n; ++i)
2073     Вызывает allocator_traits_type::destroy(get_allocator_ref(), boost::movelib::to_raw_pointer(i))
2076   Вызывает m_.set_front_idx(m_.front_idx + n)
2078   Вызывает BOOST_ASSERT(invariants_ok())
2079   Возвращает last
2081 Иначе
2083   Вызывает boost::container::move(last, end(), first)
2085   Цикл — for (iterator i = end() - n; i != end(); ++i)
2087     Вызывает allocator_traits_type::destroy(get_allocator_ref(), boost::movelib::to_raw_pointer(i))
2090   Вызывает m_.set_back_idx(m_.back_idx - n)
2092   Вызывает BOOST_ASSERT(invariants_ok())
2093   Возвращает first
```

<a id="sym-1631199"></a>

## boost::container::devector::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2111 · function

```
void boost::container::devector::swap(devector & b)
```

Границы Ctags с фрагментами · строки 2111–2129

```
2115 Объявляет — BOOST_CONSTEXPR_OR_CONST bool propagate_alloc = allocator_traits_type::propagate_on_container_swap::value;
2116 Вызывает BOOST_ASSERT(propagate_alloc || get_allocator_ref() == b.get_allocator_ref())
2118 Вызывает swap_big_big(*this, b)
2121 Вызывает boost::adl_move_swap(m_.front_idx, b.m_.front_idx)
2122 Вызывает boost::adl_move_swap(m_.back_idx, b.m_.back_idx)
2125 Вызывает dtl::swap_alloc(this->get_allocator_ref(), b.get_allocator_ref(), dtl::bool_<propagate_alloc>())
2127 Вызывает BOOST_ASSERT( invariants_ok())
2128 Вызывает BOOST_ASSERT(b.invariants_ok())
```

<a id="sym-1631200"></a>

## boost::container::devector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2143 · function

```
void boost::container::devector::clear()
```

Границы Ctags · строки 2143–2147

```
2145 Вызывает destroy_elements(begin(), end())
2146 Записывает в m_.front_idx значение m_.back_idx = 0
```

<a id="sym-1631201"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2150 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const devector & x,const devector & y)
```

AST · строки 2150–2151

```
2151 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1631202"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2154 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const devector & x,const devector & y)
```

AST · строки 2154–2155

```
2155 Возвращает !(x == y)
```

<a id="sym-1631203"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2158 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const devector & x,const devector & y)
```

AST · строки 2158–2159

```
2159 Возвращает boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1631204"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2162 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const devector & x,const devector & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 2162–2163

```
2163 Возвращает y < x
```

<a id="sym-1631205"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2166 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const devector & x,const devector & y)
```

AST · строки 2166–2167

```
2167 Возвращает !(y < x)
```

<a id="sym-1631206"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2170 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const devector & x,const devector & y)
```

AST · строки 2170–2171

```
2171 Возвращает !(x < y)
```

<a id="sym-1631207"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2173 · function

```
void boost::container::swap(devector & x,devector & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2173–2176

```
2176 Вызывает x.swap(y)
```

<a id="sym-1631208"></a>

## boost::container::devector::unused_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2181 · function

```
T * boost::container::devector::unused_storage(size_type & sz)
```

AST · строки 2181–2196

```
2183 Объявляет — T *const storage_addr = boost::movelib::to_raw_pointer(m_.buffer);
2184 Если (this->empty())
2185   Записывает в sz значение m_.capacity
2186   Возвращает storage_addr
2188 Иначе
2188   Если (this->back_free_capacity() > this->front_free_capacity())
2189     Записывает в sz значение this->back_free_capacity()
2190     Возвращает storage_addr + m_.back_idx
2192   Иначе
2193     Записывает в sz значение this->front_free_capacity()
2194     Возвращает storage_addr
```

<a id="sym-1631209"></a>

## boost::container::devector::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2202 · function

```
void boost::container::devector::priv_move_assign(BOOST_RV_REF (devector)x,dtl::bool_<true>)
```

AST · строки 2202–2221

```
2204 Вызывает this->clear()
2205 Вызывает this->deallocate_buffer()
2208 Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_move_assignment::value> flag;
2210 Вызывает dtl::move_alloc(this->get_allocator_ref(), x.get_allocator_ref(), flag)
2212 Записывает в m_.capacity значение x.m_.capacity
2213 Записывает в m_.buffer значение x.m_.buffer
2214 Записывает в m_.front_idx значение x.m_.front_idx
2215 Записывает в m_.back_idx значение x.m_.back_idx
2218 Записывает в x.m_.capacity значение 0u
2219 Записывает в x.m_.buffer значение pointer()
2220 Записывает в x.m_.back_idx значение x.m_.front_idx = 0
```

<a id="sym-1631210"></a>

## boost::container::devector::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2223 · function

```
void boost::container::devector::priv_move_assign(BOOST_RV_REF (devector)x,dtl::bool_<false>)
```

AST · строки 2223–2247

```
2227 Если (get_allocator_ref() == x.get_allocator_ref())
2228   Вызывает this->priv_move_assign(boost::move(x), dtl::true_())
2230 Иначе
2232   Объявляет — move_iterator<iterator> xbegin = boost::make_move_iterator(x.begin());
2233   Объявляет — move_iterator<iterator> xend = boost::make_move_iterator(x.end());
2236   Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_move_assignment::value> flag;
2238   Вызывает dtl::move_alloc(this->get_allocator_ref(), x.get_allocator_ref(), flag)
2240   Если (m_.capacity >= x.size())
2241     Вызывает overwrite_buffer(xbegin, xend)
2243   Иначе
2244     Вызывает allocate_and_copy_range(xbegin, xend)
```

<a id="sym-1631211"></a>

## boost::container::devector::pos_to_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2250 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::devector::pos_to_index(const_iterator i) const
```

AST · строки 2250–2253

```
2252 Возвращает static_cast<size_type>(i - cbegin())
```

<a id="sym-1631212"></a>

## boost::container::devector::should_move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2256 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::devector::should_move_back(const_iterator i) const
```

AST · строки 2256–2259

```
2258 Возвращает static_cast<size_type>(this->pos_to_index(i)) >= this->size()/2u
```

<a id="sym-1631213"></a>

## boost::container::devector::unconst_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2261 · function

```
iterator boost::container::devector::unconst_iterator(const_iterator i)
```

AST · строки 2261–2264

```
2263 Возвращает boost::intrusive::pointer_traits<pointer>::const_cast_from(i)
```

<a id="sym-1631214"></a>

## boost::container::devector::front_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2266 · function

```
size_type boost::container::devector::front_capacity() const
```

AST · строки 2266–2269

```
2268 Возвращает m_.back_idx
```

<a id="sym-1631215"></a>

## boost::container::devector::back_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2271 · function

```
size_type boost::container::devector::back_capacity() const
```

Возвращает результат size_type с аргументами m_.capacity - m_.front_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2271–2274

```
2273 Возвращает size_type(m_.capacity - m_.front_idx)
```

<a id="sym-1631216"></a>

## boost::container::devector::priv_raw_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2278 · function

```
T * boost::container::devector::priv_raw_begin()
```

AST · строки 2278–2279

```
2279 Возвращает boost::movelib::to_raw_pointer(m_.buffer) + m_.front_idx
```

<a id="sym-1631217"></a>

## boost::container::devector::priv_raw_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2281 · function

```
T * boost::container::devector::priv_raw_end()
```

AST · строки 2281–2282

```
2282 Возвращает boost::movelib::to_raw_pointer(m_.buffer) + m_.back_idx
```

<a id="sym-1631218"></a>

## boost::container::devector::priv_push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2286 · function

```
void boost::container::devector::priv_push_front(BOOST_FWD_REF (U)u)
```

AST · строки 2286–2289

```
2288 Вызывает this->emplace_front(boost::forward<U>(u))
```

<a id="sym-1631219"></a>

## boost::container::devector::priv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2292 · function

```
void boost::container::devector::priv_push_back(BOOST_FWD_REF (U)u)
```

AST · строки 2292–2295

```
2294 Вызывает this->emplace_back(boost::forward<U>(u))
```

<a id="sym-1631220"></a>

## boost::container::devector::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2298 · function

```
iterator boost::container::devector::priv_insert(const_iterator pos,BOOST_FWD_REF (U)u)
```

AST · строки 2298–2301

```
2300 Возвращает this->emplace(pos, boost::forward<U>(u))
```

<a id="sym-1631221"></a>

## boost::container::devector::get_allocator_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2305 · function

```
allocator_type & boost::container::devector::get_allocator_ref()
```

Границы Ctags · строки 2305–2308

```
2307 Возвращает static_cast<allocator_type&>(m_)
```

<a id="sym-1631222"></a>

## boost::container::devector::get_allocator_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2310 · function

```
const allocator_type & boost::container::devector::get_allocator_ref() const
```

Границы Ctags · строки 2310–2313

```
2312 Возвращает static_cast<const allocator_type&>(m_)
```

<a id="sym-1631223"></a>

## boost::container::devector::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2315 · function

```
pointer boost::container::devector::allocate(size_type cap)
```

AST · строки 2315–2322

```
2317 Объявляет — pointer const p = impl::do_allocate(get_allocator_ref(), cap);
2318 Ветка препроцессора — #ifdef BOOST_CONTAINER_DEVECTOR_ALLOC_STATS
2319   Операция — ++m_.capacity_alloc_count
2321 Возвращает p
```

<a id="sym-1631224"></a>

## boost::container::devector::destroy_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2324 · function

```
void boost::container::devector::destroy_elements(pointer b,pointer e)
```

AST · строки 2324–2330

```
2326 Цикл — for (; b != e; ++b)
2328   Вызывает allocator_traits_type::destroy(get_allocator_ref(), boost::movelib::to_raw_pointer(b))
```

<a id="sym-1631225"></a>

## boost::container::devector::deallocate_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2332 · function

```
void boost::container::devector::deallocate_buffer()
```

AST · строки 2332–2338

```
2334 Если (m_.buffer)
2336   Вызывает allocator_traits_type::deallocate(get_allocator_ref(), m_.buffer, m_.capacity)
```

<a id="sym-1631226"></a>

## boost::container::devector::alloc_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2342 · function

```
void boost::container::devector::alloc_construct(pointer dst,Args &&...args)
```

AST · строки 2342–2349

```
2344 Вызывает allocator_traits_type::construct( get_allocator_ref(), boost::movelib::to_raw_pointer(dst), boost::forward<Args>(args)... )
```

<a id="sym-1631227"></a>

## boost::container::devector::construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2352 · function

```
void boost::container::devector::construct_n(pointer buffer,size_type n,Args &&...args)
```

AST · строки 2352–2357

```
2354 Объявляет — detail::construction_guard<allocator_type> ctr_guard(buffer, get_allocator_ref());
2355 Вызывает guarded_construct_n(buffer, n, ctr_guard, boost::forward<Args>(args)...)
2356 Вызывает ctr_guard.release()
```

<a id="sym-1631228"></a>

## boost::container::devector::guarded_construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2360 · function

```
void boost::container::devector::guarded_construct_n(pointer buffer,size_type n,detail::construction_guard<allocator_type> & ctr_guard,Args &&...args)
```

AST · строки 2360–2366

```
2362 Цикл — for (size_type i = 0; i < n; ++i)
2363   Вызывает this->alloc_construct(buffer + i, boost::forward<Args>(args)...)
2364   Вызывает ctr_guard.extend()
```

<a id="sym-1631229"></a>

## boost::container::devector::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2395 · function

```
boost::container::devector::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_DEVECTOR_ALLOC_CONSTRUCT)
```

Границы Ctags · строки 2395–2410

```
2402 Объявляет — size_type max = allocator_traits_type::max_size(this->get_allocator_ref());
2403 Вызывает (clamp_by_stored_size_type)(max, stored_size_type())
2404 Объявляет — const size_type remaining_additional_cap = max - size_type(m_.capacity);
2405 Объявляет — const size_type min_additional_cap = requested_capacity - size_type(m_.capacity);
2406 Если ( remaining_additional_cap < min_additional_cap )
2407   Вызывает boost::container::throw_length_error("devector: get_next_capacity, max size exceeded")
2409 Возвращает growth_factor_type()( size_type(m_.capacity), min_additional_cap, max)
```

<a id="sym-1631230"></a>

## boost::container::devector::buffer_move_or_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2412 · function

```
void boost::container::devector::buffer_move_or_copy(pointer dst)
```

AST · строки 2412–2419

```
2414 Объявляет — detail::construction_guard<allocator_type> guard(dst, get_allocator_ref());
2416 Вызывает buffer_move_or_copy(dst, guard)
2418 Вызывает guard.release()
```

<a id="sym-1631231"></a>

## boost::container::devector::buffer_move_or_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2421 · function

```
void boost::container::devector::buffer_move_or_copy(pointer dst,detail::construction_guard<allocator_type> & guard)
```

AST · строки 2421–2427

```
2423 Вызывает opt_move_or_copy(begin(), end(), dst, guard)
2425 Вызывает destroy_elements(data(), data() + size())
2426 Вызывает deallocate_buffer()
```

<a id="sym-1631232"></a>

## boost::container::devector::opt_move_or_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2430 · function

```
void boost::container::devector::opt_move_or_copy(pointer b,pointer e,pointer dst,Guard & guard)
```

AST · строки 2430–2435

```
2433 Вызывает boost::container::uninitialized_move_alloc(get_allocator_ref(), b, e, dst)
2434 Вызывает guard.extend()
```

<a id="sym-1631233"></a>

## boost::container::devector::resize_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2440 · function

```
void boost::container::devector::resize_impl(size_type sz,Args &&...args)
```

AST · строки 2440–2472

```
2442 Объявляет — const size_type old_sz = this->size();
2443 Если (sz > old_sz)
2445   Объявляет — const size_type n = sz - old_sz;
2447   Если (sz <= m_.capacity)
2450     Объявляет — const size_type bfc = this->back_free_capacity();
2451     Объявляет — const size_type b = n < bfc ? n : bfc;
2452     Вызывает construct_n(m_.buffer + m_.back_idx, b, boost::forward<Args>(args)...)
2453     Вызывает m_.set_back_idx(m_.back_idx + b)
2456     Объявляет — const size_type f = n - b;
2457     Вызывает construct_n(m_.buffer + m_.front_idx - f, f, boost::forward<Args>(args)...)
2458     Вызывает m_.set_front_idx(m_.front_idx - f)
2460   Иначе
2462     Вызывает resize_back_slow_path(sz, n, boost::forward<Args>(args)...)
2465 Иначе
2467   Объявляет — const size_type n = old_sz - sz;
2468   Объявляет — const size_type new_bidx = m_.back_idx - n;
2469   Вызывает destroy_elements(m_.buffer + new_bidx, m_.buffer + m_.back_idx)
2470   Вызывает m_.set_back_idx(new_bidx)
```

<a id="sym-1631234"></a>

## boost::container::devector::resize_front_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2475 · function

```
void boost::container::devector::resize_front_impl(size_type sz,Args &&...args)
```

AST · строки 2475–2498

```
2477 Объявляет — const size_type old_sz = this->size();
2478 Если (sz > old_sz)
2480   Объявляет — const size_type n = sz - old_sz;
2482   Если (sz <= this->front_capacity())
2484     Вызывает construct_n(m_.buffer + m_.front_idx - n, n, boost::forward<Args>(args)...)
2485     Вызывает m_.set_front_idx(m_.front_idx - n)
2487   Иначе
2489     Вызывает resize_front_slow_path(sz, n, boost::forward<Args>(args)...)
2492 Иначе
2493   Объявляет — const size_type n = old_sz - sz;
2494   Объявляет — const size_type new_fidx = m_.front_idx + n;
2495   Вызывает destroy_elements(m_.buffer + m_.front_idx, m_.buffer + new_fidx)
2496   Вызывает m_.set_front_idx(new_fidx)
```

<a id="sym-1631235"></a>

## boost::container::devector::resize_front_slow_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2501 · function

```
void boost::container::devector::resize_front_slow_path(size_type sz,size_type n,Args &&...args)
```

AST · строки 2501–2523

```
2503 Объявляет — const size_type new_capacity = calculate_new_capacity(sz + back_free_capacity());
2504 Объявляет — pointer new_buffer = allocate(new_capacity);
2505 Объявляет — allocation_guard new_buffer_guard(new_buffer, new_capacity, get_allocator_ref());
2507 Объявляет — const size_type old_sz = this->size();
2508 Объявляет — const size_type new_old_elem_index = new_capacity - old_sz;
2509 Объявляет — const size_type new_elem_index = new_old_elem_index - n;
2511 Объявляет — detail::construction_guard<allocator_type> guard(new_buffer + new_elem_index, get_allocator_ref());
2512 Вызывает guarded_construct_n(new_buffer + new_elem_index, n, guard, boost::forward<Args>(args)...)
2514 Вызывает buffer_move_or_copy(new_buffer + new_old_elem_index, guard)
2516 Вызывает guard.release()
2517 Вызывает new_buffer_guard.release()
2519 Записывает в m_.buffer значение new_buffer
2520 Вызывает m_.set_capacity(new_capacity)
2521 Вызывает m_.set_front_idx(new_elem_index)
2522 Вызывает m_.set_back_idx(new_elem_index + old_sz + n)
```

<a id="sym-1631236"></a>

## boost::container::devector::resize_back_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2526 · function

```
void boost::container::devector::resize_back_impl(size_type sz,Args &&...args)
```

AST · строки 2526–2550

```
2528 Объявляет — const size_type old_sz = this->size();
2529 Если (sz > old_sz)
2531   Объявляет — const size_type n = sz - old_sz;
2533   Если (sz <= this->back_capacity())
2535     Вызывает construct_n(m_.buffer + m_.back_idx, n, boost::forward<Args>(args)...)
2536     Вызывает m_.set_back_idx(m_.back_idx + n)
2538   Иначе
2540     Вызывает resize_back_slow_path(sz, n, boost::forward<Args>(args)...)
2543 Иначе
2545   Объявляет — const size_type n = old_sz - sz;
2546   Объявляет — const size_type new_bidx = m_.back_idx - n;
2547   Вызывает destroy_elements(m_.buffer + new_bidx, m_.buffer + m_.back_idx)
2548   Вызывает m_.set_back_idx(new_bidx)
```

<a id="sym-1631237"></a>

## boost::container::devector::resize_back_slow_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2553 · function

```
void boost::container::devector::resize_back_slow_path(size_type sz,size_type n,Args &&...args)
```

AST · строки 2553–2570

```
2555 Объявляет — const size_type new_capacity = calculate_new_capacity(sz + front_free_capacity());
2556 Объявляет — pointer new_buffer = allocate(new_capacity);
2557 Объявляет — allocation_guard new_buffer_guard(new_buffer, new_capacity, get_allocator_ref());
2559 Объявляет — detail::construction_guard<allocator_type> guard(new_buffer + m_.back_idx, get_allocator_ref());
2560 Вызывает guarded_construct_n(new_buffer + m_.back_idx, n, guard, boost::forward<Args>(args)...)
2562 Вызывает buffer_move_or_copy(new_buffer + m_.front_idx)
2564 Вызывает guard.release()
2565 Вызывает new_buffer_guard.release()
2567 Записывает в m_.buffer значение new_buffer
2568 Вызывает m_.set_capacity(new_capacity)
2569 Вызывает m_.set_back_idx(m_.back_idx + n)
```

<a id="sym-1631238"></a>

## boost::container::devector::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2668 · function

```
boost::container::devector::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_DEVECTOR_SLOW_PATH)
```

Границы Ctags · строки 2668–2691

```
2675 Объявляет — pointer new_buffer = allocate(new_capacity);
2677 Объявляет — allocation_guard new_buffer_guard(new_buffer, new_capacity, get_allocator_ref());
2678 Вызывает boost::container::uninitialized_move_alloc(get_allocator_ref(), this->begin(), this->end(), new_buffer + buffer_offset)
2679 Вызывает new_buffer_guard.release()
2681 Вызывает destroy_elements(m_.buffer + m_.front_idx, m_.buffer + m_.back_idx)
2682 Вызывает deallocate_buffer()
2684 Записывает в m_.buffer значение new_buffer
2686 Вызывает m_.set_capacity(new_capacity)
2687 Вызывает m_.set_back_idx(size_type(m_.back_idx - m_.front_idx) + buffer_offset)
2688 Вызывает m_.set_front_idx(buffer_offset)
2690 Вызывает BOOST_ASSERT(invariants_ok())
```

<a id="sym-1631239"></a>

## boost::container::devector::insert_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2694 · function

```
iterator boost::container::devector::insert_range(const_iterator position,ForwardIterator first,ForwardIterator last)
```

AST · строки 2694–2751

```
2696 Вызывает BOOST_ASSERT(position >= begin())
2697 Вызывает BOOST_ASSERT(position <= end())
2698 Операция — typedef dtl::insert_range_proxy<allocator_type, ForwardIterator> proxy_t;
2700 Объявляет — size_type const n = boost::container::iterator_udistance(first, last);
2701 Объявляет — bool prefer_move_back;
2702 Если (BOOST_UNLIKELY(!n))
2703   Возвращает begin() + size_type(position - cbegin())
2705 Иначе
2705   Если (position == end())
2706     Если (back_free_capacity() >= n)
2708       Объявляет — iterator r(this->end());
2709       Вызывает boost::container::uninitialized_copy_alloc(get_allocator_ref(), first, last, this->priv_raw_end())
2710       Вызывает m_.set_back_idx(m_.back_idx + n)
2711       Возвращает r
2713     Записывает в prefer_move_back значение true
2715   Иначе
2715     Если (position == begin())
2716       Если (front_free_capacity() >= n)
2717         Вызывает boost::container::uninitialized_copy_alloc(get_allocator_ref(), first, last, this->priv_raw_begin() - n)
2718         Вызывает m_.set_front_idx(m_.front_idx - n)
2719         Возвращает begin()
2721       Записывает в prefer_move_back значение false
2723     Иначе
2724       Объявляет — iterator nonconst_pos = unconst_iterator(position);
2725       Записывает в prefer_move_back значение should_move_back(position)
2727       Если (prefer_move_back)
2728         Если (back_free_capacity() >= n)
2729           Вызывает boost::container::expand_forward_and_insert_nonempty_middle_alloc ( get_allocator_ref() , boost::movelib::to_raw_pointer(nonconst_pos) , this->priv_raw_end() , n, proxy_t(first))
2734           Вызывает m_.set_back_idx(m_.back_idx + n)
2735           Возвращает nonconst_pos
2738       Иначе
2739         Если (front_free_capacity() >= n)
2740           Вызывает boost::container::expand_backward_and_insert_nonempty_middle_alloc ( get_allocator_ref() , this->priv_raw_begin() , boost::movelib::to_raw_pointer(nonconst_pos) , n, proxy_t(first))
2745           Вызывает m_.set_front_idx(m_.front_idx - n)
2746           Возвращает (nonconst_pos -= n)
2750 Возвращает this->insert_range_slow_path(position, n, proxy_t(first))
```

<a id="sym-1631240"></a>

## boost::container::devector::insert_range_slow_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2754 · function

```
BOOST_CONTAINER_NOINLINE iterator boost::container::devector::insert_range_slow_path(const_iterator p,const size_type n,const InsertionProxy proxy)
```

AST · строки 2754–2808

```
2757 Объявляет — size_type const back_free_cap = back_free_capacity();
2758 Объявляет — size_type const front_free_cap = front_free_capacity();
2759 Объявляет — size_type const free_cap = front_free_cap + back_free_cap;
2760 Объявляет — size_type const index = size_type(p - cbegin());
2762 Объявляет — size_type const cap = m_.capacity;
2764 Если (free_cap >= n && (free_cap - n) >= cap/devector_min_free_fraction)
2765   Объявляет — size_type const old_size = this->size();
2766   Объявляет — T* const raw_pos = const_cast<T*>(boost::movelib::to_raw_pointer(p));
2767   Объявляет — size_type const new_size = old_size + n;
2768   Объявляет — size_type const new_front_idx = (cap - new_size) / 2u;
2770   Объявляет — T* const raw_beg = this->priv_raw_begin();
2771   Объявляет — T* const new_raw_beg = raw_beg - std::ptrdiff_t(m_.front_idx - new_front_idx);
2772   Записывает в m_.back_idx значение 0u
2773   Записывает в m_.front_idx значение 0u
2774   Вызывает boost::container::expand_backward_forward_and_insert_alloc (raw_beg, old_size, new_raw_beg, raw_pos, n, proxy, get_allocator_ref())
2776   Вызывает m_.set_front_idx(new_front_idx)
2777   Вызывает m_.set_back_idx(new_front_idx + new_size)
2779 Иначе
2781   Объявляет — const size_type new_capacity = calculate_new_capacity(m_.capacity + n);
2782   Объявляет — pointer new_buffer = allocate(new_capacity);
2785   Объявляет — allocation_guard new_buffer_guard(new_buffer, new_capacity, get_allocator_ref());
2787   Объявляет — size_type const old_size = this->size();
2788   Объявляет — const size_type new_front_index = (new_capacity - old_size - n) / 2u;
2790   Объявляет — T* const raw_pos = const_cast<T*>(boost::movelib::to_raw_pointer(p));
2791   Объявляет — T* const raw_new_start = const_cast<T*>(boost::movelib::to_raw_pointer(new_buffer)) + new_front_index;
2793   Вызывает boost::container::uninitialized_move_and_insert_alloc (get_allocator_ref(), this->priv_raw_begin(), raw_pos, this->priv_raw_end(), raw_new_start, n, proxy)
2795   Вызывает new_buffer_guard.release()
2798   Вызывает destroy_elements(begin(), end())
2799   Вызывает deallocate_buffer()
2802   Вызывает m_.set_capacity(new_capacity)
2803   Записывает в m_.buffer значение new_buffer
2804   Вызывает m_.set_back_idx(new_front_index + old_size + n)
2805   Вызывает m_.set_front_idx(new_front_index)
2807 Возвращает begin() + index
```

<a id="sym-1631241"></a>

## boost::container::devector::construct_from_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2812 · function

```
void boost::container::devector::construct_from_range(Iterator b,Iterator e)
```

AST · строки 2812–2817

```
2814 Объявляет — allocation_guard buffer_guard(m_.buffer, m_.capacity, get_allocator_ref());
2815 Вызывает boost::container::uninitialized_copy_alloc(get_allocator_ref(), b, e, m_.buffer)
2816 Вызывает buffer_guard.release()
```

<a id="sym-1631242"></a>

## boost::container::devector::allocate_and_copy_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2820 · function

```
void boost::container::devector::allocate_and_copy_range(ForwardIterator first,ForwardIterator last)
```

AST · строки 2820–2836

```
2822 Объявляет — size_type n = boost::container::iterator_udistance(first, last);
2824 Объявляет — pointer new_buffer = n ? allocate(n) : pointer();
2825 Объявляет — allocation_guard new_buffer_guard(new_buffer, n, get_allocator_ref());
2826 Вызывает boost::container::uninitialized_copy_alloc(get_allocator_ref(), first, last, new_buffer)
2827 Вызывает destroy_elements(begin(), end())
2828 Вызывает deallocate_buffer()
2830 Вызывает m_.set_capacity(n)
2831 Записывает в m_.buffer значение new_buffer
2832 Записывает в m_.front_idx значение 0
2833 Вызывает m_.set_back_idx(n)
2835 Вызывает new_buffer_guard.release()
```

<a id="sym-1631243"></a>

## boost::container::devector::swap_big_big

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2838 · function

```
void boost::container::devector::swap_big_big(devector & a,devector & b)
```

AST · строки 2838–2842

```
2840 Вызывает boost::adl_move_swap(a.m_.capacity, b.m_.capacity)
2841 Вызывает boost::adl_move_swap(a.m_.buffer, b.m_.buffer)
```

<a id="sym-1631244"></a>

## boost::container::devector::overwrite_buffer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2845 · function

```
void boost::container::devector::overwrite_buffer_impl(ForwardIterator first,ForwardIterator last,dtl::true_)
```

AST · строки 2845–2855

```
2847 Объявляет — const size_type n = boost::container::iterator_udistance(first, last);
2849 Вызывает BOOST_ASSERT(m_.capacity >= n)
2850 Вызывает boost::container::uninitialized_copy_alloc_n ( get_allocator_ref(), first , n, boost::movelib::to_raw_pointer(m_.buffer))
2853 Записывает в m_.front_idx значение 0
2854 Вызывает m_.set_back_idx(n)
```

<a id="sym-1631245"></a>

## boost::container::devector::overwrite_buffer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2858 · function

```
InputIterator boost::container::devector::overwrite_buffer_impl(InputIterator first,InputIterator last,dtl::false_)
```

AST · строки 2858–2889

```
2860 Объявляет — pointer pos = m_.buffer;
2861 Объявляет — detail::construction_guard<allocator_type> front_guard(pos, get_allocator_ref());
2863 Цикл с условием — while (first != last && pos != begin())
2864   Вызывает this->alloc_construct(pos++, *first++)
2865   Вызывает front_guard.extend()
2868 Цикл с условием — while (first != last && pos != end())
2869   Записывает в *pos++ значение *first++
2872 Объявляет — detail::construction_guard<allocator_type> back_guard(pos, get_allocator_ref());
2874 Объявляет — iterator capacity_end = m_.buffer + m_.capacity;
2875 Цикл с условием — while (first != last && pos != capacity_end)
2876   Вызывает this->alloc_construct(pos++, *first++)
2877   Вызывает back_guard.extend()
2880 Объявляет — pointer destroy_after = dtl::min_value(dtl::max_value(begin(), pos), end());
2881 Вызывает destroy_elements(destroy_after, end())
2883 Вызывает front_guard.release()
2884 Вызывает back_guard.release()
2886 Записывает в m_.front_idx значение 0
2887 Вызывает m_.set_back_idx(pos_to_index(pos))
2888 Возвращает first
```

<a id="sym-1631246"></a>

## boost::container::devector::overwrite_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2892 · function

```
void boost::container::devector::overwrite_buffer(ForwardIterator first,ForwardIterator last)
```

AST · строки 2892–2896

```
2894 Вызывает this->overwrite_buffer_impl(first, last, dtl::bool_<dtl::is_trivially_destructible<T>::value>())
```

<a id="sym-1631247"></a>

## boost::container::devector::invariants_ok

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2898 · function

```
bool boost::container::devector::invariants_ok()
```

AST · строки 2898–2903

```
2900 Возвращает (! m_.capacity || m_.buffer ) && m_.front_idx <= m_.back_idx && m_.back_idx <= m_.capacity
```

<a id="sym-1631248"></a>

## boost::container::devector::impl::get_al

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2910 · function

```
allocator_type & boost::container::devector::impl::get_al()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2910–2911

```
2911 Возвращает *this
```

<a id="sym-1631249"></a>

## boost::container::devector::impl::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2913 · function

```
pointer boost::container::devector::impl::do_allocate(allocator_type & a,size_type cap)
```

AST · строки 2913–2925

```
2915 Если (cap)
2917   Если (cap > stored_size_type(-1))
2918     Вызывает boost::container::throw_length_error("get_next_capacity, allocator's max size reached")
2920   Возвращает allocator_traits_type::allocate(a, cap)
2922 Иначе
2923   Возвращает pointer()
```

<a id="sym-1631250"></a>

## boost::container::devector::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2927 · function

```
boost::container::devector::impl::impl()
```

AST · строки 2927–2932

```
2928 Инициализирует — : allocator_type(), buffer(), front_idx(), back_idx(), capacity() #ifdef BOOST_CONTAINER_DEVECTOR_ALLOC_STATS , capacity_alloc_count(0)
2932 Пустое тело функции.
```

<a id="sym-1631251"></a>

## boost::container::devector::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2934 · function

```
boost::container::devector::impl::impl(const allocator_type & a)
```

AST · строки 2934–2939

```
2935 Инициализирует — : allocator_type(a), buffer(), front_idx(), back_idx(), capacity() #ifdef BOOST_CONTAINER_DEVECTOR_ALLOC_STATS , capacity_alloc_count(0)
2939 Пустое тело функции.
```

<a id="sym-1631252"></a>

## boost::container::devector::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2941 · function

```
boost::container::devector::impl::impl(reserve_uninitialized_t,const allocator_type & a,size_type c)
```

AST · строки 2941–2950

```
2942 Инициализирует — : allocator_type(a), buffer(do_allocate(get_al(), c) ) //static cast sizes, as the allocation function will take care of overflows , front_idx(static_cast<stored_size_type>(0u)) , back_idx(static_cast<stored_size_type>(c)) , capacity(static_cast<stored_size_type>(c)) #ifdef BOOST_CONTAINER_DEVECTOR_ALLOC_STATS , capacity_alloc_count(size_type(buffer != pointer()))
2950 Пустое тело функции.
```

<a id="sym-1631253"></a>

## boost::container::devector::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2952 · function

```
boost::container::devector::impl::impl(reserve_only_tag_t,const allocator_type & a,size_type const ffc,size_type const bfc)
```

AST · строки 2952–2961

```
2953 Инициализирует — : allocator_type(a), buffer(do_allocate(get_al(), ffc+bfc) ) //static cast sizes, as the allocation function will take care of overflows , front_idx(static_cast<stored_size_type>(ffc)) , back_idx(static_cast<stored_size_type>(ffc)) , capacity(static_cast<stored_size_type>(ffc + bfc)) #ifdef BOOST_CONTAINER_DEVECTOR_ALLOC_STATS , capacity_alloc_count(size_type(buffer != pointer()))
2961 Пустое тело функции.
```

<a id="sym-1631254"></a>

## boost::container::devector::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2963 · function

```
boost::container::devector::impl::impl(reserve_only_tag_t,const allocator_type & a,size_type const c)
```

AST · строки 2963–2972

```
2964 Инициализирует — : allocator_type(a), buffer(do_allocate(get_al(), c) ) //static cast sizes, as the allocation function will take care of overflows , front_idx(static_cast<stored_size_type>(c/2u)) , back_idx(static_cast<stored_size_type>(c/2u)) , capacity(static_cast<stored_size_type>(c)) #ifdef BOOST_CONTAINER_DEVECTOR_ALLOC_STATS , capacity_alloc_count(size_type(buffer != pointer()))
2972 Пустое тело функции.
```

<a id="sym-1631255"></a>

## boost::container::devector::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2974 · function

```
boost::container::devector::impl::impl(review_implementation_t,const allocator_type & a,pointer p,size_type fi,size_type bi,size_type c)
```

AST · строки 2974–2983

```
2975 Инициализирует — : allocator_type(a), buffer(p) //static cast sizes, as the allocation function will take care of overflows , front_idx(static_cast<stored_size_type>(fi)) , back_idx(static_cast<stored_size_type>(bi)) , capacity(static_cast<stored_size_type>(c)) #ifdef BOOST_CONTAINER_DEVECTOR_ALLOC_STATS , capacity_alloc_count(0)
2983 Пустое тело функции.
```

<a id="sym-1631256"></a>

## boost::container::devector::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 2985 · function

```
boost::container::devector::impl::impl(BOOST_RV_REF (impl)m)
```

Границы Ctags · строки 2985–3001

```
2995 Объявляет — impl &i = static_cast<impl&>(m);
2997 Записывает в i.capacity значение 0u
2998 Записывает в i.buffer значение pointer()
2999 Записывает в i.front_idx значение 0
3000 Записывает в i.back_idx значение 0
```

<a id="sym-1631257"></a>

## boost::container::devector::impl::set_back_idx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 3003 · function

```
void boost::container::devector::impl::set_back_idx(size_type bi)
```

AST · строки 3003–3006

```
3005 Записывает в back_idx значение static_cast<stored_size_type>(bi)
```

<a id="sym-1631258"></a>

## boost::container::devector::impl::set_front_idx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 3008 · function

```
void boost::container::devector::impl::set_front_idx(size_type fi)
```

AST · строки 3008–3011

```
3010 Записывает в front_idx значение static_cast<stored_size_type>(fi)
```

<a id="sym-1631259"></a>

## boost::container::devector::impl::set_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 3013 · function

```
void boost::container::devector::impl::set_capacity(size_type c)
```

AST · строки 3013–3016

```
3015 Записывает в capacity значение static_cast<stored_size_type>(c)
```

<a id="sym-1631260"></a>

## boost::container::devector::reset_alloc_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 3029 · function

```
void boost::container::devector::reset_alloc_stats()
```

Выполняет присваивание m_.capacity_alloc_count из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3029–3032

```
3031 Записывает в m_.capacity_alloc_count значение 0
```

<a id="sym-1631261"></a>

## boost::container::devector::get_alloc_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/devector.hpp, строка 3034 · function

```
size_type boost::container::devector::get_alloc_count() const
```

AST · строки 3034–3037

```
3036 Возвращает m_.capacity_alloc_count
```

<a id="sym-1631262"></a>

## boost::container::dtl::force

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 76 · function

```
BOOST_CONTAINER_FORCEINLINE D & boost::container::dtl::force(S & s)
```

Границы Ctags · строки 76–77

```
77 Возвращает s
```

<a id="sym-1631263"></a>

## boost::container::dtl::force

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 80 · function

```
BOOST_CONTAINER_FORCEINLINE const D & boost::container::dtl::force(const S & s)
```

Границы Ctags · строки 80–81

```
81 Возвращает s
```

<a id="sym-1631264"></a>

## boost::container::dtl::force_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 84 · function

```
BOOST_CONTAINER_FORCEINLINE D boost::container::dtl::force_copy(D s)
```

AST · строки 84–85

```
85 Возвращает s
```

<a id="sym-1631265"></a>

## boost::container::flat_map::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 198 · function

```
impl_tree_t & boost::container::flat_map::tree()
```

Границы Ctags · строки 198–199

```
199 Возвращает m_flat_tree
```

<a id="sym-1631266"></a>

## boost::container::flat_map::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 201 · function

```
const impl_tree_t & boost::container::flat_map::tree() const
```

Границы Ctags · строки 201–202

```
202 Возвращает m_flat_tree
```

<a id="sym-1631267"></a>

## boost::container::flat_map::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 253 · function

```
flat_map () boost::container::flat_map::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<AllocatorOrContainer>::value && dtl::is_nothrow_default_constructible<Compare>::value)
```

AST · строки 253–256

```
255 Инициализирует — : m_flat_tree()
256 Пустое тело функции.
```

<a id="sym-1631268"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 261 · function

```
boost::container::flat_map::flat_map(const allocator_type & a)
```

AST · строки 261–263

```
262 Инициализирует — : m_flat_tree(dtl::force<const impl_allocator_type>(a))
263 Пустое тело функции.
```

<a id="sym-1631269"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 269 · function

```
boost::container::flat_map::flat_map(const Compare & comp)
```

AST · строки 269–271

```
270 Инициализирует — : m_flat_tree(comp)
271 Пустое тело функции.
```

<a id="sym-1631270"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 277 · function

```
boost::container::flat_map::flat_map(const Compare & comp,const allocator_type & a)
```

AST · строки 277–279

```
278 Инициализирует — : m_flat_tree(comp, dtl::force<const impl_allocator_type>(a))
279 Пустое тело функции.
```

<a id="sym-1631271"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 287 · function

```
boost::container::flat_map::flat_map(InputIterator first,InputIterator last)
```

AST · строки 287–289

```
288 Инициализирует — : m_flat_tree(true, first, last)
289 Пустое тело функции.
```

<a id="sym-1631272"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 297 · function

```
boost::container::flat_map::flat_map(InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 297–299

```
298 Инициализирует — : m_flat_tree(true, first, last, dtl::force<const impl_allocator_type>(a))
299 Пустое тело функции.
```

<a id="sym-1631273"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 307 · function

```
boost::container::flat_map::flat_map(InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 307–309

```
308 Инициализирует — : m_flat_tree(true, first, last, comp)
309 Пустое тело функции.
```

<a id="sym-1631274"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 317 · function

```
boost::container::flat_map::flat_map(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 317–319

```
318 Инициализирует — : m_flat_tree(true, first, last, comp, dtl::force<const impl_allocator_type>(a))
319 Пустое тело функции.
```

<a id="sym-1631275"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 332 · function

```
boost::container::flat_map::flat_map(ordered_unique_range_t,InputIterator first,InputIterator last)
```

AST · строки 332–334

```
333 Инициализирует — : m_flat_tree(ordered_range, first, last)
334 Пустое тело функции.
```

<a id="sym-1631276"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 347 · function

```
boost::container::flat_map::flat_map(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 347–349

```
348 Инициализирует — : m_flat_tree(ordered_range, first, last, comp)
349 Пустое тело функции.
```

<a id="sym-1631277"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 362 · function

```
boost::container::flat_map::flat_map(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 362–364

```
363 Инициализирует — : m_flat_tree(ordered_range, first, last, comp, dtl::force<const impl_allocator_type>(a))
364 Пустое тело функции.
```

<a id="sym-1631278"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 377 · function

```
boost::container::flat_map::flat_map(ordered_unique_range_t,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 377–379

```
378 Инициализирует — : m_flat_tree(ordered_range, first, last, Compare(), a)
379 Пустое тело функции.
```

<a id="sym-1631279"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 387 · function

```
boost::container::flat_map::flat_map(std::initializer_list<value_type> il)
```

AST · строки 387–391

```
388 Инициализирует — : m_flat_tree( true , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end())
391 Пустое тело функции.
```

<a id="sym-1631280"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 398 · function

```
boost::container::flat_map::flat_map(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 398–403

```
399 Инициализирует — : m_flat_tree( true , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end() , dtl::force<const impl_allocator_type>(a))
403 Пустое тело функции.
```

<a id="sym-1631281"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 410 · function

```
boost::container::flat_map::flat_map(std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 410–415

```
411 Инициализирует — : m_flat_tree(true , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end() , comp)
415 Пустое тело функции.
```

<a id="sym-1631282"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 422 · function

```
boost::container::flat_map::flat_map(std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 422–428

```
423 Инициализирует — : m_flat_tree(true , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end() , comp , dtl::force<const impl_allocator_type>(a))
428 Пустое тело функции.
```

<a id="sym-1631283"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 440 · function

```
boost::container::flat_map::flat_map(ordered_unique_range_t,std::initializer_list<value_type> il)
```

AST · строки 440–444

```
441 Инициализирует — : m_flat_tree(ordered_unique_range , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end())
444 Пустое тело функции.
```

<a id="sym-1631284"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 456 · function

```
boost::container::flat_map::flat_map(ordered_unique_range_t,std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 456–461

```
457 Инициализирует — : m_flat_tree(ordered_unique_range , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end() , comp)
461 Пустое тело функции.
```

<a id="sym-1631285"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 473 · function

```
boost::container::flat_map::flat_map(ordered_unique_range_t,std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 473–479

```
474 Инициализирует — : m_flat_tree( ordered_unique_range , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end() , comp , dtl::force<const impl_allocator_type>(a))
479 Пустое тело функции.
```

<a id="sym-1631286"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 485 · function

```
boost::container::flat_map::flat_map(const flat_map & x)
```

AST · строки 485–487

```
486 Инициализирует — : m_flat_tree(x.m_flat_tree)
487 Пустое тело функции.
```

<a id="sym-1631287"></a>

## boost::container::flat_map::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 496 · function

```
boost::container::flat_map::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 496–498

```
497 Инициализирует — : m_flat_tree(boost::move(x.m_flat_tree))
498 Пустое тело функции.
```

<a id="sym-1631288"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 503 · function

```
boost::container::flat_map::flat_map(const flat_map & x,const allocator_type & a)
```

AST · строки 503–505

```
504 Инициализирует — : m_flat_tree(x.m_flat_tree, dtl::force<const impl_allocator_type>(a))
505 Пустое тело функции.
```

<a id="sym-1631289"></a>

## boost::container::flat_map::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 511 · function

```
boost::container::flat_map::flat_map(BOOST_RV_REF (flat_map)x,const allocator_type & a)
```

AST · строки 511–513

```
512 Инициализирует — : m_flat_tree(boost::move(x.m_flat_tree), dtl::force<const impl_allocator_type>(a))
513 Пустое тело функции.
```

<a id="sym-1631290"></a>

## boost::container::flat_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 518 · function

```
flat_map & boost::container::flat_map::operator =(BOOST_COPY_ASSIGN_REF (flat_map)x)
```

Границы Ctags · строки 518–519

```
519 Записывает в m_flat_tree значение x.m_flat_tree
519 Возвращает *this
```

<a id="sym-1631291"></a>

## boost::container::flat_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 530 · function

```
flat_map & boost::container::flat_map::operator =(BOOST_RV_REF (flat_map)x)
```

Границы Ctags · строки 530–534

```
534 Записывает в m_flat_tree значение boost::move(x.m_flat_tree)
534 Возвращает *this
```

<a id="sym-1631292"></a>

## boost::container::flat_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 538 · function

```
flat_map & boost::container::flat_map::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 538–543

```
540 Вызывает this->clear()
541 Вызывает this->insert(il.begin(), il.end())
542 Возвращает *this
```

<a id="sym-1631293"></a>

## boost::container::flat_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 551 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::flat_map::get_allocator() const
```

Границы Ctags · строки 551–552

```
552 Возвращает dtl::force_copy<allocator_type>(m_flat_tree.get_allocator())
```

<a id="sym-1631294"></a>

## boost::container::flat_map::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 562 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD get_stored_allocator_noconst_return_t boost::container::flat_map::get_stored_allocator()
```

Границы Ctags · строки 562–566

```
564 Объявляет — impl_get_stored_allocator_noconst_return_t r = m_flat_tree.get_stored_allocator();
565 Возвращает dtl::force<stored_allocator_type>(r)
```

<a id="sym-1631295"></a>

## boost::container::flat_map::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 576 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD get_stored_allocator_const_return_t boost::container::flat_map::get_stored_allocator() const
```

AST · строки 576–580

```
578 Объявляет — impl_get_stored_allocator_const_return_t r = m_flat_tree.get_stored_allocator();
579 Возвращает dtl::force<const stored_allocator_type>(r)
```

<a id="sym-1631296"></a>

## boost::container::flat_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 594 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::begin()
```

Границы Ctags · строки 594–595

```
595 Возвращает dtl::force_copy<iterator>(m_flat_tree.begin())
```

<a id="sym-1631297"></a>

## boost::container::flat_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 603 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::begin() const
```

Границы Ctags · строки 603–604

```
604 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.begin())
```

<a id="sym-1631298"></a>

## boost::container::flat_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 612 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::end()
```

Границы Ctags · строки 612–613

```
613 Возвращает dtl::force_copy<iterator>(m_flat_tree.end())
```

<a id="sym-1631299"></a>

## boost::container::flat_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 621 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::end() const
```

Границы Ctags · строки 621–622

```
622 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.end())
```

<a id="sym-1631300"></a>

## boost::container::flat_map::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 631 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::flat_map::rbegin()
```

Границы Ctags · строки 631–632

```
632 Возвращает dtl::force_copy<reverse_iterator>(m_flat_tree.rbegin())
```

<a id="sym-1631301"></a>

## boost::container::flat_map::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 641 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::flat_map::rbegin() const
```

Границы Ctags · строки 641–642

```
642 Возвращает dtl::force_copy<const_reverse_iterator>(m_flat_tree.rbegin())
```

<a id="sym-1631302"></a>

## boost::container::flat_map::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 651 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::flat_map::rend()
```

Границы Ctags · строки 651–652

```
652 Возвращает dtl::force_copy<reverse_iterator>(m_flat_tree.rend())
```

<a id="sym-1631303"></a>

## boost::container::flat_map::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 661 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::flat_map::rend() const
```

Границы Ctags · строки 661–662

```
662 Возвращает dtl::force_copy<const_reverse_iterator>(m_flat_tree.rend())
```

<a id="sym-1631304"></a>

## boost::container::flat_map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 670 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::cbegin() const
```

Границы Ctags · строки 670–671

```
671 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.cbegin())
```

<a id="sym-1631305"></a>

## boost::container::flat_map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 679 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::cend() const
```

Границы Ctags · строки 679–680

```
680 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.cend())
```

<a id="sym-1631306"></a>

## boost::container::flat_map::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 689 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::flat_map::crbegin() const
```

Границы Ctags · строки 689–690

```
690 Возвращает dtl::force_copy<const_reverse_iterator>(m_flat_tree.crbegin())
```

<a id="sym-1631307"></a>

## boost::container::flat_map::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 699 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::flat_map::crend() const
```

Границы Ctags · строки 699–700

```
700 Возвращает dtl::force_copy<const_reverse_iterator>(m_flat_tree.crend())
```

<a id="sym-1631308"></a>

## boost::container::flat_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 714 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::flat_map::empty() const
```

Возвращает результат m_flat_tree.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 714–715

```
715 Возвращает m_flat_tree.empty()
```

<a id="sym-1631309"></a>

## boost::container::flat_map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 723 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_map::size() const
```

Возвращает результат m_flat_tree.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 723–724

```
724 Возвращает m_flat_tree.size()
```

<a id="sym-1631310"></a>

## boost::container::flat_map::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 732 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_map::max_size() const
```

Возвращает результат m_flat_tree.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 732–733

```
733 Возвращает m_flat_tree.max_size()
```

<a id="sym-1631311"></a>

## boost::container::flat_map::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 742 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_map::capacity() const
```

Возвращает результат m_flat_tree.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 742–743

```
743 Возвращает m_flat_tree.capacity()
```

<a id="sym-1631312"></a>

## boost::container::flat_map::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 755 · function

```
void boost::container::flat_map::reserve(size_type cnt)
```

Передаёт управление m_flat_tree.reserve с аргументами cnt. Сам вызов записан как отдельная инструкция.

AST · строки 755–756

```
756 Вызывает m_flat_tree.reserve(cnt)
```

<a id="sym-1631313"></a>

## boost::container::flat_map::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 764 · function

```
void boost::container::flat_map::shrink_to_fit()
```

Передаёт управление m_flat_tree.shrink_to_fit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 764–765

```
765 Вызывает m_flat_tree.shrink_to_fit()
```

<a id="sym-1631314"></a>

## boost::container::flat_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 780 · prototype

```
mapped_type & boost::container::flat_map::operator [](const key_type & k)
```

[Разбор связанной реализации](symbols-1632.md#sym-1631316)

Комментарий исходника

```
! Effects: If there is no key equivalent to x in the flat_map, inserts
!   value_type(x, T()) into the flat_map.
!
! Returns: A reference to the mapped_type corresponding to x in *this.
!
! Complexity: Logarithmic search time plus linear insertion time in case no equivalent key is present.
```

<a id="sym-1631315"></a>

## boost::container::flat_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 788 · prototype

```
mapped_type & boost::container::flat_map::operator [](key_type && k)
```

Комментарий исходника

```
! Effects: If there is no key equivalent to x in the flat_map, inserts
! value_type(move(x), T()) into the flat_map (the key is move-constructed)
!
! Returns: A reference to the mapped_type corresponding to x in *this.
!
! Complexity: Logarithmic search time plus linear insertion time in case no equivalent key is present.
```

<a id="sym-1631316"></a>

## boost::container::flat_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 791 · function

```
mapped_type & boost::container::flat_map::operator [](const key_type & k)
```

Возвращает результат this->priv_subscript с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 791–791

```
791 Возвращает this->priv_subscript(k)
```

<a id="sym-1631317"></a>

## boost::container::flat_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 792 · function

```
mapped_type & boost::container::flat_map::operator [](BOOST_RV_REF (key_type)k)
```

Границы Ctags · строки 792–792

```
792 Возвращает this->priv_subscript(::boost::move(k))
```

<a id="sym-1631318"></a>

## boost::container::flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 810 · function

```
boost::container::flat_map::insert_or_assign(const key_type & k,BOOST_FWD_REF (M)obj)
```

AST · строки 810–816

```
812 Возвращает dtl::force_copy< std::pair<iterator, bool> > (this->m_flat_tree.insert_or_assign ( impl_const_iterator(), k, ::boost::forward<M>(obj)) )
```

<a id="sym-1631319"></a>

## boost::container::flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 831 · function

```
std::pair<iterator,bool> boost::container::flat_map::insert_or_assign(BOOST_RV_REF (key_type)k,BOOST_FWD_REF (M)obj)
```

Границы Ctags · строки 831–837

```
833 Возвращает dtl::force_copy< std::pair<iterator, bool> > (this->m_flat_tree.insert_or_assign ( impl_const_iterator(), ::boost::move(k), ::boost::forward<M>(obj)) )
```

<a id="sym-1631320"></a>

## boost::container::flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 854 · function

```
iterator boost::container::flat_map::insert_or_assign(const_iterator hint,const key_type & k,BOOST_FWD_REF (M)obj)
```

AST · строки 854–861

```
856 Возвращает dtl::force_copy<iterator> (this->m_flat_tree.insert_or_assign ( dtl::force_copy<impl_const_iterator>(hint) , k, ::boost::forward<M>(obj)).first )
```

<a id="sym-1631321"></a>

## boost::container::flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 878 · function

```
iterator boost::container::flat_map::insert_or_assign(const_iterator hint,BOOST_RV_REF (key_type)k,BOOST_FWD_REF (M)obj)
```

AST · строки 878–885

```
880 Возвращает dtl::force_copy<iterator> (this->m_flat_tree.insert_or_assign ( dtl::force_copy<impl_const_iterator>(hint) , ::boost::move(k), ::boost::forward<M>(obj)).first )
```

<a id="sym-1631322"></a>

## boost::container::flat_map::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 889 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::nth(size_type n)
```

Границы Ctags · строки 889–890

```
890 Возвращает dtl::force_copy<iterator>(m_flat_tree.nth(n))
```

<a id="sym-1631323"></a>

## boost::container::flat_map::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 894 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::nth(size_type n) const
```

Границы Ctags · строки 894–895

```
895 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.nth(n))
```

<a id="sym-1631324"></a>

## boost::container::flat_map::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 899 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_map::index_of(iterator p)
```

Границы Ctags · строки 899–900

```
900 Возвращает m_flat_tree.index_of(dtl::force_copy<impl_iterator>(p))
```

<a id="sym-1631325"></a>

## boost::container::flat_map::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 904 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_map::index_of(const_iterator p) const
```

AST · строки 904–905

```
905 Возвращает m_flat_tree.index_of(dtl::force_copy<impl_const_iterator>(p))
```

<a id="sym-1631326"></a>

## boost::container::flat_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 912 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD T & boost::container::flat_map::at(const key_type & k)
```

Границы Ctags · строки 912–919

```
914 Объявляет — iterator i = this->find(k);
915 Если (i == this->end())
916   Вызывает throw_out_of_range("flat_map::at key not found")
918 Возвращает i->second
```

<a id="sym-1631327"></a>

## boost::container::flat_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 926 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const T & boost::container::flat_map::at(const key_type & k) const
```

Границы Ctags · строки 926–933

```
928 Объявляет — const_iterator i = this->find(k);
929 Если (i == this->end())
930   Вызывает throw_out_of_range("flat_map::at key not found")
932 Возвращает i->second
```

<a id="sym-1631328"></a>

## boost::container::flat_map::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 956 · function

```
std::pair<iterator,bool> boost::container::flat_map::emplace(BOOST_FWD_REF (Args)...args)
```

AST · строки 956–957

```
957 Возвращает dtl::force_copy< std::pair<iterator, bool> >(m_flat_tree.emplace_unique(boost::forward<Args>(args)...))
```

<a id="sym-1631329"></a>

## boost::container::flat_map::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 972 · function

```
iterator boost::container::flat_map::emplace_hint(const_iterator hint,BOOST_FWD_REF (Args)...args)
```

AST · строки 972–977

```
974 Возвращает dtl::force_copy<iterator> (m_flat_tree.emplace_hint_unique( dtl::force_copy<impl_const_iterator>(hint) , boost::forward<Args>(args)...))
```

<a id="sym-1631330"></a>

## boost::container::flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 991 · function

```
std::pair<iterator,bool> boost::container::flat_map::try_emplace(const key_type & k,BOOST_FWD_REF (Args)...args)
```

AST · строки 991–995

```
993 Возвращает dtl::force_copy< std::pair<iterator, bool> >( m_flat_tree.try_emplace(impl_const_iterator(), k, boost::forward<Args>(args)...))
```

<a id="sym-1631331"></a>

## boost::container::flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1009 · function

```
iterator boost::container::flat_map::try_emplace(const_iterator hint,const key_type & k,BOOST_FWD_REF (Args)...args)
```

AST · строки 1009–1013

```
1011 Возвращает dtl::force_copy<iterator>(m_flat_tree.try_emplace (dtl::force_copy<impl_const_iterator>(hint), k, boost::forward<Args>(args)...).first)
```

<a id="sym-1631332"></a>

## boost::container::flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1027 · function

```
std::pair<iterator,bool> boost::container::flat_map::try_emplace(BOOST_RV_REF (key_type)k,BOOST_FWD_REF (Args)...args)
```

Границы Ctags · строки 1027–1031

```
1029 Возвращает dtl::force_copy< std::pair<iterator, bool> > (m_flat_tree.try_emplace(impl_const_iterator(), boost::move(k), boost::forward<Args>(args)...))
```

<a id="sym-1631333"></a>

## boost::container::flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1045 · function

```
iterator boost::container::flat_map::try_emplace(const_iterator hint,BOOST_RV_REF (key_type)k,BOOST_FWD_REF (Args)...args)
```

AST · строки 1045–1050

```
1047 Возвращает dtl::force_copy<iterator> (m_flat_tree.try_emplace(dtl::force_copy <impl_const_iterator>(hint), boost::move(k), boost::forward<Args>(args)...).first)
```

<a id="sym-1631334"></a>

## boost::container::flat_map::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1092 · function

```
boost::container::flat_map::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_FLAT_MAP_EMPLACE_CODE)
```

Границы Ctags · строки 1092–1110

```
1109 Возвращает dtl::force_copy<std::pair<iterator,bool> >( m_flat_tree.insert_unique(dtl::force<const impl_value_type>(x)))
```

<a id="sym-1631335"></a>

## boost::container::flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1123 · function

```
std::pair<iterator,bool> boost::container::flat_map::insert(BOOST_RV_REF (value_type)x)
```

AST · строки 1123–1127

```
1125 Возвращает dtl::force_copy<std::pair<iterator,bool> >( m_flat_tree.insert_unique(boost::move(dtl::force<impl_value_type>(x))))
```

<a id="sym-1631336"></a>

## boost::container::flat_map::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1141 · function

```
boost::container::flat_map::BOOST_CONTAINER_DOC1ST(std::pair<iterator BOOST_MOVE_I bool>,typename dtl::enable_if_c<dtl::is_convertible<Pair BOOST_MOVE_I dtl_pair_t>::value BOOST_MOVE_I std::pair<iterator BOOST_MOVE_I bool>>::type)
```

Границы Ctags · строки 1141–1149

```
1147 Возвращает dtl::force_copy<std::pair<iterator,bool> > (m_flat_tree.emplace_unique(boost::forward<Pair>(x)))
```

<a id="sym-1631337"></a>

## boost::container::flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1162 · function

```
iterator boost::container::flat_map::insert(const_iterator p,const value_type & x)
```

AST · строки 1162–1167

```
1164 Возвращает dtl::force_copy<iterator>( m_flat_tree.insert_unique( dtl::force_copy<impl_const_iterator>(p) , dtl::force<const impl_value_type>(x)))
```

<a id="sym-1631338"></a>

## boost::container::flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1178 · function

```
iterator boost::container::flat_map::insert(const_iterator p,BOOST_RV_REF (value_type)x)
```

AST · строки 1178–1183

```
1180 Возвращает dtl::force_copy<iterator> (m_flat_tree.insert_unique( dtl::force_copy<impl_const_iterator>(p) , boost::move(dtl::force<impl_value_type>(x))))
```

<a id="sym-1631339"></a>

## boost::container::flat_map::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1195 · function

```
boost::container::flat_map::BOOST_CONTAINER_DOC1ST(iterator,typename dtl::enable_if_c<dtl::is_convertible<Pair BOOST_MOVE_I dtl_pair_t>::value BOOST_MOVE_I iterator>::type)
```

Границы Ctags · строки 1195–1203

```
1201 Возвращает dtl::force_copy<iterator>( m_flat_tree.emplace_hint_unique(dtl::force_copy<impl_const_iterator>(p), boost::forward<Pair>(x)))
```

<a id="sym-1631340"></a>

## boost::container::flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1214 · function

```
void boost::container::flat_map::insert(InputIterator first,InputIterator last)
```

Передаёт управление m_flat_tree.insert_unique с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1214–1215

```
1215 Вызывает m_flat_tree.insert_unique(first, last)
```

<a id="sym-1631341"></a>

## boost::container::flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1232 · function

```
void boost::container::flat_map::insert(ordered_unique_range_t,InputIterator first,InputIterator last)
```

Передаёт управление m_flat_tree.insert_unique с аргументами ordered_unique_range, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1232–1233

```
1233 Вызывает m_flat_tree.insert_unique(ordered_unique_range, first, last)
```

<a id="sym-1631342"></a>

## boost::container::flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1242 · function

```
void boost::container::flat_map::insert(std::initializer_list<value_type> il)
```

AST · строки 1242–1246

```
1244 Вызывает m_flat_tree.insert_unique( dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end())
```

<a id="sym-1631343"></a>

## boost::container::flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1260 · function

```
void boost::container::flat_map::insert(ordered_unique_range_t,std::initializer_list<value_type> il)
```

AST · строки 1260–1265

```
1262 Вызывает m_flat_tree.insert_unique(ordered_unique_range , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end())
```

<a id="sym-1631344"></a>

## boost::container::flat_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1278 · function

```
void boost::container::flat_map::merge(flat_map<Key,T,C2,AllocatorOrContainer> & source)
```

AST · строки 1278–1279

```
1279 Вызывает m_flat_tree.merge_unique(source.tree())
```

<a id="sym-1631345"></a>

## boost::container::flat_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1283 · function

```
void boost::container::flat_map::merge(BOOST_RV_REF_BEG flat_map<Key,T,C2,AllocatorOrContainer> BOOST_RV_REF_END source)
```

AST · строки 1283–1284

```
1284 Возвращает this->merge(static_cast<flat_map<Key, T, C2, AllocatorOrContainer>&>(source))
```

<a id="sym-1631346"></a>

## boost::container::flat_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1288 · function

```
void boost::container::flat_map::merge(flat_multimap<Key,T,C2,AllocatorOrContainer> & source)
```

AST · строки 1288–1289

```
1289 Вызывает m_flat_tree.merge_unique(source.tree())
```

<a id="sym-1631347"></a>

## boost::container::flat_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1293 · function

```
void boost::container::flat_map::merge(BOOST_RV_REF_BEG flat_multimap<Key,T,C2,AllocatorOrContainer> BOOST_RV_REF_END source)
```

AST · строки 1293–1294

```
1294 Возвращает this->merge(static_cast<flat_multimap<Key, T, C2, AllocatorOrContainer>&>(source))
```

<a id="sym-1631348"></a>

## boost::container::flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1306 · function

```
iterator boost::container::flat_map::erase(const_iterator p)
```

AST · строки 1306–1310

```
1308 Возвращает dtl::force_copy<iterator> (m_flat_tree.erase(dtl::force_copy<impl_const_iterator>(p)))
```

<a id="sym-1631349"></a>

## boost::container::flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1318 · function

```
size_type boost::container::flat_map::erase(const key_type & x)
```

Возвращает результат m_flat_tree.erase_unique с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1318–1319

```
1319 Возвращает m_flat_tree.erase_unique(x)
```

<a id="sym-1631350"></a>

## boost::container::flat_map::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1328 · function

```
boost::container::flat_map::BOOST_CONTAINER_DOC1ST(size_type,typename dtl::enable_if_c<dtl::is_transparent<key_compare>::value &&!dtl::is_convertible<K BOOST_MOVE_I iterator>::value &&!dtl::is_convertible<K BOOST_MOVE_I const_iterator>::value BOOST_MOVE_I size_type>::type)
```

Возвращает результат m_flat_tree.erase_unique с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1328–1336

```
1336 Возвращает m_flat_tree.erase_unique(x)
```

<a id="sym-1631351"></a>

## boost::container::flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1346 · function

```
iterator boost::container::flat_map::erase(const_iterator first,const_iterator last)
```

AST · строки 1346–1351

```
1348 Возвращает dtl::force_copy<iterator>( m_flat_tree.erase( dtl::force_copy<impl_const_iterator>(first) , dtl::force_copy<impl_const_iterator>(last)))
```

<a id="sym-1631352"></a>

## boost::container::flat_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1358 · function

```
void boost::container::flat_map::swap(flat_map & x)
```

Передаёт управление m_flat_tree.swap с аргументами x.m_flat_tree. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1358–1361

```
1361 Вызывает m_flat_tree.swap(x.m_flat_tree)
```

<a id="sym-1631353"></a>

## boost::container::flat_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1368 · function

```
void boost::container::flat_map::clear()
```

Передаёт управление m_flat_tree.clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1368–1369

```
1369 Вызывает m_flat_tree.clear()
```

<a id="sym-1631354"></a>

## boost::container::flat_map::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1382 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD key_compare boost::container::flat_map::key_comp() const
```

AST · строки 1382–1383

```
1383 Возвращает dtl::force_copy<key_compare>(m_flat_tree.key_comp())
```

<a id="sym-1631355"></a>

## boost::container::flat_map::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1390 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD value_compare boost::container::flat_map::value_comp() const
```

AST · строки 1390–1391

```
1391 Возвращает value_compare(dtl::force_copy<key_compare>(m_flat_tree.key_comp()))
```

<a id="sym-1631356"></a>

## boost::container::flat_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1404 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::find(const key_type & x)
```

AST · строки 1404–1405

```
1405 Возвращает dtl::force_copy<iterator>(m_flat_tree.find(x))
```

<a id="sym-1631357"></a>

## boost::container::flat_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1412 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::find(const key_type & x) const
```

AST · строки 1412–1413

```
1413 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.find(x))
```

<a id="sym-1631358"></a>

## boost::container::flat_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1424 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::find(const K & x)
```

AST · строки 1424–1425

```
1425 Возвращает dtl::force_copy<iterator>(m_flat_tree.find(x))
```

<a id="sym-1631359"></a>

## boost::container::flat_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1436 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::find(const K & x) const
```

AST · строки 1436–1437

```
1437 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.find(x))
```

<a id="sym-1631360"></a>

## boost::container::flat_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1443 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_map::count(const key_type & x) const
```

AST · строки 1443–1444

```
1444 Возвращает static_cast<size_type>(m_flat_tree.find(x) != m_flat_tree.end())
```

<a id="sym-1631361"></a>

## boost::container::flat_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1454 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_map::count(const K & x) const
```

Возвращает результат m_flat_tree.count с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1454–1457

```
1457 Возвращает m_flat_tree.count(x)
```

<a id="sym-1631362"></a>

## boost::container::flat_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1464 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::flat_map::contains(const key_type & x) const
```

AST · строки 1464–1465

```
1465 Возвращает m_flat_tree.find(x) != m_flat_tree.end()
```

<a id="sym-1631363"></a>

## boost::container::flat_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1476 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::flat_map::contains(const K & x) const
```

AST · строки 1476–1477

```
1477 Возвращает m_flat_tree.find(x) != m_flat_tree.end()
```

<a id="sym-1631364"></a>

## boost::container::flat_map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1484 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::lower_bound(const key_type & x)
```

AST · строки 1484–1485

```
1485 Возвращает dtl::force_copy<iterator>(m_flat_tree.lower_bound(x))
```

<a id="sym-1631365"></a>

## boost::container::flat_map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1492 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::lower_bound(const key_type & x) const
```

AST · строки 1492–1493

```
1493 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.lower_bound(x))
```

<a id="sym-1631366"></a>

## boost::container::flat_map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1504 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::lower_bound(const K & x)
```

AST · строки 1504–1505

```
1505 Возвращает dtl::force_copy<iterator>(m_flat_tree.lower_bound(x))
```

<a id="sym-1631367"></a>

## boost::container::flat_map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1516 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::lower_bound(const K & x) const
```

AST · строки 1516–1517

```
1517 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.lower_bound(x))
```

<a id="sym-1631368"></a>

## boost::container::flat_map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1524 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::upper_bound(const key_type & x)
```

AST · строки 1524–1525

```
1525 Возвращает dtl::force_copy<iterator>(m_flat_tree.upper_bound(x))
```

<a id="sym-1631369"></a>

## boost::container::flat_map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1532 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::upper_bound(const key_type & x) const
```

AST · строки 1532–1533

```
1533 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.upper_bound(x))
```

<a id="sym-1631370"></a>

## boost::container::flat_map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1544 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_map::upper_bound(const K & x)
```

AST · строки 1544–1545

```
1545 Возвращает dtl::force_copy<iterator>(m_flat_tree.upper_bound(x))
```

<a id="sym-1631371"></a>

## boost::container::flat_map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1556 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_map::upper_bound(const K & x) const
```

AST · строки 1556–1557

```
1557 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.upper_bound(x))
```

<a id="sym-1631372"></a>

## boost::container::flat_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1563 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<iterator,iterator> boost::container::flat_map::equal_range(const key_type & x)
```

AST · строки 1563–1564

```
1564 Возвращает dtl::force_copy<std::pair<iterator,iterator> >(m_flat_tree.lower_bound_range(x))
```

<a id="sym-1631373"></a>

## boost::container::flat_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1570 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<const_iterator,const_iterator> boost::container::flat_map::equal_range(const key_type & x) const
```

AST · строки 1570–1571

```
1571 Возвращает dtl::force_copy<std::pair<const_iterator,const_iterator> >(m_flat_tree.lower_bound_range(x))
```

<a id="sym-1631374"></a>

## boost::container::flat_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1581 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<iterator,iterator> boost::container::flat_map::equal_range(const K & x)
```

AST · строки 1581–1584

```
1584 Возвращает dtl::force_copy<std::pair<iterator,iterator> >(m_flat_tree.equal_range(x))
```

<a id="sym-1631375"></a>

## boost::container::flat_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1594 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<const_iterator,const_iterator> boost::container::flat_map::equal_range(const K & x) const
```

AST · строки 1594–1597

```
1597 Возвращает dtl::force_copy<std::pair<const_iterator,const_iterator> >(m_flat_tree.equal_range(x))
```

<a id="sym-1631376"></a>

## boost::container::flat_map::extract_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1606 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD sequence_type boost::container::flat_map::extract_sequence()
```

AST · строки 1606–1609

```
1608 Возвращает boost::move(dtl::force<sequence_type>(m_flat_tree.get_sequence_ref()))
```

<a id="sym-1631377"></a>

## boost::container::flat_map::adopt_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1617 · function

```
void boost::container::flat_map::adopt_sequence(BOOST_RV_REF (sequence_type)seq)
```

AST · строки 1617–1618

```
1618 Вызывает this->m_flat_tree.adopt_sequence_unique(boost::move(dtl::force<impl_sequence_type>(seq)))
```

<a id="sym-1631378"></a>

## boost::container::flat_map::adopt_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1629 · function

```
void boost::container::flat_map::adopt_sequence(ordered_unique_range_t,BOOST_RV_REF (sequence_type)seq)
```

Границы Ctags · строки 1629–1630

```
1630 Вызывает this->m_flat_tree.adopt_sequence_unique(ordered_unique_range_t(), boost::move(dtl::force<impl_sequence_type>(seq)))
```

<a id="sym-1631379"></a>

## boost::container::flat_map::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1637 · function

```
const sequence_type & boost::container::flat_map::sequence() const
```

Границы Ctags · строки 1637–1638

```
1638 Возвращает dtl::force<sequence_type>(m_flat_tree.get_sequence_cref())
```

<a id="sym-1631380"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1644 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const flat_map & x,const flat_map & y)
```

AST · строки 1644–1645

```
1645 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1631381"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1651 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const flat_map & x,const flat_map & y)
```

AST · строки 1651–1652

```
1652 Возвращает !(x == y)
```

<a id="sym-1631382"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1658 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const flat_map & x,const flat_map & y)
```

AST · строки 1658–1659

```
1659 Возвращает ::boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1631383"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1665 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const flat_map & x,const flat_map & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1665–1666

```
1666 Возвращает y < x
```

<a id="sym-1631384"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1672 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const flat_map & x,const flat_map & y)
```

AST · строки 1672–1673

```
1673 Возвращает !(y < x)
```

<a id="sym-1631385"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1679 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const flat_map & x,const flat_map & y)
```

AST · строки 1679–1680

```
1680 Возвращает !(x < y)
```

<a id="sym-1631386"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1685 · function

```
void boost::container::swap(flat_map & x,flat_map & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1685–1687

```
1687 Вызывает x.swap(y)
```

<a id="sym-1631387"></a>

## boost::container::flat_map::priv_subscript

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1691 · function

```
mapped_type & boost::container::flat_map::priv_subscript(const key_type & k)
```

Границы Ctags · строки 1691–1701

```
1693 Объявляет — iterator i = this->lower_bound(k);
1695 Если (i == end() || key_comp()(k, (*i).first))
1696   Объявляет — dtl::value_init<mapped_type> m;
1697   Объявляет — impl_value_type v(k, ::boost::move(m.m_t));
1698   Записывает в i значение dtl::force_copy<iterator>(this->m_flat_tree.insert_equal(::boost::move(v)))
1700 Возвращает (*i).second
```

<a id="sym-1631388"></a>

## boost::container::flat_map::priv_subscript

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1702 · function

```
mapped_type & boost::container::flat_map::priv_subscript(BOOST_RV_REF (key_type)mk)
```

Границы Ctags · строки 1702–1713

```
1704 Объявляет — key_type &k = mk;
1705 Объявляет — iterator i = this->lower_bound(k);
1707 Если (i == end() || key_comp()(k, (*i).first))
1708   Объявляет — dtl::value_init<mapped_type> m;
1709   Объявляет — impl_value_type v(::boost::move(k), ::boost::move(m.m_t));
1710   Записывает в i значение dtl::force_copy<iterator>(this->m_flat_tree.insert_equal(::boost::move(v)))
1712 Возвращает (*i).second
```

<a id="sym-1631389"></a>

## boost::container::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1720 · prototype

```
boost::container::flat_map(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631390"></a>

## boost::container::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1725 · prototype

```
boost::container::flat_map(InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631391"></a>

## boost::container::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1743 · prototype

```
boost::container::flat_map(InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631392"></a>

## boost::container::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1750 · prototype

```
boost::container::flat_map(ordered_unique_range_t,InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631393"></a>

## boost::container::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1755 · prototype

```
boost::container::flat_map(ordered_unique_range_t,InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631394"></a>

## boost::container::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1773 · prototype

```
boost::container::flat_map(ordered_unique_range_t,InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631395"></a>

## boost::container::flat_multimap::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1884 · function

```
impl_tree_t & boost::container::flat_multimap::tree()
```

Границы Ctags · строки 1884–1885

```
1885 Возвращает m_flat_tree
```

<a id="sym-1631396"></a>

## boost::container::flat_multimap::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1887 · function

```
const impl_tree_t & boost::container::flat_multimap::tree() const
```

Границы Ctags · строки 1887–1888

```
1888 Возвращает m_flat_tree
```

<a id="sym-1631397"></a>

## boost::container::flat_multimap::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1935 · function

```
flat_multimap () boost::container::flat_multimap::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<AllocatorOrContainer>::value && dtl::is_nothrow_default_constructible<Compare>::value)
```

AST · строки 1935–1938

```
1937 Инициализирует — : m_flat_tree()
1938 Пустое тело функции.
```

<a id="sym-1631398"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1943 · function

```
boost::container::flat_multimap::flat_multimap(const allocator_type & a)
```

AST · строки 1943–1945

```
1944 Инициализирует — : m_flat_tree(dtl::force<const impl_allocator_type>(a))
1945 Пустое тело функции.
```

<a id="sym-1631399"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1951 · function

```
boost::container::flat_multimap::flat_multimap(const Compare & comp)
```

AST · строки 1951–1953

```
1952 Инициализирует — : m_flat_tree(comp)
1953 Пустое тело функции.
```

<a id="sym-1631400"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1960 · function

```
boost::container::flat_multimap::flat_multimap(const Compare & comp,const allocator_type & a)
```

AST · строки 1960–1962

```
1961 Инициализирует — : m_flat_tree(comp, dtl::force<const impl_allocator_type>(a))
1962 Пустое тело функции.
```

<a id="sym-1631401"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1971 · function

```
boost::container::flat_multimap::flat_multimap(InputIterator first,InputIterator last)
```

AST · строки 1971–1973

```
1972 Инициализирует — : m_flat_tree(false, first, last)
1973 Пустое тело функции.
```

<a id="sym-1631402"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1982 · function

```
boost::container::flat_multimap::flat_multimap(InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 1982–1984

```
1983 Инициализирует — : m_flat_tree(false, first, last, dtl::force<const impl_allocator_type>(a))
1984 Пустое тело функции.
```

<a id="sym-1631403"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 1993 · function

```
boost::container::flat_multimap::flat_multimap(InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 1993–1995

```
1994 Инициализирует — : m_flat_tree(false, first, last, comp)
1995 Пустое тело функции.
```

<a id="sym-1631404"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2004 · function

```
boost::container::flat_multimap::flat_multimap(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 2004–2006

```
2005 Инициализирует — : m_flat_tree(false, first, last, comp, dtl::force<const impl_allocator_type>(a))
2006 Пустое тело функции.
```

<a id="sym-1631405"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2019 · function

```
boost::container::flat_multimap::flat_multimap(ordered_range_t,InputIterator first,InputIterator last)
```

AST · строки 2019–2021

```
2020 Инициализирует — : m_flat_tree(ordered_range, first, last)
2021 Пустое тело функции.
```

<a id="sym-1631406"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2034 · function

```
boost::container::flat_multimap::flat_multimap(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 2034–2036

```
2035 Инициализирует — : m_flat_tree(ordered_range, first, last, comp)
2036 Пустое тело функции.
```

<a id="sym-1631407"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2049 · function

```
boost::container::flat_multimap::flat_multimap(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 2049–2051

```
2050 Инициализирует — : m_flat_tree(ordered_range, first, last, comp, a)
2051 Пустое тело функции.
```

<a id="sym-1631408"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2064 · function

```
boost::container::flat_multimap::flat_multimap(ordered_range_t,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 2064–2066

```
2065 Инициализирует — : m_flat_tree(ordered_range, first, last, Compare(), a)
2066 Пустое тело функции.
```

<a id="sym-1631409"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2075 · function

```
boost::container::flat_multimap::flat_multimap(std::initializer_list<value_type> il)
```

AST · строки 2075–2079

```
2076 Инициализирует — : m_flat_tree( false , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end())
2079 Пустое тело функции.
```

<a id="sym-1631410"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2087 · function

```
boost::container::flat_multimap::flat_multimap(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 2087–2092

```
2088 Инициализирует — : m_flat_tree(false , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end() , dtl::force<const impl_allocator_type>(a))
2092 Пустое тело функции.
```

<a id="sym-1631411"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2100 · function

```
boost::container::flat_multimap::flat_multimap(std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 2100–2104

```
2101 Инициализирует — : m_flat_tree(false , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end(), comp)
2104 Пустое тело функции.
```

<a id="sym-1631412"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2112 · function

```
boost::container::flat_multimap::flat_multimap(std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 2112–2117

```
2113 Инициализирует — : m_flat_tree( false , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end() , comp, dtl::force<const impl_allocator_type>(a))
2117 Пустое тело функции.
```

<a id="sym-1631413"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2129 · function

```
boost::container::flat_multimap::flat_multimap(ordered_range_t,std::initializer_list<value_type> il)
```

AST · строки 2129–2133

```
2130 Инициализирует — : m_flat_tree( ordered_range , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end())
2133 Пустое тело функции.
```

<a id="sym-1631414"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2145 · function

```
boost::container::flat_multimap::flat_multimap(ordered_range_t,std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 2145–2149

```
2146 Инициализирует — : m_flat_tree( ordered_range , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end(), comp)
2149 Пустое тело функции.
```

<a id="sym-1631415"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2161 · function

```
boost::container::flat_multimap::flat_multimap(ordered_range_t,std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 2161–2166

```
2162 Инициализирует — : m_flat_tree( ordered_range , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end() , comp, dtl::force<const impl_allocator_type>(a))
2166 Пустое тело функции.
```

<a id="sym-1631416"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2173 · function

```
boost::container::flat_multimap::flat_multimap(const flat_multimap & x)
```

AST · строки 2173–2175

```
2174 Инициализирует — : m_flat_tree(x.m_flat_tree)
2175 Пустое тело функции.
```

<a id="sym-1631417"></a>

## boost::container::flat_multimap::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2184 · function

```
boost::container::flat_multimap::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 2184–2186

```
2185 Инициализирует — : m_flat_tree(boost::move(x.m_flat_tree))
2186 Пустое тело функции.
```

<a id="sym-1631418"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2192 · function

```
boost::container::flat_multimap::flat_multimap(const flat_multimap & x,const allocator_type & a)
```

AST · строки 2192–2194

```
2193 Инициализирует — : m_flat_tree(x.m_flat_tree, dtl::force<const impl_allocator_type>(a))
2194 Пустое тело функции.
```

<a id="sym-1631419"></a>

## boost::container::flat_multimap::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2201 · function

```
boost::container::flat_multimap::flat_multimap(BOOST_RV_REF (flat_multimap)x,const allocator_type & a)
```

Границы Ctags · строки 2201–2203

```
2203 Пустое тело функции.
```

<a id="sym-1631420"></a>

## boost::container::flat_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2209 · function

```
flat_multimap & boost::container::flat_multimap::operator =(BOOST_COPY_ASSIGN_REF (flat_multimap)x)
```

Границы Ctags · строки 2209–2210

```
2210 Записывает в m_flat_tree значение x.m_flat_tree
2210 Возвращает *this
```

<a id="sym-1631421"></a>

## boost::container::flat_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2216 · function

```
flat_multimap & boost::container::flat_multimap::operator =(BOOST_RV_REF (flat_multimap)x)
```

Границы Ctags · строки 2216–2220

```
2220 Записывает в m_flat_tree значение boost::move(x.m_flat_tree)
2220 Возвращает *this
```

<a id="sym-1631422"></a>

## boost::container::flat_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2227 · function

```
flat_multimap & boost::container::flat_multimap::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 2227–2232

```
2229 Вызывает this->clear()
2230 Вызывает this->insert(il.begin(), il.end())
2231 Возвращает *this
```

<a id="sym-1631423"></a>

## boost::container::flat_multimap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2240 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::flat_multimap::get_allocator() const
```

Границы Ctags · строки 2240–2241

```
2241 Возвращает dtl::force_copy<allocator_type>(m_flat_tree.get_allocator())
```

<a id="sym-1631424"></a>

## boost::container::flat_multimap::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2251 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stored_allocator_type & boost::container::flat_multimap::get_stored_allocator()
```

Границы Ctags · строки 2251–2252

```
2252 Возвращает dtl::force<stored_allocator_type>(m_flat_tree.get_stored_allocator())
```

<a id="sym-1631425"></a>

## boost::container::flat_multimap::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2262 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const stored_allocator_type & boost::container::flat_multimap::get_stored_allocator() const
```

Границы Ctags · строки 2262–2263

```
2263 Возвращает dtl::force<const stored_allocator_type>(m_flat_tree.get_stored_allocator())
```

<a id="sym-1631426"></a>

## boost::container::flat_multimap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2277 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::begin()
```

Границы Ctags · строки 2277–2278

```
2278 Возвращает dtl::force_copy<iterator>(m_flat_tree.begin())
```

<a id="sym-1631427"></a>

## boost::container::flat_multimap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2286 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::begin() const
```

Границы Ctags · строки 2286–2287

```
2287 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.begin())
```

<a id="sym-1631428"></a>

## boost::container::flat_multimap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2295 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::end()
```

Границы Ctags · строки 2295–2296

```
2296 Возвращает dtl::force_copy<iterator>(m_flat_tree.end())
```

<a id="sym-1631429"></a>

## boost::container::flat_multimap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2304 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::end() const
```

Границы Ctags · строки 2304–2305

```
2305 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.end())
```

<a id="sym-1631430"></a>

## boost::container::flat_multimap::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2314 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::flat_multimap::rbegin()
```

Границы Ctags · строки 2314–2315

```
2315 Возвращает dtl::force_copy<reverse_iterator>(m_flat_tree.rbegin())
```

<a id="sym-1631431"></a>

## boost::container::flat_multimap::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2324 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::flat_multimap::rbegin() const
```

Границы Ctags · строки 2324–2325

```
2325 Возвращает dtl::force_copy<const_reverse_iterator>(m_flat_tree.rbegin())
```

<a id="sym-1631432"></a>

## boost::container::flat_multimap::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2334 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::flat_multimap::rend()
```

Границы Ctags · строки 2334–2335

```
2335 Возвращает dtl::force_copy<reverse_iterator>(m_flat_tree.rend())
```

<a id="sym-1631433"></a>

## boost::container::flat_multimap::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2344 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::flat_multimap::rend() const
```

Границы Ctags · строки 2344–2345

```
2345 Возвращает dtl::force_copy<const_reverse_iterator>(m_flat_tree.rend())
```

<a id="sym-1631434"></a>

## boost::container::flat_multimap::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2353 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::cbegin() const
```

Границы Ctags · строки 2353–2354

```
2354 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.cbegin())
```

<a id="sym-1631435"></a>

## boost::container::flat_multimap::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2362 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::cend() const
```

Границы Ctags · строки 2362–2363

```
2363 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.cend())
```

<a id="sym-1631436"></a>

## boost::container::flat_multimap::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2372 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::flat_multimap::crbegin() const
```

Границы Ctags · строки 2372–2373

```
2373 Возвращает dtl::force_copy<const_reverse_iterator>(m_flat_tree.crbegin())
```

<a id="sym-1631437"></a>

## boost::container::flat_multimap::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2382 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::flat_multimap::crend() const
```

Границы Ctags · строки 2382–2383

```
2383 Возвращает dtl::force_copy<const_reverse_iterator>(m_flat_tree.crend())
```

<a id="sym-1631438"></a>

## boost::container::flat_multimap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2397 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::flat_multimap::empty() const
```

Возвращает результат m_flat_tree.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2397–2398

```
2398 Возвращает m_flat_tree.empty()
```

<a id="sym-1631439"></a>

## boost::container::flat_multimap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2406 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_multimap::size() const
```

Возвращает результат m_flat_tree.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2406–2407

```
2407 Возвращает m_flat_tree.size()
```

<a id="sym-1631440"></a>

## boost::container::flat_multimap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2415 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_multimap::max_size() const
```

Возвращает результат m_flat_tree.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2415–2416

```
2416 Возвращает m_flat_tree.max_size()
```

<a id="sym-1631441"></a>

## boost::container::flat_multimap::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2425 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_multimap::capacity() const
```

Возвращает результат m_flat_tree.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2425–2426

```
2426 Возвращает m_flat_tree.capacity()
```

<a id="sym-1631442"></a>

## boost::container::flat_multimap::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2439 · function

```
void boost::container::flat_multimap::reserve(size_type cnt)
```

Передаёт управление m_flat_tree.reserve с аргументами cnt. Сам вызов записан как отдельная инструкция.

AST · строки 2439–2440

```
2440 Вызывает m_flat_tree.reserve(cnt)
```

<a id="sym-1631443"></a>

## boost::container::flat_multimap::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2449 · function

```
void boost::container::flat_multimap::shrink_to_fit()
```

Передаёт управление m_flat_tree.shrink_to_fit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2449–2450

```
2450 Вызывает m_flat_tree.shrink_to_fit()
```

<a id="sym-1631444"></a>

## boost::container::flat_multimap::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2454 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::nth(size_type n)
```

Границы Ctags · строки 2454–2455

```
2455 Возвращает dtl::force_copy<iterator>(m_flat_tree.nth(n))
```

<a id="sym-1631445"></a>

## boost::container::flat_multimap::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2459 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::nth(size_type n) const
```

Границы Ctags · строки 2459–2460

```
2460 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.nth(n))
```

<a id="sym-1631446"></a>

## boost::container::flat_multimap::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2464 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_multimap::index_of(iterator p)
```

Границы Ctags · строки 2464–2465

```
2465 Возвращает m_flat_tree.index_of(dtl::force_copy<impl_iterator>(p))
```

<a id="sym-1631447"></a>

## boost::container::flat_multimap::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2469 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_multimap::index_of(const_iterator p) const
```

AST · строки 2469–2470

```
2470 Возвращает m_flat_tree.index_of(dtl::force_copy<impl_const_iterator>(p))
```

<a id="sym-1631448"></a>

## boost::container::flat_multimap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2484 · function

```
iterator boost::container::flat_multimap::emplace(BOOST_FWD_REF (Args)...args)
```

AST · строки 2484–2485

```
2485 Возвращает dtl::force_copy<iterator>(m_flat_tree.emplace_equal(boost::forward<Args>(args)...))
```

<a id="sym-1631449"></a>

## boost::container::flat_multimap::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2501 · function

```
iterator boost::container::flat_multimap::emplace_hint(const_iterator hint,BOOST_FWD_REF (Args)...args)
```

AST · строки 2501–2505

```
2503 Возвращает dtl::force_copy<iterator>(m_flat_tree.emplace_hint_equal (dtl::force_copy<impl_const_iterator>(hint), boost::forward<Args>(args)...))
```

<a id="sym-1631450"></a>

## boost::container::flat_multimap::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2521 · function

```
boost::container::flat_multimap::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_FLAT_MULTIMAP_EMPLACE_CODE)
```

Границы Ctags · строки 2521–2537

```
2535 Возвращает dtl::force_copy<iterator>( m_flat_tree.insert_equal(dtl::force<const impl_value_type>(x)))
```

<a id="sym-1631451"></a>

## boost::container::flat_multimap::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2547 · function

```
boost::container::flat_multimap::BOOST_CONTAINER_DOC1ST(iterator,typename dtl::enable_if_c<dtl::is_convertible<Pair BOOST_MOVE_I dtl_pair_t>::value BOOST_MOVE_I iterator>::type)
```

Границы Ctags · строки 2547–2552

```
2552 Возвращает dtl::force_copy<iterator>(m_flat_tree.emplace_equal(boost::forward<Pair>(x)))
```

<a id="sym-1631452"></a>

## boost::container::flat_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2565 · function

```
iterator boost::container::flat_multimap::insert(const_iterator p,const value_type & x)
```

AST · строки 2565–2570

```
2567 Возвращает dtl::force_copy<iterator> (m_flat_tree.insert_equal( dtl::force_copy<impl_const_iterator>(p) , dtl::force<const impl_value_type>(x)))
```

<a id="sym-1631453"></a>

## boost::container::flat_multimap::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2584 · function

```
boost::container::flat_multimap::BOOST_CONTAINER_DOC1ST(iterator,typename dtl::enable_if_c<dtl::is_convertible<Pair BOOST_MOVE_I dtl_pair_t>::value BOOST_MOVE_I iterator>::type)
```

Границы Ctags · строки 2584–2592

```
2590 Возвращает dtl::force_copy<iterator>( m_flat_tree.emplace_hint_equal(dtl::force_copy<impl_const_iterator>(p), boost::forward<Pair>(x)))
```

<a id="sym-1631454"></a>

## boost::container::flat_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2602 · function

```
void boost::container::flat_multimap::insert(InputIterator first,InputIterator last)
```

Передаёт управление m_flat_tree.insert_equal с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 2602–2603

```
2603 Вызывает m_flat_tree.insert_equal(first, last)
```

<a id="sym-1631455"></a>

## boost::container::flat_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2619 · function

```
void boost::container::flat_multimap::insert(ordered_range_t,InputIterator first,InputIterator last)
```

Передаёт управление m_flat_tree.insert_equal с аргументами ordered_range, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 2619–2620

```
2620 Вызывает m_flat_tree.insert_equal(ordered_range, first, last)
```

<a id="sym-1631456"></a>

## boost::container::flat_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2628 · function

```
void boost::container::flat_multimap::insert(std::initializer_list<value_type> il)
```

AST · строки 2628–2632

```
2630 Вызывает m_flat_tree.insert_equal( dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end())
```

<a id="sym-1631457"></a>

## boost::container::flat_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2645 · function

```
void boost::container::flat_multimap::insert(ordered_range_t,std::initializer_list<value_type> il)
```

AST · строки 2645–2650

```
2647 Вызывает m_flat_tree.insert_equal( ordered_range , dtl::force<impl_initializer_list>(il).begin() , dtl::force<impl_initializer_list>(il).end())
```

<a id="sym-1631458"></a>

## boost::container::flat_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2662 · function

```
void boost::container::flat_multimap::merge(flat_multimap<Key,T,C2,AllocatorOrContainer> & source)
```

AST · строки 2662–2663

```
2663 Вызывает m_flat_tree.merge_equal(source.tree())
```

<a id="sym-1631459"></a>

## boost::container::flat_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2667 · function

```
void boost::container::flat_multimap::merge(BOOST_RV_REF_BEG flat_multimap<Key,T,C2,AllocatorOrContainer> BOOST_RV_REF_END source)
```

AST · строки 2667–2668

```
2668 Возвращает this->merge(static_cast<flat_multimap<Key, T, C2, AllocatorOrContainer>&>(source))
```

<a id="sym-1631460"></a>

## boost::container::flat_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2672 · function

```
void boost::container::flat_multimap::merge(flat_map<Key,T,C2,AllocatorOrContainer> & source)
```

AST · строки 2672–2673

```
2673 Вызывает m_flat_tree.merge_equal(source.tree())
```

<a id="sym-1631461"></a>

## boost::container::flat_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2677 · function

```
void boost::container::flat_multimap::merge(BOOST_RV_REF_BEG flat_map<Key,T,C2,AllocatorOrContainer> BOOST_RV_REF_END source)
```

AST · строки 2677–2678

```
2678 Возвращает this->merge(static_cast<flat_map<Key, T, C2, AllocatorOrContainer>&>(source))
```

<a id="sym-1631462"></a>

## boost::container::flat_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2690 · function

```
iterator boost::container::flat_multimap::erase(const_iterator p)
```

AST · строки 2690–2694

```
2692 Возвращает dtl::force_copy<iterator>( m_flat_tree.erase(dtl::force_copy<impl_const_iterator>(p)))
```

<a id="sym-1631463"></a>

## boost::container::flat_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2702 · function

```
size_type boost::container::flat_multimap::erase(const key_type & x)
```

Возвращает результат m_flat_tree.erase с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2702–2703

```
2703 Возвращает m_flat_tree.erase(x)
```

<a id="sym-1631464"></a>

## boost::container::flat_multimap::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2712 · function

```
boost::container::flat_multimap::BOOST_CONTAINER_DOC1ST(size_type,typename dtl::enable_if_c<dtl::is_transparent<key_compare>::value &&!dtl::is_convertible<K BOOST_MOVE_I iterator>::value &&!dtl::is_convertible<K BOOST_MOVE_I const_iterator>::value BOOST_MOVE_I size_type>::type)
```

Возвращает результат m_flat_tree.erase с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2712–2720

```
2720 Возвращает m_flat_tree.erase(x)
```

<a id="sym-1631465"></a>

## boost::container::flat_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2730 · function

```
iterator boost::container::flat_multimap::erase(const_iterator first,const_iterator last)
```

AST · строки 2730–2735

```
2732 Возвращает dtl::force_copy<iterator> (m_flat_tree.erase( dtl::force_copy<impl_const_iterator>(first) , dtl::force_copy<impl_const_iterator>(last)))
```

<a id="sym-1631466"></a>

## boost::container::flat_multimap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2742 · function

```
void boost::container::flat_multimap::swap(flat_multimap & x)
```

Передаёт управление m_flat_tree.swap с аргументами x.m_flat_tree. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2742–2745

```
2745 Вызывает m_flat_tree.swap(x.m_flat_tree)
```

<a id="sym-1631467"></a>

## boost::container::flat_multimap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2752 · function

```
void boost::container::flat_multimap::clear()
```

Передаёт управление m_flat_tree.clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2752–2753

```
2753 Вызывает m_flat_tree.clear()
```

<a id="sym-1631468"></a>

## boost::container::flat_multimap::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2766 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD key_compare boost::container::flat_multimap::key_comp() const
```

AST · строки 2766–2767

```
2767 Возвращает dtl::force_copy<key_compare>(m_flat_tree.key_comp())
```

<a id="sym-1631469"></a>

## boost::container::flat_multimap::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2774 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD value_compare boost::container::flat_multimap::value_comp() const
```

AST · строки 2774–2775

```
2775 Возвращает value_compare(dtl::force_copy<key_compare>(m_flat_tree.key_comp()))
```

<a id="sym-1631470"></a>

## boost::container::flat_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2788 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::find(const key_type & x)
```

AST · строки 2788–2789

```
2789 Возвращает dtl::force_copy<iterator>(m_flat_tree.find(x))
```

<a id="sym-1631471"></a>

## boost::container::flat_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2796 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::find(const key_type & x) const
```

AST · строки 2796–2797

```
2797 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.find(x))
```

<a id="sym-1631472"></a>

## boost::container::flat_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2808 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::find(const K & x)
```

AST · строки 2808–2809

```
2809 Возвращает dtl::force_copy<iterator>(m_flat_tree.find(x))
```

<a id="sym-1631473"></a>

## boost::container::flat_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2820 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::find(const K & x) const
```

AST · строки 2820–2821

```
2821 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.find(x))
```

<a id="sym-1631474"></a>

## boost::container::flat_multimap::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2827 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_multimap::count(const key_type & x) const
```

Возвращает результат m_flat_tree.count с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2827–2828

```
2828 Возвращает m_flat_tree.count(x)
```

<a id="sym-1631475"></a>

## boost::container::flat_multimap::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2838 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::flat_multimap::count(const K & x) const
```

Возвращает результат m_flat_tree.count с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2838–2839

```
2839 Возвращает m_flat_tree.count(x)
```

<a id="sym-1631476"></a>

## boost::container::flat_multimap::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2846 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::flat_multimap::contains(const key_type & x) const
```

AST · строки 2846–2847

```
2847 Возвращает m_flat_tree.find(x) != m_flat_tree.end()
```

<a id="sym-1631477"></a>

## boost::container::flat_multimap::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2858 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::flat_multimap::contains(const K & x) const
```

AST · строки 2858–2859

```
2859 Возвращает m_flat_tree.find(x) != m_flat_tree.end()
```

<a id="sym-1631478"></a>

## boost::container::flat_multimap::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2866 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::lower_bound(const key_type & x)
```

AST · строки 2866–2867

```
2867 Возвращает dtl::force_copy<iterator>(m_flat_tree.lower_bound(x))
```

<a id="sym-1631479"></a>

## boost::container::flat_multimap::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2874 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::lower_bound(const key_type & x) const
```

AST · строки 2874–2875

```
2875 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.lower_bound(x))
```

<a id="sym-1631480"></a>

## boost::container::flat_multimap::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2886 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::lower_bound(const K & x)
```

AST · строки 2886–2887

```
2887 Возвращает dtl::force_copy<iterator>(m_flat_tree.lower_bound(x))
```

<a id="sym-1631481"></a>

## boost::container::flat_multimap::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2898 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::lower_bound(const K & x) const
```

AST · строки 2898–2899

```
2899 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.lower_bound(x))
```

<a id="sym-1631482"></a>

## boost::container::flat_multimap::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2906 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::upper_bound(const key_type & x)
```

AST · строки 2906–2907

```
2907 Возвращает dtl::force_copy<iterator>(m_flat_tree.upper_bound(x))
```

<a id="sym-1631483"></a>

## boost::container::flat_multimap::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2914 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::upper_bound(const key_type & x) const
```

AST · строки 2914–2915

```
2915 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.upper_bound(x))
```

<a id="sym-1631484"></a>

## boost::container::flat_multimap::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2926 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::flat_multimap::upper_bound(const K & x)
```

AST · строки 2926–2927

```
2927 Возвращает dtl::force_copy<iterator>(m_flat_tree.upper_bound(x))
```

<a id="sym-1631485"></a>

## boost::container::flat_multimap::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2938 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::flat_multimap::upper_bound(const K & x) const
```

AST · строки 2938–2939

```
2939 Возвращает dtl::force_copy<const_iterator>(m_flat_tree.upper_bound(x))
```

<a id="sym-1631486"></a>

## boost::container::flat_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2945 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<iterator,iterator> boost::container::flat_multimap::equal_range(const key_type & x)
```

AST · строки 2945–2946

```
2946 Возвращает dtl::force_copy<std::pair<iterator,iterator> >(m_flat_tree.equal_range(x))
```

<a id="sym-1631487"></a>

## boost::container::flat_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2952 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<const_iterator,const_iterator> boost::container::flat_multimap::equal_range(const key_type & x) const
```

AST · строки 2952–2953

```
2953 Возвращает dtl::force_copy<std::pair<const_iterator,const_iterator> >(m_flat_tree.equal_range(x))
```

<a id="sym-1631488"></a>

## boost::container::flat_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2963 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<iterator,iterator> boost::container::flat_multimap::equal_range(const K & x)
```

AST · строки 2963–2964

```
2964 Возвращает dtl::force_copy<std::pair<iterator,iterator> >(m_flat_tree.equal_range(x))
```

<a id="sym-1631489"></a>

## boost::container::flat_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2974 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<const_iterator,const_iterator> boost::container::flat_multimap::equal_range(const K & x) const
```

AST · строки 2974–2975

```
2975 Возвращает dtl::force_copy<std::pair<const_iterator,const_iterator> >(m_flat_tree.equal_range(x))
```

<a id="sym-1631490"></a>

## boost::container::flat_multimap::extract_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2985 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD sequence_type boost::container::flat_multimap::extract_sequence()
```

AST · строки 2985–2986

```
2986 Возвращает boost::move(dtl::force<sequence_type>(m_flat_tree.get_sequence_ref()))
```

<a id="sym-1631491"></a>

## boost::container::flat_multimap::adopt_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 2994 · function

```
void boost::container::flat_multimap::adopt_sequence(BOOST_RV_REF (sequence_type)seq)
```

AST · строки 2994–2995

```
2995 Вызывает this->m_flat_tree.adopt_sequence_equal(boost::move(dtl::force<impl_sequence_type>(seq)))
```

<a id="sym-1631492"></a>

## boost::container::flat_multimap::adopt_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3005 · function

```
void boost::container::flat_multimap::adopt_sequence(ordered_range_t,BOOST_RV_REF (sequence_type)seq)
```

Границы Ctags · строки 3005–3006

```
3006 Вызывает this->m_flat_tree.adopt_sequence_equal(ordered_range_t(), boost::move(dtl::force<impl_sequence_type>(seq)))
```

<a id="sym-1631493"></a>

## boost::container::flat_multimap::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3013 · function

```
const sequence_type & boost::container::flat_multimap::sequence() const
```

Границы Ctags · строки 3013–3014

```
3014 Возвращает dtl::force<sequence_type>(m_flat_tree.get_sequence_cref())
```

<a id="sym-1631494"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3020 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const flat_multimap & x,const flat_multimap & y)
```

AST · строки 3020–3021

```
3021 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1631495"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3027 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const flat_multimap & x,const flat_multimap & y)
```

AST · строки 3027–3028

```
3028 Возвращает !(x == y)
```

<a id="sym-1631496"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3034 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const flat_multimap & x,const flat_multimap & y)
```

AST · строки 3034–3035

```
3035 Возвращает ::boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1631497"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3041 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const flat_multimap & x,const flat_multimap & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 3041–3042

```
3042 Возвращает y < x
```

<a id="sym-1631498"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3048 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const flat_multimap & x,const flat_multimap & y)
```

AST · строки 3048–3049

```
3049 Возвращает !(y < x)
```

<a id="sym-1631499"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3055 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const flat_multimap & x,const flat_multimap & y)
```

AST · строки 3055–3056

```
3056 Возвращает !(x < y)
```

<a id="sym-1631500"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3061 · function

```
void boost::container::swap(flat_multimap & x,flat_multimap & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 3061–3063

```
3063 Вызывает x.swap(y)
```

<a id="sym-1631501"></a>

## boost::container::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3073 · prototype

```
boost::container::flat_multimap(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631502"></a>

## boost::container::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3078 · prototype

```
boost::container::flat_multimap(InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631503"></a>

## boost::container::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3096 · prototype

```
boost::container::flat_multimap(InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631504"></a>

## boost::container::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3103 · prototype

```
boost::container::flat_multimap(ordered_range_t,InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631505"></a>

## boost::container::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3108 · prototype

```
boost::container::flat_multimap(ordered_range_t,InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631506"></a>

## boost::container::flat_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_map.hpp, строка 3126 · prototype

```
boost::container::flat_multimap(ordered_range_t,InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631507"></a>

## boost::container::flat_set::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 92 · function

```
tree_t & boost::container::flat_set::tree()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 92–93

```
93 Возвращает *this
```

<a id="sym-1631508"></a>

## boost::container::flat_set::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 95 · function

```
const tree_t & boost::container::flat_set::tree() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 95–96

```
96 Возвращает *this
```

<a id="sym-1631509"></a>

## boost::container::flat_set::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 137 · function

```
flat_set () boost::container::flat_set::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<AllocatorOrContainer>::value && dtl::is_nothrow_default_constructible<Compare>::value)
```

AST · строки 137–140

```
139 Инициализирует — : tree_t()
140 Пустое тело функции.
```

<a id="sym-1631510"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 147 · function

```
boost::container::flat_set::flat_set(const Compare & comp)
```

AST · строки 147–149

```
148 Инициализирует — : tree_t(comp)
149 Пустое тело функции.
```

<a id="sym-1631511"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 155 · function

```
boost::container::flat_set::flat_set(const allocator_type & a)
```

AST · строки 155–157

```
156 Инициализирует — : tree_t(a)
157 Пустое тело функции.
```

<a id="sym-1631512"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 164 · function

```
boost::container::flat_set::flat_set(const Compare & comp,const allocator_type & a)
```

AST · строки 164–166

```
165 Инициализирует — : tree_t(comp, a)
166 Пустое тело функции.
```

<a id="sym-1631513"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 175 · function

```
boost::container::flat_set::flat_set(InputIterator first,InputIterator last)
```

AST · строки 175–177

```
176 Инициализирует — : tree_t(true, first, last)
177 Пустое тело функции.
```

<a id="sym-1631514"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 186 · function

```
boost::container::flat_set::flat_set(InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 186–188

```
187 Инициализирует — : tree_t(true, first, last, a)
188 Пустое тело функции.
```

<a id="sym-1631515"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 197 · function

```
boost::container::flat_set::flat_set(InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 197–199

```
198 Инициализирует — : tree_t(true, first, last, comp)
199 Пустое тело функции.
```

<a id="sym-1631516"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 208 · function

```
boost::container::flat_set::flat_set(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 208–210

```
209 Инициализирует — : tree_t(true, first, last, comp, a)
210 Пустое тело функции.
```

<a id="sym-1631517"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 224 · function

```
boost::container::flat_set::flat_set(ordered_unique_range_t,InputIterator first,InputIterator last)
```

AST · строки 224–226

```
225 Инициализирует — : tree_t(ordered_unique_range, first, last)
226 Пустое тело функции.
```

<a id="sym-1631518"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 240 · function

```
boost::container::flat_set::flat_set(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 240–242

```
241 Инициализирует — : tree_t(ordered_unique_range, first, last, comp)
242 Пустое тело функции.
```

<a id="sym-1631519"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 256 · function

```
boost::container::flat_set::flat_set(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 256–258

```
257 Инициализирует — : tree_t(ordered_unique_range, first, last, comp, a)
258 Пустое тело функции.
```

<a id="sym-1631520"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 272 · function

```
boost::container::flat_set::flat_set(ordered_unique_range_t,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 272–274

```
273 Инициализирует — : tree_t(ordered_unique_range, first, last, Compare(), a)
274 Пустое тело функции.
```

<a id="sym-1631521"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 282 · function

```
boost::container::flat_set::flat_set(std::initializer_list<value_type> il)
```

AST · строки 282–284

```
283 Инициализирует — : tree_t(true, il.begin(), il.end())
284 Пустое тело функции.
```

<a id="sym-1631522"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 291 · function

```
boost::container::flat_set::flat_set(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 291–293

```
292 Инициализирует — : tree_t(true, il.begin(), il.end(), a)
293 Пустое тело функции.
```

<a id="sym-1631523"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 300 · function

```
boost::container::flat_set::flat_set(std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 300–302

```
301 Инициализирует — : tree_t(true, il.begin(), il.end(), comp)
302 Пустое тело функции.
```

<a id="sym-1631524"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 309 · function

```
boost::container::flat_set::flat_set(std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 309–311

```
310 Инициализирует — : tree_t(true, il.begin(), il.end(), comp, a)
311 Пустое тело функции.
```

<a id="sym-1631525"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 323 · function

```
boost::container::flat_set::flat_set(ordered_unique_range_t,std::initializer_list<value_type> il)
```

AST · строки 323–325

```
324 Инициализирует — : tree_t(ordered_unique_range, il.begin(), il.end())
325 Пустое тело функции.
```

<a id="sym-1631526"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 337 · function

```
boost::container::flat_set::flat_set(ordered_unique_range_t,std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 337–339

```
338 Инициализирует — : tree_t(ordered_unique_range, il.begin(), il.end(), comp)
339 Пустое тело функции.
```

<a id="sym-1631527"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 351 · function

```
boost::container::flat_set::flat_set(ordered_unique_range_t,std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 351–353

```
352 Инициализирует — : tree_t(ordered_unique_range, il.begin(), il.end(), comp, a)
353 Пустое тело функции.
```

<a id="sym-1631528"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 359 · function

```
boost::container::flat_set::flat_set(const flat_set & x)
```

AST · строки 359–361

```
360 Инициализирует — : tree_t(static_cast<const tree_t&>(x))
361 Пустое тело функции.
```

<a id="sym-1631529"></a>

## boost::container::flat_set::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 369 · function

```
boost::container::flat_set::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 369–371

```
370 Инициализирует — : tree_t(BOOST_MOVE_BASE(tree_t, x))
371 Пустое тело функции.
```

<a id="sym-1631530"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 376 · function

```
boost::container::flat_set::flat_set(const flat_set & x,const allocator_type & a)
```

AST · строки 376–378

```
377 Инициализирует — : tree_t(static_cast<const tree_t&>(x), a)
378 Пустое тело функции.
```

<a id="sym-1631531"></a>

## boost::container::flat_set::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 384 · function

```
boost::container::flat_set::flat_set(BOOST_RV_REF (flat_set)x,const allocator_type & a)
```

AST · строки 384–386

```
385 Инициализирует — : tree_t(BOOST_MOVE_BASE(tree_t, x), a)
386 Пустое тело функции.
```

<a id="sym-1631532"></a>

## boost::container::flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 391 · function

```
flat_set & boost::container::flat_set::operator =(BOOST_COPY_ASSIGN_REF (flat_set)x)
```

Границы Ctags с фрагментами · строки 391–392

```
392 Возвращает static_cast<flat_set&>(this->tree_t::operator=(static_cast<const tree_t&>(x)))
```

<a id="sym-1631533"></a>

## boost::container::flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 400 · function

```
flat_set & boost::container::flat_set::operator =(BOOST_RV_REF (flat_set)x)
```

Границы Ctags с фрагментами · строки 400–404

```
404 Возвращает static_cast<flat_set&>(this->tree_t::operator=(BOOST_MOVE_BASE(tree_t, x)))
```

<a id="sym-1631534"></a>

## boost::container::flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 410 · function

```
flat_set & boost::container::flat_set::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 410–415

```
412 Вызывает this->clear()
413 Вызывает this->insert(il.begin(), il.end())
414 Возвращает *this
```

<a id="sym-1631535"></a>

## boost::container::flat_set::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 423 · prototype

```
allocator_type boost::container::flat_set::get_allocator() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a copy of the allocator that
!   was passed to the object's constructor.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631536"></a>

## boost::container::flat_set::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 432 · prototype

```
stored_allocator_type & boost::container::flat_set::get_stored_allocator()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reference to the internal allocator.
!
! <b>Throws</b>: Nothing
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1631537"></a>

## boost::container::flat_set::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 441 · prototype

```
const stored_allocator_type & boost::container::flat_set::get_stored_allocator() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reference to the internal allocator.
!
! <b>Throws</b>: Nothing
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1631538"></a>

## boost::container::flat_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 448 · prototype

```
iterator boost::container::flat_set::begin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631539"></a>

## boost::container::flat_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 455 · prototype

```
const_iterator boost::container::flat_set::begin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631540"></a>

## boost::container::flat_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 462 · prototype

```
iterator boost::container::flat_set::end()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631541"></a>

## boost::container::flat_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 469 · prototype

```
const_iterator boost::container::flat_set::end() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631542"></a>

## boost::container::flat_set::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 477 · prototype

```
reverse_iterator boost::container::flat_set::rbegin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631543"></a>

## boost::container::flat_set::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 485 · prototype

```
const_reverse_iterator boost::container::flat_set::rbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631544"></a>

## boost::container::flat_set::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 493 · prototype

```
reverse_iterator boost::container::flat_set::rend()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631545"></a>

## boost::container::flat_set::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 501 · prototype

```
const_reverse_iterator boost::container::flat_set::rend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631546"></a>

## boost::container::flat_set::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 508 · prototype

```
const_iterator boost::container::flat_set::cbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631547"></a>

## boost::container::flat_set::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 515 · prototype

```
const_iterator boost::container::flat_set::cend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631548"></a>

## boost::container::flat_set::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 523 · prototype

```
const_reverse_iterator boost::container::flat_set::crbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631549"></a>

## boost::container::flat_set::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 531 · prototype

```
const_reverse_iterator boost::container::flat_set::crend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631550"></a>

## boost::container::flat_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 538 · prototype

```
bool boost::container::flat_set::empty() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns true if the container contains no elements.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631551"></a>

## boost::container::flat_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 545 · prototype

```
size_type boost::container::flat_set::size() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the number of the elements contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631552"></a>

## boost::container::flat_set::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 552 · prototype

```
size_type boost::container::flat_set::max_size() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the largest possible size of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631553"></a>

## boost::container::flat_set::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 560 · prototype

```
size_type boost::container::flat_set::capacity() const
```

Комментарий исходника

```
! <b>Effects</b>: Number of elements for which memory has been allocated.
!   capacity() is always greater than or equal to size().
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631554"></a>

## boost::container::flat_set::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 572 · prototype

```
void boost::container::flat_set::reserve(size_type cnt)
```

Комментарий исходника

```
! <b>Effects</b>: If n is less than or equal to capacity(), or the
!   underlying container has no `reserve` member, this call has no
!   effect. Otherwise, it is a request for allocation of additional memory.
!   If the request is successful, then capacity() is greater than or equal to
!   n; otherwise, capacity() is unchanged. In either case, size() is unchanged.
!
! <b>Throws</b>: If memory allocation allocation throws or T's copy constructor throws.
!
! <b>Note</b>: If capacity() is less than "cnt", iterators and references to
!   to values might be invalidated.
```

<a id="sym-1631555"></a>

## boost::container::flat_set::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 580 · prototype

```
void boost::container::flat_set::shrink_to_fit()
```

Комментарий исходника

```
! <b>Effects</b>: Tries to deallocate the excess of memory created
with previous allocations. The size of the vector is unchanged
!
! <b>Throws</b>: If memory allocation throws, or Key's copy constructor throws.
!
! <b>Complexity</b>: Linear to size().
```

<a id="sym-1631556"></a>

## boost::container::flat_set::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 605 · function

```
std::pair<iterator,bool> boost::container::flat_set::emplace(BOOST_FWD_REF (Args)...args)
```

AST · строки 605–606

```
606 Возвращает this->tree_t::emplace_unique(boost::forward<Args>(args)...)
```

<a id="sym-1631557"></a>

## boost::container::flat_set::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 621 · function

```
iterator boost::container::flat_set::emplace_hint(const_iterator p,BOOST_FWD_REF (Args)...args)
```

AST · строки 621–622

```
622 Возвращает this->tree_t::emplace_hint_unique(p, boost::forward<Args>(args)...)
```

<a id="sym-1631558"></a>

## boost::container::flat_set::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 635 · prototype

```
boost::container::flat_set::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_FLAT_SET_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1631559"></a>

## boost::container::flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 665 · prototype

```
std::pair<iterator,bool> boost::container::flat_set::insert(value_type && x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a new value_type move constructed from the pair if and
! only if there is no element in the container with key equivalent to the key of x.
!
! <b>Returns</b>: The bool component of the returned pair is true if and only
!   if the insertion takes place, and the iterator component of the pair
!   points to the element with key equivalent to the key of x.
!
! <b>Complexity</b>: Logarithmic search time plus linear insertion
!   to the elements with bigger keys than x.
!
! <b>Note</b>: If an element is inserted it might invalidate elements.
```

<a id="sym-1631560"></a>

## boost::container::flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 685 · prototype

```
iterator boost::container::flat_set::insert(const_iterator p,const value_type & x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a copy of x in the container if and only if there is
!   no element in the container with key equivalent to the key of x.
!   p is a hint pointing to where the insert should start to search.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent
!   to the key of x.
!
! <b>Complexity</b>: Logarithmic search time (constant if x is inserted
!   right before p) plus insertion linear to the elements with bigger keys than x.
!
! <b>Note</b>: If an element is inserted it might invalidate elements.
```

<a id="sym-1631561"></a>

## boost::container::flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 696 · prototype

```
iterator boost::container::flat_set::insert(const_iterator p,value_type && x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts an element move constructed from x in the container.
!   p is a hint pointing to where the insert should start to search.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent to the key of x.
!
! <b>Complexity</b>: Logarithmic search time (constant if x is inserted
!   right before p) plus insertion linear to the elements with bigger keys than x.
!
! <b>Note</b>: If an element is inserted it might invalidate elements.
```

<a id="sym-1631562"></a>

## boost::container::flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 710 · function

```
BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG (insert,value_type,iterator,this->tree_t::insert_unique,const_iterator,const_iterator)void boost::container::flat_set::insert(InputIterator first,InputIterator last)
```

Передаёт управление this->tree_t::insert_unique с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 710–711

```
711 Вызывает this->tree_t::insert_unique(first, last)
```

<a id="sym-1631563"></a>

## boost::container::flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 724 · function

```
void boost::container::flat_set::insert(ordered_unique_range_t,InputIterator first,InputIterator last)
```

Передаёт управление this->tree_t::insert_unique с аргументами ordered_unique_range, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 724–725

```
725 Вызывает this->tree_t::insert_unique(ordered_unique_range, first, last)
```

<a id="sym-1631564"></a>

## boost::container::flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 734 · function

```
void boost::container::flat_set::insert(std::initializer_list<value_type> il)
```

AST · строки 734–735

```
735 Вызывает this->tree_t::insert_unique(il.begin(), il.end())
```

<a id="sym-1631565"></a>

## boost::container::flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 746 · function

```
void boost::container::flat_set::insert(ordered_unique_range_t,std::initializer_list<value_type> il)
```

AST · строки 746–747

```
747 Вызывает this->tree_t::insert_unique(ordered_unique_range, il.begin(), il.end())
```

<a id="sym-1631566"></a>

## boost::container::flat_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 752 · function

```
void boost::container::flat_set::merge(flat_set<Key,C2,AllocatorOrContainer> & source)
```

AST · строки 752–753

```
753 Вызывает this->tree_t::merge_unique(source.tree())
```

<a id="sym-1631567"></a>

## boost::container::flat_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 757 · function

```
void boost::container::flat_set::merge(BOOST_RV_REF_BEG flat_set<Key,C2,AllocatorOrContainer> BOOST_RV_REF_END source)
```

AST · строки 757–758

```
758 Возвращает this->merge(static_cast<flat_set<Key, C2, AllocatorOrContainer>&>(source))
```

<a id="sym-1631568"></a>

## boost::container::flat_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 762 · function

```
void boost::container::flat_set::merge(flat_multiset<Key,C2,AllocatorOrContainer> & source)
```

AST · строки 762–763

```
763 Вызывает this->tree_t::merge_unique(source.tree())
```

<a id="sym-1631569"></a>

## boost::container::flat_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 767 · function

```
void boost::container::flat_set::merge(BOOST_RV_REF_BEG flat_multiset<Key,C2,AllocatorOrContainer> BOOST_RV_REF_END source)
```

AST · строки 767–768

```
768 Возвращает this->merge(static_cast<flat_multiset<Key, C2, AllocatorOrContainer>&>(source))
```

<a id="sym-1631570"></a>

## boost::container::flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 776 · function

```
size_type boost::container::flat_set::erase(const key_type & x)
```

Возвращает результат this->tree_t::erase_unique с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–777

```
777 Возвращает this->tree_t::erase_unique(x)
```

<a id="sym-1631571"></a>

## boost::container::flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 791 · prototype

```
iterator boost::container::flat_set::erase(const_iterator p)
```

Комментарий исходника

```
! <b>Effects</b>: Erases the element pointed to by p.
!
! <b>Returns</b>: Returns an iterator pointing to the element immediately
!   following q prior to the element being erased. If no such element exists,
!   returns end().
!
! <b>Complexity</b>: Linear to the elements with keys bigger than p
!
! <b>Note</b>: Invalidates elements with keys
!   not less than the erased element.
```

<a id="sym-1631572"></a>

## boost::container::flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 801 · prototype

```
iterator boost::container::flat_set::erase(const_iterator first,const_iterator last)
```

Комментарий исходника

```
! <b>Effects</b>: Erases all the elements in the range [first, last).
!
! <b>Returns</b>: Returns last.
!
! <b>Complexity</b>: size()*N where N is the distance from first to last.
!
! <b>Complexity</b>: Logarithmic search time plus erasure time
!   linear to the elements with bigger keys.
```

<a id="sym-1631573"></a>

## boost::container::flat_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 808 · prototype

```
void boost::container::flat_set::swap(flat_set & x)
```

Комментарий исходника

```
! <b>Effects</b>: Swaps the contents of *this and x.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631574"></a>

## boost::container::flat_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 817 · prototype

```
void boost::container::flat_set::clear()
```

Комментарий исходника

```
! <b>Effects</b>: erase(begin(),end()).
!
! <b>Postcondition</b>: size() == 0.
!
! <b>Complexity</b>: linear in size().
```

<a id="sym-1631575"></a>

## boost::container::flat_set::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 823 · prototype

```
key_compare boost::container::flat_set::key_comp() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the comparison object out
!   of which a was constructed.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631576"></a>

## boost::container::flat_set::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 829 · prototype

```
value_compare boost::container::flat_set::value_comp() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns an object of value_compare constructed out
!   of the comparison object.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631577"></a>

## boost::container::flat_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 835 · prototype

```
iterator boost::container::flat_set::find(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631578"></a>

## boost::container::flat_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 841 · prototype

```
const_iterator boost::container::flat_set::find(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const_iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631579"></a>

## boost::container::flat_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 851 · prototype

```
iterator boost::container::flat_set::find(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631580"></a>

## boost::container::flat_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 861 · prototype

```
const_iterator boost::container::flat_set::find(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const_iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631581"></a>

## boost::container::flat_set::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 874 · prototype

```
iterator boost::container::flat_set::nth(size_type n)
```

Комментарий исходника

```
! <b>Requires</b>: size() >= n.
!
! <b>Effects</b>: Returns an iterator to the nth element
!   from the beginning of the container. Returns end()
!   if n == size().
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension
```

<a id="sym-1631582"></a>

## boost::container::flat_set::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 887 · prototype

```
const_iterator boost::container::flat_set::nth(size_type n) const
```

Комментарий исходника

```
! <b>Requires</b>: size() >= n.
!
! <b>Effects</b>: Returns a const_iterator to the nth element
!   from the beginning of the container. Returns end()
!   if n == size().
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension
```

<a id="sym-1631583"></a>

## boost::container::flat_set::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 899 · prototype

```
size_type boost::container::flat_set::index_of(iterator p)
```

Комментарий исходника

```
! <b>Requires</b>: begin() <= p <= end().
!
! <b>Effects</b>: Returns the index of the element pointed by p
!   and size() if p == end().
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension
```

<a id="sym-1631584"></a>

## boost::container::flat_set::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 911 · prototype

```
size_type boost::container::flat_set::index_of(const_iterator p) const
```

Комментарий исходника

```
! <b>Requires</b>: begin() <= p <= end().
!
! <b>Effects</b>: Returns the index of the element pointed by p
!   and size() if p == end().
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension
```

<a id="sym-1631585"></a>

## boost::container::flat_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 920 · function

```
size_type boost::container::flat_set::count(const key_type & x) const
```

AST · строки 920–921

```
921 Возвращает static_cast<size_type>(this->tree_t::find(x) != this->tree_t::cend())
```

<a id="sym-1631586"></a>

## boost::container::flat_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 930 · function

```
size_type boost::container::flat_set::count(const K & x) const
```

Возвращает результат this->tree_t::count с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–933

```
933 Возвращает this->tree_t::count(x)
```

<a id="sym-1631587"></a>

## boost::container::flat_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 941 · prototype

```
bool boost::container::flat_set::contains(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: Returns true if there is an element with key
!   equivalent to key in the container, otherwise false.
!
! <b>Complexity</b>: log(size()).
```

<a id="sym-1631588"></a>

## boost::container::flat_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 951 · prototype

```
bool boost::container::flat_set::contains(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: Returns true if there is an element with key
!   equivalent to key in the container, otherwise false.
!
! <b>Complexity</b>: log(size()).
```

<a id="sym-1631589"></a>

## boost::container::flat_set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 957 · prototype

```
iterator boost::container::flat_set::lower_bound(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to the first element with key not less
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631590"></a>

## boost::container::flat_set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 963 · prototype

```
const_iterator boost::container::flat_set::lower_bound(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to the first element with key not
!   less than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631591"></a>

## boost::container::flat_set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 973 · prototype

```
iterator boost::container::flat_set::lower_bound(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to the first element with key not less
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631592"></a>

## boost::container::flat_set::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 983 · prototype

```
const_iterator boost::container::flat_set::lower_bound(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const iterator pointing to the first element with key not
!   less than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631593"></a>

## boost::container::flat_set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 989 · prototype

```
iterator boost::container::flat_set::upper_bound(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to the first element with key greater
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631594"></a>

## boost::container::flat_set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 995 · prototype

```
const_iterator boost::container::flat_set::upper_bound(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to the first element with key
!   greater than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631595"></a>

## boost::container::flat_set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1005 · prototype

```
iterator boost::container::flat_set::upper_bound(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to the first element with key greater
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631596"></a>

## boost::container::flat_set::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1015 · prototype

```
const_iterator boost::container::flat_set::upper_bound(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const iterator pointing to the first element with key
!   greater than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631597"></a>

## boost::container::flat_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1022 · function

```
std::pair<const_iterator,const_iterator> boost::container::flat_set::equal_range(const key_type & x) const
```

Возвращает результат this->tree_t::lower_bound_range с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1022–1023

```
1023 Возвращает this->tree_t::lower_bound_range(x)
```

<a id="sym-1631598"></a>

## boost::container::flat_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1028 · function

```
std::pair<iterator,iterator> boost::container::flat_set::equal_range(const key_type & x)
```

Возвращает результат this->tree_t::lower_bound_range с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1029

```
1029 Возвращает this->tree_t::lower_bound_range(x)
```

<a id="sym-1631599"></a>

## boost::container::flat_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1038 · function

```
std::pair<iterator,iterator> boost::container::flat_set::equal_range(const K & x)
```

Возвращает результат this->tree_t::equal_range с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1041

```
1041 Возвращает this->tree_t::equal_range(x)
```

<a id="sym-1631600"></a>

## boost::container::flat_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1050 · function

```
std::pair<const_iterator,const_iterator> boost::container::flat_set::equal_range(const K & x) const
```

Возвращает результат this->tree_t::equal_range с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1050–1053

```
1053 Возвращает this->tree_t::equal_range(x)
```

<a id="sym-1631601"></a>

## boost::container::flat_set::extract_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1101 · prototype

```
sequence_type boost::container::flat_set::extract_sequence()
```

Комментарий исходника

```
! <b>Effects</b>: Extracts the internal sequence container.
!
! <b>Complexity</b>: Same as the move constructor of sequence_type, usually constant.
!
! <b>Postcondition</b>: this->empty()
!
! <b>Throws</b>: If sequence_type's move constructor throws
```

<a id="sym-1631602"></a>

## boost::container::flat_set::adopt_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1111 · function

```
void boost::container::flat_set::adopt_sequence(BOOST_RV_REF (sequence_type)seq)
```

AST · строки 1111–1112

```
1112 Вызывает this->tree_t::adopt_sequence_unique(boost::move(seq))
```

<a id="sym-1631603"></a>

## boost::container::flat_set::adopt_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1123 · function

```
void boost::container::flat_set::adopt_sequence(ordered_unique_range_t,BOOST_RV_REF (sequence_type)seq)
```

Границы Ctags · строки 1123–1124

```
1124 Вызывает this->tree_t::adopt_sequence_unique(ordered_unique_range_t(), boost::move(seq))
```

<a id="sym-1631604"></a>

## boost::container::flat_set::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1131 · function

```
const sequence_type & boost::container::flat_set::sequence() const
```

Возвращает результат this->get_sequence_cref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1131–1132

```
1132 Возвращает this->get_sequence_cref()
```

<a id="sym-1631605"></a>

## boost::container::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1138 · prototype

```
boost::container::flat_set(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631606"></a>

## boost::container::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1142 · prototype

```
boost::container::flat_set(InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631607"></a>

## boost::container::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1159 · prototype

```
boost::container::flat_set(InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631608"></a>

## boost::container::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1165 · prototype

```
boost::container::flat_set(ordered_unique_range_t,InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631609"></a>

## boost::container::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1170 · prototype

```
boost::container::flat_set(ordered_unique_range_t,InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631610"></a>

## boost::container::flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1187 · prototype

```
boost::container::flat_set(ordered_unique_range_t,InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631611"></a>

## boost::container::flat_multiset::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1248 · function

```
tree_t & boost::container::flat_multiset::tree()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1248–1249

```
1249 Возвращает *this
```

<a id="sym-1631612"></a>

## boost::container::flat_multiset::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1251 · function

```
const tree_t & boost::container::flat_multiset::tree() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1251–1252

```
1252 Возвращает *this
```

<a id="sym-1631613"></a>

## boost::container::flat_multiset::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1282 · function

```
flat_multiset () boost::container::flat_multiset::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<AllocatorOrContainer>::value && dtl::is_nothrow_default_constructible<Compare>::value)
```

AST · строки 1282–1285

```
1284 Инициализирует — : tree_t()
1285 Пустое тело функции.
```

<a id="sym-1631614"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1288 · function

```
boost::container::flat_multiset::flat_multiset(const Compare & comp)
```

AST · строки 1288–1290

```
1289 Инициализирует — : tree_t(comp)
1290 Пустое тело функции.
```

<a id="sym-1631615"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1293 · function

```
boost::container::flat_multiset::flat_multiset(const allocator_type & a)
```

AST · строки 1293–1295

```
1294 Инициализирует — : tree_t(a)
1295 Пустое тело функции.
```

<a id="sym-1631616"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1298 · function

```
boost::container::flat_multiset::flat_multiset(const Compare & comp,const allocator_type & a)
```

AST · строки 1298–1300

```
1299 Инициализирует — : tree_t(comp, a)
1300 Пустое тело функции.
```

<a id="sym-1631617"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1304 · function

```
boost::container::flat_multiset::flat_multiset(InputIterator first,InputIterator last)
```

AST · строки 1304–1306

```
1305 Инициализирует — : tree_t(false, first, last)
1306 Пустое тело функции.
```

<a id="sym-1631618"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1310 · function

```
boost::container::flat_multiset::flat_multiset(InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 1310–1312

```
1311 Инициализирует — : tree_t(false, first, last, a)
1312 Пустое тело функции.
```

<a id="sym-1631619"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1316 · function

```
boost::container::flat_multiset::flat_multiset(InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 1316–1318

```
1317 Инициализирует — : tree_t(false, first, last, comp)
1318 Пустое тело функции.
```

<a id="sym-1631620"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1322 · function

```
boost::container::flat_multiset::flat_multiset(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 1322–1324

```
1323 Инициализирует — : tree_t(false, first, last, comp, a)
1324 Пустое тело функции.
```

<a id="sym-1631621"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1336 · function

```
boost::container::flat_multiset::flat_multiset(ordered_range_t,InputIterator first,InputIterator last)
```

AST · строки 1336–1338

```
1337 Инициализирует — : tree_t(ordered_range, first, last)
1338 Пустое тело функции.
```

<a id="sym-1631622"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1350 · function

```
boost::container::flat_multiset::flat_multiset(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 1350–1352

```
1351 Инициализирует — : tree_t(ordered_range, first, last, comp)
1352 Пустое тело функции.
```

<a id="sym-1631623"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1364 · function

```
boost::container::flat_multiset::flat_multiset(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 1364–1366

```
1365 Инициализирует — : tree_t(ordered_range, first, last, comp, a)
1366 Пустое тело функции.
```

<a id="sym-1631624"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1378 · function

```
boost::container::flat_multiset::flat_multiset(ordered_range_t,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 1378–1380

```
1379 Инициализирует — : tree_t(ordered_range, first, last, Compare(), a)
1380 Пустое тело функции.
```

<a id="sym-1631625"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1384 · function

```
boost::container::flat_multiset::flat_multiset(std::initializer_list<value_type> il)
```

AST · строки 1384–1386

```
1385 Инициализирует — : tree_t(false, il.begin(), il.end())
1386 Пустое тело функции.
```

<a id="sym-1631626"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1389 · function

```
boost::container::flat_multiset::flat_multiset(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 1389–1391

```
1390 Инициализирует — : tree_t(false, il.begin(), il.end(), a)
1391 Пустое тело функции.
```

<a id="sym-1631627"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1394 · function

```
boost::container::flat_multiset::flat_multiset(std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 1394–1396

```
1395 Инициализирует — : tree_t(false, il.begin(), il.end(), comp)
1396 Пустое тело функции.
```

<a id="sym-1631628"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1399 · function

```
boost::container::flat_multiset::flat_multiset(std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 1399–1401

```
1400 Инициализирует — : tree_t(false, il.begin(), il.end(), comp, a)
1401 Пустое тело функции.
```

<a id="sym-1631629"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1412 · function

```
boost::container::flat_multiset::flat_multiset(ordered_range_t,std::initializer_list<value_type> il)
```

AST · строки 1412–1414

```
1413 Инициализирует — : tree_t(ordered_range, il.begin(), il.end())
1414 Пустое тело функции.
```

<a id="sym-1631630"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1425 · function

```
boost::container::flat_multiset::flat_multiset(ordered_range_t,std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 1425–1427

```
1426 Инициализирует — : tree_t(ordered_range, il.begin(), il.end(), comp)
1427 Пустое тело функции.
```

<a id="sym-1631631"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1438 · function

```
boost::container::flat_multiset::flat_multiset(ordered_range_t,std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 1438–1440

```
1439 Инициализирует — : tree_t(ordered_range, il.begin(), il.end(), comp, a)
1440 Пустое тело функции.
```

<a id="sym-1631632"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1444 · function

```
boost::container::flat_multiset::flat_multiset(const flat_multiset & x)
```

AST · строки 1444–1446

```
1445 Инициализирует — : tree_t(static_cast<const tree_t&>(x))
1446 Пустое тело функции.
```

<a id="sym-1631633"></a>

## boost::container::flat_multiset::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1450 · function

```
boost::container::flat_multiset::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 1450–1452

```
1451 Инициализирует — : tree_t(boost::move(static_cast<tree_t&>(x)))
1452 Пустое тело функции.
```

<a id="sym-1631634"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1455 · function

```
boost::container::flat_multiset::flat_multiset(const flat_multiset & x,const allocator_type & a)
```

AST · строки 1455–1457

```
1456 Инициализирует — : tree_t(static_cast<const tree_t&>(x), a)
1457 Пустое тело функции.
```

<a id="sym-1631635"></a>

## boost::container::flat_multiset::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1460 · function

```
boost::container::flat_multiset::flat_multiset(BOOST_RV_REF (flat_multiset)x,const allocator_type & a)
```

AST · строки 1460–1462

```
1461 Инициализирует — : tree_t(BOOST_MOVE_BASE(tree_t, x), a)
1462 Пустое тело функции.
```

<a id="sym-1631636"></a>

## boost::container::flat_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1465 · function

```
flat_multiset & boost::container::flat_multiset::operator =(BOOST_COPY_ASSIGN_REF (flat_multiset)x)
```

Границы Ctags с фрагментами · строки 1465–1466

```
1466 Возвращает static_cast<flat_multiset&>(this->tree_t::operator=(static_cast<const tree_t&>(x)))
```

<a id="sym-1631637"></a>

## boost::container::flat_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1469 · function

```
flat_multiset & boost::container::flat_multiset::operator =(BOOST_RV_REF (flat_multiset)x)
```

Границы Ctags с фрагментами · строки 1469–1473

```
1473 Возвращает static_cast<flat_multiset&>(this->tree_t::operator=(BOOST_MOVE_BASE(tree_t, x)))
```

<a id="sym-1631638"></a>

## boost::container::flat_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1477 · function

```
flat_multiset & boost::container::flat_multiset::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 1477–1482

```
1479 Вызывает this->clear()
1480 Вызывает this->insert(il.begin(), il.end())
1481 Возвращает *this
```

<a id="sym-1631639"></a>

## boost::container::flat_multiset::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1488 · prototype

```
allocator_type boost::container::flat_multiset::get_allocator() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::get_allocator()
```

<a id="sym-1631640"></a>

## boost::container::flat_multiset::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1491 · prototype

```
stored_allocator_type & boost::container::flat_multiset::get_stored_allocator()
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::get_stored_allocator()
```

<a id="sym-1631641"></a>

## boost::container::flat_multiset::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1494 · prototype

```
const stored_allocator_type & boost::container::flat_multiset::get_stored_allocator() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::get_stored_allocator() const
```

<a id="sym-1631642"></a>

## boost::container::flat_multiset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1497 · prototype

```
iterator boost::container::flat_multiset::begin()
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::begin()
```

<a id="sym-1631643"></a>

## boost::container::flat_multiset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1500 · prototype

```
const_iterator boost::container::flat_multiset::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::begin() const
```

<a id="sym-1631644"></a>

## boost::container::flat_multiset::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1503 · prototype

```
const_iterator boost::container::flat_multiset::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::cbegin() const
```

<a id="sym-1631645"></a>

## boost::container::flat_multiset::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1506 · prototype

```
iterator boost::container::flat_multiset::end()
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::end()
```

<a id="sym-1631646"></a>

## boost::container::flat_multiset::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1509 · prototype

```
const_iterator boost::container::flat_multiset::end() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::end() const
```

<a id="sym-1631647"></a>

## boost::container::flat_multiset::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1512 · prototype

```
const_iterator boost::container::flat_multiset::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::cend() const
```

<a id="sym-1631648"></a>

## boost::container::flat_multiset::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1515 · prototype

```
reverse_iterator boost::container::flat_multiset::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::rbegin()
```

<a id="sym-1631649"></a>

## boost::container::flat_multiset::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1518 · prototype

```
const_reverse_iterator boost::container::flat_multiset::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::rbegin() const
```

<a id="sym-1631650"></a>

## boost::container::flat_multiset::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1521 · prototype

```
const_reverse_iterator boost::container::flat_multiset::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::crbegin() const
```

<a id="sym-1631651"></a>

## boost::container::flat_multiset::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1524 · prototype

```
reverse_iterator boost::container::flat_multiset::rend()
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::rend()
```

<a id="sym-1631652"></a>

## boost::container::flat_multiset::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1527 · prototype

```
const_reverse_iterator boost::container::flat_multiset::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::rend() const
```

<a id="sym-1631653"></a>

## boost::container::flat_multiset::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1530 · prototype

```
const_reverse_iterator boost::container::flat_multiset::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::crend() const
```

<a id="sym-1631654"></a>

## boost::container::flat_multiset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1533 · prototype

```
bool boost::container::flat_multiset::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::empty() const
```

<a id="sym-1631655"></a>

## boost::container::flat_multiset::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1536 · prototype

```
size_type boost::container::flat_multiset::size() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::size() const
```

<a id="sym-1631656"></a>

## boost::container::flat_multiset::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1539 · prototype

```
size_type boost::container::flat_multiset::max_size() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::max_size() const
```

<a id="sym-1631657"></a>

## boost::container::flat_multiset::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1542 · prototype

```
size_type boost::container::flat_multiset::capacity() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::capacity() const
```

<a id="sym-1631658"></a>

## boost::container::flat_multiset::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1545 · prototype

```
void boost::container::flat_multiset::reserve(size_type cnt)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::reserve(size_type)
```

<a id="sym-1631659"></a>

## boost::container::flat_multiset::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1548 · prototype

```
void boost::container::flat_multiset::shrink_to_fit()
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::shrink_to_fit()
```

<a id="sym-1631660"></a>

## boost::container::flat_multiset::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1569 · function

```
iterator boost::container::flat_multiset::emplace(BOOST_FWD_REF (Args)...args)
```

AST · строки 1569–1570

```
1570 Возвращает this->tree_t::emplace_equal(boost::forward<Args>(args)...)
```

<a id="sym-1631661"></a>

## boost::container::flat_multiset::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1584 · function

```
iterator boost::container::flat_multiset::emplace_hint(const_iterator p,BOOST_FWD_REF (Args)...args)
```

AST · строки 1584–1585

```
1585 Возвращает this->tree_t::emplace_hint_equal(p, boost::forward<Args>(args)...)
```

<a id="sym-1631662"></a>

## boost::container::flat_multiset::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1598 · prototype

```
boost::container::flat_multiset::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_FLAT_MULTISET_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1631663"></a>

## boost::container::flat_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1620 · prototype

```
iterator boost::container::flat_multiset::insert(value_type && x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a new value_type move constructed from x
!   and returns the iterator pointing to the newly inserted element.
!
! <b>Complexity</b>: Logarithmic search time plus linear insertion
!   to the elements with bigger keys than x.
!
! <b>Note</b>: If an element is inserted it might invalidate elements.
```

<a id="sym-1631664"></a>

## boost::container::flat_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1636 · prototype

```
iterator boost::container::flat_multiset::insert(const_iterator p,const value_type & x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a copy of x in the container.
!   p is a hint pointing to where the insert should start to search.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent
!   to the key of x.
!
! <b>Complexity</b>: Logarithmic search time (constant if x is inserted
!   right before p) plus insertion linear to the elements with bigger keys than x.
!
! <b>Note</b>: If an element is inserted it might invalidate elements.
```

<a id="sym-1631665"></a>

## boost::container::flat_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1648 · prototype

```
iterator boost::container::flat_multiset::insert(const_iterator p,value_type && x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a new value move constructed  from x in the container.
!   p is a hint pointing to where the insert should start to search.
!
! <b>Returns</b>: An iterator pointing to the element with key equivalent
!   to the key of x.
!
! <b>Complexity</b>: Logarithmic search time (constant if x is inserted
!   right before p) plus insertion linear to the elements with bigger keys than x.
!
! <b>Note</b>: If an element is inserted it might invalidate elements.
```

<a id="sym-1631666"></a>

## boost::container::flat_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1661 · function

```
BOOST_MOVE_CONVERSION_AWARE_CATCH_1ARG (insert,value_type,iterator,this->tree_t::insert_equal,const_iterator,const_iterator)void boost::container::flat_multiset::insert(InputIterator first,InputIterator last)
```

Передаёт управление this->tree_t::insert_equal с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1661–1662

```
1662 Вызывает this->tree_t::insert_equal(first, last)
```

<a id="sym-1631667"></a>

## boost::container::flat_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1674 · function

```
void boost::container::flat_multiset::insert(ordered_range_t,InputIterator first,InputIterator last)
```

Передаёт управление this->tree_t::insert_equal с аргументами ordered_range, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1674–1675

```
1675 Вызывает this->tree_t::insert_equal(ordered_range, first, last)
```

<a id="sym-1631668"></a>

## boost::container::flat_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1683 · function

```
void boost::container::flat_multiset::insert(std::initializer_list<value_type> il)
```

AST · строки 1683–1684

```
1684 Вызывает this->tree_t::insert_equal(il.begin(), il.end())
```

<a id="sym-1631669"></a>

## boost::container::flat_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1694 · function

```
void boost::container::flat_multiset::insert(ordered_range_t,std::initializer_list<value_type> il)
```

AST · строки 1694–1695

```
1695 Вызывает this->tree_t::insert_equal(ordered_range, il.begin(), il.end())
```

<a id="sym-1631670"></a>

## boost::container::flat_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1700 · function

```
void boost::container::flat_multiset::merge(flat_multiset<Key,C2,AllocatorOrContainer> & source)
```

AST · строки 1700–1701

```
1701 Вызывает this->tree_t::merge_equal(source.tree())
```

<a id="sym-1631671"></a>

## boost::container::flat_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1705 · function

```
void boost::container::flat_multiset::merge(BOOST_RV_REF_BEG flat_multiset<Key,C2,AllocatorOrContainer> BOOST_RV_REF_END source)
```

AST · строки 1705–1706

```
1706 Возвращает this->merge(static_cast<flat_multiset<Key, C2, AllocatorOrContainer>&>(source))
```

<a id="sym-1631672"></a>

## boost::container::flat_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1710 · function

```
void boost::container::flat_multiset::merge(flat_set<Key,C2,AllocatorOrContainer> & source)
```

AST · строки 1710–1711

```
1711 Вызывает this->tree_t::merge_equal(source.tree())
```

<a id="sym-1631673"></a>

## boost::container::flat_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1715 · function

```
void boost::container::flat_multiset::merge(BOOST_RV_REF_BEG flat_set<Key,C2,AllocatorOrContainer> BOOST_RV_REF_END source)
```

AST · строки 1715–1716

```
1716 Возвращает this->merge(static_cast<flat_set<Key, C2, AllocatorOrContainer>&>(source))
```

<a id="sym-1631674"></a>

## boost::container::flat_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1721 · prototype

```
iterator boost::container::flat_multiset::erase(const_iterator p)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::erase(const_iterator)
```

<a id="sym-1631675"></a>

## boost::container::flat_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1724 · prototype

```
size_type boost::container::flat_multiset::erase(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::erase(const key_type&)
```

<a id="sym-1631676"></a>

## boost::container::flat_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1727 · prototype

```
iterator boost::container::flat_multiset::erase(const_iterator first,const_iterator last)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::erase(const_iterator,const_iterator)
```

<a id="sym-1631677"></a>

## boost::container::flat_multiset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1730 · prototype

```
void boost::container::flat_multiset::swap(flat_multiset & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::swap
```

<a id="sym-1631678"></a>

## boost::container::flat_multiset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1735 · prototype

```
void boost::container::flat_multiset::clear()
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::clear
```

<a id="sym-1631679"></a>

## boost::container::flat_multiset::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1738 · prototype

```
key_compare boost::container::flat_multiset::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::key_comp
```

<a id="sym-1631680"></a>

## boost::container::flat_multiset::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1741 · prototype

```
value_compare boost::container::flat_multiset::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::value_comp
```

<a id="sym-1631681"></a>

## boost::container::flat_multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1744 · prototype

```
iterator boost::container::flat_multiset::find(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::find(const key_type& )
```

<a id="sym-1631682"></a>

## boost::container::flat_multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1747 · prototype

```
const_iterator boost::container::flat_multiset::find(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::find(const key_type& ) const
```

<a id="sym-1631683"></a>

## boost::container::flat_multiset::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1750 · prototype

```
iterator boost::container::flat_multiset::nth(size_type n)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::nth(size_type)
```

<a id="sym-1631684"></a>

## boost::container::flat_multiset::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1753 · prototype

```
const_iterator boost::container::flat_multiset::nth(size_type n) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::nth(size_type) const
```

<a id="sym-1631685"></a>

## boost::container::flat_multiset::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1756 · prototype

```
size_type boost::container::flat_multiset::index_of(iterator p)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::index_of(iterator)
```

<a id="sym-1631686"></a>

## boost::container::flat_multiset::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1759 · prototype

```
size_type boost::container::flat_multiset::index_of(const_iterator p) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::index_of(const_iterator) const
```

<a id="sym-1631687"></a>

## boost::container::flat_multiset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1762 · prototype

```
size_type boost::container::flat_multiset::count(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::count(const key_type& ) const
```

<a id="sym-1631688"></a>

## boost::container::flat_multiset::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1765 · prototype

```
bool boost::container::flat_multiset::contains(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::contains(const key_type& ) const
```

<a id="sym-1631689"></a>

## boost::container::flat_multiset::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1769 · prototype

```
bool boost::container::flat_multiset::contains(const K & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::contains(const K& ) const
```

<a id="sym-1631690"></a>

## boost::container::flat_multiset::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1772 · prototype

```
iterator boost::container::flat_multiset::lower_bound(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::lower_bound(const key_type& )
```

<a id="sym-1631691"></a>

## boost::container::flat_multiset::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1775 · prototype

```
const_iterator boost::container::flat_multiset::lower_bound(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::lower_bound(const key_type& ) const
```

<a id="sym-1631692"></a>

## boost::container::flat_multiset::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1778 · prototype

```
iterator boost::container::flat_multiset::upper_bound(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::upper_bound(const key_type& )
```

<a id="sym-1631693"></a>

## boost::container::flat_multiset::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1781 · prototype

```
const_iterator boost::container::flat_multiset::upper_bound(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::upper_bound(const key_type& ) const
```

<a id="sym-1631694"></a>

## boost::container::flat_multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1784 · prototype

```
std::pair<const_iterator,const_iterator> boost::container::flat_multiset::equal_range(const key_type & x) const
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::equal_range(const key_type& ) const
```

<a id="sym-1631695"></a>

## boost::container::flat_multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1787 · prototype

```
std::pair<iterator,iterator> boost::container::flat_multiset::equal_range(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::flat_set::equal_range(const key_type& )
```

<a id="sym-1631696"></a>

## boost::container::flat_multiset::extract_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1833 · prototype

```
sequence_type boost::container::flat_multiset::extract_sequence()
```

Комментарий исходника

```
! <b>Effects</b>: Extracts the internal sequence container.
!
! <b>Complexity</b>: Same as the move constructor of sequence_type, usually constant.
!
! <b>Postcondition</b>: this->empty()
!
! <b>Throws</b>: If secuence_type's move constructor throws
```

<a id="sym-1631697"></a>

## boost::container::flat_multiset::adopt_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1843 · function

```
void boost::container::flat_multiset::adopt_sequence(BOOST_RV_REF (sequence_type)seq)
```

AST · строки 1843–1844

```
1844 Вызывает this->tree_t::adopt_sequence_equal(boost::move(seq))
```

<a id="sym-1631698"></a>

## boost::container::flat_multiset::adopt_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1854 · function

```
void boost::container::flat_multiset::adopt_sequence(ordered_range_t,BOOST_RV_REF (sequence_type)seq)
```

Границы Ctags · строки 1854–1855

```
1855 Вызывает this->tree_t::adopt_sequence_equal(ordered_range_t(), boost::move(seq))
```

<a id="sym-1631699"></a>

## boost::container::flat_multiset::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1862 · function

```
const sequence_type & boost::container::flat_multiset::sequence() const
```

Возвращает результат this->get_sequence_cref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1862–1863

```
1863 Возвращает this->get_sequence_cref()
```

<a id="sym-1631700"></a>

## boost::container::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1869 · prototype

```
boost::container::flat_multiset(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631701"></a>

## boost::container::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1874 · prototype

```
boost::container::flat_multiset(InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631702"></a>

## boost::container::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1891 · prototype

```
boost::container::flat_multiset(InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631703"></a>

## boost::container::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1897 · prototype

```
boost::container::flat_multiset(ordered_range_t,InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631704"></a>

## boost::container::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1901 · prototype

```
boost::container::flat_multiset(ordered_range_t,InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631705"></a>

## boost::container::flat_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/flat_set.hpp, строка 1918 · prototype

```
boost::container::flat_multiset(ordered_range_t,InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631706"></a>

## boost::container::list::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 176 · function

```
list () boost::container::list::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<ValueAllocator>::value)
```

AST · строки 176–178

```
177 Инициализирует — : AllocHolder()
178 Пустое тело функции.
```

<a id="sym-1631707"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 185 · function

```
boost::container::list::list(const allocator_type & a)
```

AST · строки 185–187

```
186 Инициализирует — : AllocHolder(a)
187 Пустое тело функции.
```

<a id="sym-1631708"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 196 · function

```
boost::container::list::list(size_type n)
```

AST · строки 196–198

```
197 Инициализирует — : AllocHolder(ValueAllocator())
198 Вызывает this->resize(n)
```

<a id="sym-1631709"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 207 · function

```
boost::container::list::list(size_type n,const allocator_type & a)
```

AST · строки 207–209

```
208 Инициализирует — : AllocHolder(a)
209 Вызывает this->resize(n)
```

<a id="sym-1631710"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 218 · function

```
boost::container::list::list(size_type n,const T & value,const ValueAllocator & a=ValueAllocator ())
```

AST · строки 218–220

```
219 Инициализирует — : AllocHolder(a)
220 Вызывает this->insert(this->cbegin(), n, value)
```

<a id="sym-1631711"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 229 · function

```
boost::container::list::list(const list & x)
```

AST · строки 229–231

```
230 Инициализирует — : AllocHolder(x)
231 Вызывает this->insert(this->cbegin(), x.begin(), x.end())
```

<a id="sym-1631712"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 238 · function

```
boost::container::list::list(BOOST_RV_REF (list)x)
```

Границы Ctags · строки 238–240

```
240 Пустое тело функции.
```

<a id="sym-1631713"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 249 · function

```
boost::container::list::list(const list & x,const allocator_type & a)
```

AST · строки 249–251

```
250 Инициализирует — : AllocHolder(a)
251 Вызывает this->insert(this->cbegin(), x.begin(), x.end())
```

<a id="sym-1631714"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 259 · function

```
boost::container::list::list(BOOST_RV_REF (list)x,const allocator_type & a)
```

Границы Ctags · строки 259–268

```
262 Если (this->node_alloc() == x.node_alloc())
263   Вызывает this->icont().swap(x.icont())
265 Иначе
266   Вызывает this->insert(this->cbegin(), boost::make_move_iterator(x.begin()), boost::make_move_iterator(x.end()))
```

<a id="sym-1631715"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 278 · function

```
boost::container::list::list(InpIt first,InpIt last,const ValueAllocator & a=ValueAllocator ())
```

AST · строки 278–280

```
279 Инициализирует — : AllocHolder(a)
280 Вызывает this->insert(this->cbegin(), first, last)
```

<a id="sym-1631716"></a>

## boost::container::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 292 · function

```
boost::container::list::list(std::initializer_list<value_type> il,const ValueAllocator & a=ValueAllocator ())
```

AST · строки 292–294

```
293 Инициализирует — : AllocHolder(a)
294 Вызывает this->insert(this->cbegin(), il.begin(), il.end())
```

<a id="sym-1631717"></a>

## boost::container::list::~list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 303 · function

```
boost::container::list::~list()
```

AST · строки 303–304

```
304 Пустое тело функции.
```

<a id="sym-1631718"></a>

## boost::container::list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 314 · function

```
list & boost::container::list::operator =(BOOST_COPY_ASSIGN_REF (list)x)
```

Границы Ctags · строки 314–328

```
316 Если (BOOST_LIKELY(this != &x))
317   Объявляет — NodeAlloc &this_alloc = this->node_alloc();
318   Объявляет — const NodeAlloc &x_alloc = x.node_alloc();
319   Объявляет — dtl::bool_<allocator_traits_type:: propagate_on_container_copy_assignment::value> flag;
321   Если (flag && this_alloc != x_alloc)
322     Вызывает this->clear()
324   Вызывает this->AllocHolder::copy_assign_alloc(x)
325   Вызывает this->assign(x.begin(), x.end())
327 Возвращает *this
```

<a id="sym-1631719"></a>

## boost::container::list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 341 · function

```
list & boost::container::list::operator =(BOOST_RV_REF (list)x)
```

Границы Ctags · строки 341–355

```
345 Если (BOOST_LIKELY(this != &x))
348   Объявляет — const bool can_steal_resources_alloc = allocator_traits_type::propagate_on_container_move_assignment::value || allocator_traits_type::is_always_equal::value;
351   Объявляет — dtl::bool_<can_steal_resources_alloc> flag;
352   Вызывает this->priv_move_assign(boost::move(x), flag)
354 Возвращает *this
```

<a id="sym-1631720"></a>

## boost::container::list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 366 · function

```
list & boost::container::list::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 366–370

```
368 Вызывает this->assign(il.begin(), il.end())
369 Возвращает *this
```

<a id="sym-1631721"></a>

## boost::container::list::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 378 · function

```
void boost::container::list::assign(size_type n,const T & val)
```

AST · строки 378–382

```
380 Операция — typedef constant_iterator<value_type> cvalue_iterator;
381 Возвращает this->assign(cvalue_iterator(val, n), cvalue_iterator())
```

<a id="sym-1631722"></a>

## boost::container::list::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 391 · function

```
void boost::container::list::assign(InpIt first,InpIt last,typename dtl::disable_if_convertible<InpIt,size_type>::type * =0)
```

Границы Ctags · строки 391–406

```
397 Объявляет — iterator first1 = this->begin();
398 Объявляет — const iterator last1 = this->end();
399 Цикл — for ( ; first1 != last1 && first != last; ++first1, ++first)
400   Записывает в *first1 значение *first
401 Если (first == last)
402   Вызывает this->erase(first1, last1)
403 Иначе
404   Вызывает this->insert(last1, first, last)
```

<a id="sym-1631723"></a>

## boost::container::list::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 415 · function

```
void boost::container::list::assign(std::initializer_list<value_type> il)
```

AST · строки 415–416

```
416 Вызывает this->assign(il.begin(), il.end())
```

<a id="sym-1631724"></a>

## boost::container::list::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 425 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::list::get_allocator() const
```

Границы Ctags · строки 425–426

```
426 Возвращает allocator_type(this->node_alloc())
```

<a id="sym-1631725"></a>

## boost::container::list::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 436 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD stored_allocator_type & boost::container::list::get_stored_allocator()
```

Возвращает результат this->node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 436–437

```
437 Возвращает this->node_alloc()
```

<a id="sym-1631726"></a>

## boost::container::list::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 447 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const stored_allocator_type & boost::container::list::get_stored_allocator() const
```

Возвращает результат this->node_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 447–448

```
448 Возвращает this->node_alloc()
```

<a id="sym-1631727"></a>

## boost::container::list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 462 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::list::begin()
```

Границы Ctags · строки 462–463

```
463 Возвращает iterator(this->icont().begin())
```

<a id="sym-1631728"></a>

## boost::container::list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 471 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::list::begin() const
```

Возвращает результат this->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 471–472

```
472 Возвращает this->cbegin()
```

<a id="sym-1631729"></a>

## boost::container::list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 480 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::list::end()
```

Границы Ctags · строки 480–481

```
481 Возвращает iterator(this->icont().end())
```

<a id="sym-1631730"></a>

## boost::container::list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 489 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::list::end() const
```

Возвращает результат this->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 489–490

```
490 Возвращает this->cend()
```

<a id="sym-1631731"></a>

## boost::container::list::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 499 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::list::rbegin()
```

Границы Ctags · строки 499–500

```
500 Возвращает reverse_iterator(end())
```

<a id="sym-1631732"></a>

## boost::container::list::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 509 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::list::rbegin() const
```

Возвращает результат this->crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 509–510

```
510 Возвращает this->crbegin()
```

<a id="sym-1631733"></a>

## boost::container::list::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 519 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::list::rend()
```

Границы Ctags · строки 519–520

```
520 Возвращает reverse_iterator(begin())
```

<a id="sym-1631734"></a>

## boost::container::list::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 529 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::list::rend() const
```

Возвращает результат this->crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 529–530

```
530 Возвращает this->crend()
```

<a id="sym-1631735"></a>

## boost::container::list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 538 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::list::cbegin() const
```

Границы Ctags · строки 538–539

```
539 Возвращает const_iterator(this->non_const_icont().begin())
```

<a id="sym-1631736"></a>

## boost::container::list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 547 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::list::cend() const
```

Границы Ctags · строки 547–548

```
548 Возвращает const_iterator(this->non_const_icont().end())
```

<a id="sym-1631737"></a>

## boost::container::list::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 557 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::list::crbegin() const
```

Границы Ctags · строки 557–558

```
558 Возвращает const_reverse_iterator(this->cend())
```

<a id="sym-1631738"></a>

## boost::container::list::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 567 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::list::crend() const
```

Границы Ctags · строки 567–568

```
568 Возвращает const_reverse_iterator(this->cbegin())
```

<a id="sym-1631739"></a>

## boost::container::list::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 582 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::list::empty() const
```

Границы Ctags · строки 582–583

```
583 Возвращает !this->size()
```

<a id="sym-1631740"></a>

## boost::container::list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 591 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::list::size() const
```

Границы Ctags · строки 591–592

```
592 Возвращает this->icont().size()
```

<a id="sym-1631741"></a>

## boost::container::list::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 600 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::list::max_size() const
```

Возвращает результат AllocHolder::max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 600–601

```
601 Возвращает AllocHolder::max_size()
```

<a id="sym-1631742"></a>

## boost::container::list::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 609 · function

```
void boost::container::list::resize(size_type new_size)
```

AST · строки 609–615

```
611 Если (!priv_try_shrink(new_size))
612   Операция — typedef value_init_construct_iterator<value_type> value_init_iterator;
613   Вызывает this->insert(this->cend(), value_init_iterator(new_size - this->size()), value_init_iterator())
```

<a id="sym-1631743"></a>

## boost::container::list::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 623 · function

```
void boost::container::list::resize(size_type new_size,const T & x)
```

AST · строки 623–628

```
625 Если (!priv_try_shrink(new_size))
626   Вызывает this->insert(this->cend(), new_size - this->size(), x)
```

<a id="sym-1631744"></a>

## boost::container::list::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 645 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::list::front()
```

Границы Ctags · строки 645–649

```
647 Вызывает BOOST_ASSERT(!this->empty())
648 Возвращает *this->begin()
```

<a id="sym-1631745"></a>

## boost::container::list::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 660 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::list::front() const
```

Границы Ctags · строки 660–664

```
662 Вызывает BOOST_ASSERT(!this->empty())
663 Возвращает *this->begin()
```

<a id="sym-1631746"></a>

## boost::container::list::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 675 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reference boost::container::list::back()
```

Границы Ctags · строки 675–679

```
677 Вызывает BOOST_ASSERT(!this->empty())
678 Возвращает *(--this->end())
```

<a id="sym-1631747"></a>

## boost::container::list::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 690 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reference boost::container::list::back() const
```

Границы Ctags · строки 690–694

```
692 Вызывает BOOST_ASSERT(!this->empty())
693 Возвращает *(--this->end())
```

<a id="sym-1631748"></a>

## boost::container::list::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 714 · function

```
reference boost::container::list::emplace_back(BOOST_FWD_REF (Args)...args)
```

AST · строки 714–715

```
715 Возвращает *this->emplace(this->cend(), boost::forward<Args>(args)...)
```

<a id="sym-1631749"></a>

## boost::container::list::emplace_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 727 · function

```
reference boost::container::list::emplace_front(BOOST_FWD_REF (Args)...args)
```

AST · строки 727–728

```
728 Возвращает *this->emplace(this->cbegin(), boost::forward<Args>(args)...)
```

<a id="sym-1631750"></a>

## boost::container::list::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 738 · function

```
iterator boost::container::list::emplace(const_iterator position,BOOST_FWD_REF (Args)...args)
```

AST · строки 738–743

```
740 Вызывает BOOST_ASSERT((priv_is_linked)(position))
741 Объявляет — NodePtr pnode(AllocHolder::create_node(boost::forward<Args>(args)...));
742 Возвращает iterator(this->icont().insert(position.get(), *pnode))
```

<a id="sym-1631751"></a>

## boost::container::list::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 764 · prototype

```
boost::container::list::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_LIST_EMPLACE_CODE)
```

[Одноимённые определения макроса](macros.md#macro-108)

<a id="sym-1631752"></a>

## boost::container::list::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 784 · prototype

```
void boost::container::list::push_front(T && x)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs a new element in the beginning of the list
!   and moves the resources of x to this new element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1631753"></a>

## boost::container::list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 796 · prototype

```
void boost::container::list::push_back(const T & x)
```

Комментарий исходника

```
! <b>Effects</b>: Inserts a copy of x at the end of the list.
!
! <b>Throws</b>: If memory allocation throws or
!   T's copy constructor throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1631754"></a>

## boost::container::list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 804 · prototype

```
void boost::container::list::push_back(T && x)
```

Комментарий исходника

```
! <b>Effects</b>: Constructs a new element in the end of the list
!   and moves the resources of x to this new element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1631755"></a>

## boost::container::list::BOOST_MOVE_CONVERSION_AWARE_CATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 806 · prototype

```
boost::container::list::BOOST_MOVE_CONVERSION_AWARE_CATCH(push_back,T,void,priv_push_back)
```

[Одноимённые определения макроса](macros.md#macro-106)

<a id="sym-1631756"></a>

## boost::container::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 830 · prototype

```
iterator boost::container::list::insert(const_iterator p,T && x)
```

Комментарий исходника

```
! <b>Requires</b>: p must be a valid iterator of *this.
!
! <b>Effects</b>: Insert a new element before p with x's resources.
!
! <b>Returns</b>: an iterator to the inserted element.
!
! <b>Throws</b>: If memory allocation throws.
!
! <b>Complexity</b>: Amortized constant time.
```

<a id="sym-1631757"></a>

## boost::container::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 844 · function

```
iterator boost::container::list::insert(const_iterator position,size_type n,const T & x)
```

AST · строки 844–849

```
847 Операция — typedef constant_iterator<value_type> cvalue_iterator;
848 Возвращает this->insert(position, cvalue_iterator(x, n), cvalue_iterator())
```

<a id="sym-1631758"></a>

## boost::container::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 862 · function

```
iterator boost::container::list::insert(const_iterator p,InpIt first,InpIt last,typename dtl::enable_if_c<!dtl::is_convertible<InpIt,size_type>::value && (dtl::is_input_iterator<InpIt>::value||dtl::is_same<alloc_version,version_1>::value)>::type * =0)
```

Границы Ctags · строки 862–884

```
873 Вызывает BOOST_ASSERT((priv_is_linked)(p))
874 Объявляет — const typename Icont::iterator ipos(p.get());
875 Объявляет — iterator ret_it(ipos);
876 Если (first != last)
877   Записывает в ret_it значение iterator(this->icont().insert(ipos, *this->create_node_from_it(first)))
878   Операция — ++first
880 Цикл — for (; first != last; ++first)
881   Вызывает this->icont().insert(ipos, *this->create_node_from_it(first))
883 Возвращает ret_it
```

<a id="sym-1631759"></a>

## boost::container::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 888 · function

```
iterator boost::container::list::insert(const_iterator position,FwdIt first,FwdIt last,typename dtl::enable_if_c<!dtl::is_convertible<FwdIt,size_type>::value &&!(dtl::is_input_iterator<FwdIt>::value||dtl::is_same<alloc_version,version_1>::value)>::type * =0)
```

AST · строки 888–904

```
897 Вызывает BOOST_ASSERT((priv_is_linked)(position))
899 Объявляет — insertion_functor func(this->icont(), position.get());
900 Объявляет — iterator before_p(position.get());
901 Операция — --before_p
902 Вызывает this->allocate_many_and_construct(first, boost::container::iterator_udistance(first, last), func)
903 Возвращает ++before_p
```

<a id="sym-1631760"></a>

## boost::container::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 918 · function

```
iterator boost::container::list::insert(const_iterator p,std::initializer_list<value_type> il)
```

AST · строки 918–922

```
921 Возвращает insert(p, il.begin(), il.end())
```

<a id="sym-1631761"></a>

## boost::container::list::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 930 · function

```
void boost::container::list::pop_front()
```

Границы Ctags · строки 930–934

```
932 Вызывает BOOST_ASSERT(!this->empty())
933 Вызывает this->erase(this->cbegin())
```

<a id="sym-1631762"></a>

## boost::container::list::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 941 · function

```
void boost::container::list::pop_back()
```

Границы Ctags · строки 941–946

```
943 Вызывает BOOST_ASSERT(!this->empty())
944 Объявляет — const_iterator tmp = this->cend();
945 Вызывает this->erase(--tmp)
```

<a id="sym-1631763"></a>

## boost::container::list::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 955 · function

```
iterator boost::container::list::erase(const_iterator p)
```

Границы Ctags · строки 955–959

```
957 Вызывает BOOST_ASSERT(p != this->cend() && (priv_is_linked)(p))
958 Возвращает iterator(this->icont().erase_and_dispose(p.get(), Destroyer(this->node_alloc())))
```

<a id="sym-1631764"></a>

## boost::container::list::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 968 · function

```
iterator boost::container::list::erase(const_iterator first,const_iterator last)
```

AST · строки 968–973

```
970 Вызывает BOOST_ASSERT(first == last || (first != this->cend() && (priv_is_linked)(first)))
971 Вызывает BOOST_ASSERT(first == last || (priv_is_linked)(last))
972 Возвращает iterator(AllocHolder::erase_range(first.get(), last.get(), alloc_version()))
```

<a id="sym-1631765"></a>

## boost::container::list::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 980 · function

```
void boost::container::list::swap(list & x)
```

Границы Ctags · строки 980–988

```
984 Вызывает BOOST_ASSERT(allocator_traits_type::propagate_on_container_swap::value || allocator_traits_type::is_always_equal::value || this->get_stored_allocator() == x.get_stored_allocator())
987 Вызывает AllocHolder::swap(x)
```

<a id="sym-1631766"></a>

## boost::container::list::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 995 · function

```
void boost::container::list::clear()
```

Границы Ctags · строки 995–996

```
996 Вызывает AllocHolder::clear(alloc_version())
```

<a id="sym-1631767"></a>

## boost::container::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1016 · function

```
void boost::container::list::splice(const_iterator p,list & x)
```

AST · строки 1016–1022

```
1018 Вызывает BOOST_ASSERT((priv_is_linked)(p))
1019 Вызывает BOOST_ASSERT(this != &x)
1020 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1021 Вызывает this->icont().splice(p.get(), x.icont())
```

<a id="sym-1631768"></a>

## boost::container::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1036 · function

```
void boost::container::list::splice(const_iterator p,BOOST_RV_REF (list)x)
```

AST · строки 1036–1040

```
1039 Вызывает this->splice(p, static_cast<list&>(x))
```

<a id="sym-1631769"></a>

## boost::container::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1056 · function

```
void boost::container::list::splice(const_iterator p,list & x,const_iterator i)
```

AST · строки 1056–1061

```
1058 Вызывает BOOST_ASSERT((priv_is_linked)(p))
1059 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1060 Вызывает this->icont().splice(p.get(), x.icont(), i.get())
```

<a id="sym-1631770"></a>

## boost::container::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1077 · function

```
void boost::container::list::splice(const_iterator p,BOOST_RV_REF (list)x,const_iterator i)
```

AST · строки 1077–1082

```
1079 Вызывает BOOST_ASSERT(this != &x)
1081 Вызывает this->splice(p, static_cast<list&>(x), i)
```

<a id="sym-1631771"></a>

## boost::container::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1097 · function

```
void boost::container::list::splice(const_iterator p,list & x,const_iterator first,const_iterator last)
```

AST · строки 1097–1104

```
1099 Вызывает BOOST_ASSERT((priv_is_linked)(p))
1100 Вызывает BOOST_ASSERT(first == last || (first != x.cend() && x.priv_is_linked(first)))
1101 Вызывает BOOST_ASSERT(first == last || x.priv_is_linked(last))
1102 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1103 Вызывает this->icont().splice(p.get(), x.icont(), first.get(), last.get())
```

<a id="sym-1631772"></a>

## boost::container::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1119 · function

```
void boost::container::list::splice(const_iterator p,BOOST_RV_REF (list)x,const_iterator first,const_iterator last)
```

AST · строки 1119–1124

```
1121 Вызывает BOOST_ASSERT(this != &x)
1123 Вызывает this->splice(p, static_cast<list&>(x), first, last)
```

<a id="sym-1631773"></a>

## boost::container::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1141 · function

```
void boost::container::list::splice(const_iterator p,list & x,const_iterator first,const_iterator last,size_type n)
```

AST · строки 1141–1145

```
1143 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1144 Вызывает this->icont().splice(p.get(), x.icont(), first.get(), last.get(), n)
```

<a id="sym-1631774"></a>

## boost::container::list::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1162 · function

```
void boost::container::list::splice(const_iterator p,BOOST_RV_REF (list)x,const_iterator first,const_iterator last,size_type n)
```

AST · строки 1162–1163

```
1163 Вызывает this->splice(p, static_cast<list&>(x), first, last, n)
```

<a id="sym-1631775"></a>

## boost::container::list::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1173 · function

```
void boost::container::list::remove(const T & value)
```

AST · строки 1173–1174

```
1174 Вызывает this->remove_if(equal_to_value_type(value))
```

<a id="sym-1631776"></a>

## boost::container::list::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1186 · function

```
void boost::container::list::remove_if(Pred pred)
```

AST · строки 1186–1190

```
1188 Операция — typedef value_to_node_compare<Node, Pred> value_to_node_compare_type;
1189 Вызывает this->icont().remove_and_dispose_if(value_to_node_compare_type(pred), Destroyer(this->node_alloc()))
```

<a id="sym-1631777"></a>

## boost::container::list::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1201 · function

```
void boost::container::list::unique()
```

AST · строки 1201–1202

```
1202 Вызывает this->unique(value_equal_t())
```

<a id="sym-1631778"></a>

## boost::container::list::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1214 · function

```
void boost::container::list::unique(BinaryPredicate binary_pred)
```

AST · строки 1214–1218

```
1216 Операция — typedef value_to_node_compare<Node, BinaryPredicate> value_to_node_compare_type;
1217 Вызывает this->icont().unique_and_dispose(value_to_node_compare_type(binary_pred), Destroyer(this->node_alloc()))
```

<a id="sym-1631779"></a>

## boost::container::list::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1231 · function

```
void boost::container::list::merge(list & x)
```

AST · строки 1231–1232

```
1232 Вызывает this->merge(x, value_less_t())
```

<a id="sym-1631780"></a>

## boost::container::list::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1245 · function

```
void boost::container::list::merge(BOOST_RV_REF (list)x)
```

AST · строки 1245–1246

```
1246 Вызывает this->merge(static_cast<list&>(x))
```

<a id="sym-1631781"></a>

## boost::container::list::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1263 · function

```
void boost::container::list::merge(list & x,const StrictWeakOrdering & comp)
```

AST · строки 1263–1268

```
1265 Вызывает BOOST_ASSERT(this->node_alloc() == x.node_alloc())
1266 Операция — typedef value_to_node_compare<Node, StrictWeakOrdering> value_to_node_compare_type;
1267 Вызывает this->icont().merge(x.icont(), value_to_node_compare_type(comp))
```

<a id="sym-1631782"></a>

## boost::container::list::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1285 · function

```
void boost::container::list::merge(BOOST_RV_REF (list)x,StrictWeakOrdering comp)
```

AST · строки 1285–1286

```
1286 Вызывает this->merge(static_cast<list&>(x), comp)
```

<a id="sym-1631783"></a>

## boost::container::list::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1297 · function

```
void boost::container::list::sort()
```

AST · строки 1297–1298

```
1298 Вызывает this->sort(value_less_t())
```

<a id="sym-1631784"></a>

## boost::container::list::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1310 · function

```
void boost::container::list::sort(StrictWeakOrdering comp)
```

AST · строки 1310–1317

```
1313 Если (this->size() < 2)
1314   Завершает вызов без значения
1315 Операция — typedef value_to_node_compare<Node, StrictWeakOrdering> value_to_node_compare_type;
1316 Вызывает this->icont().sort(value_to_node_compare_type(comp))
```

<a id="sym-1631785"></a>

## boost::container::list::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1326 · function

```
void boost::container::list::reverse()
```

Границы Ctags · строки 1326–1327

```
1327 Вызывает this->icont().reverse()
```

<a id="sym-1631786"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1333 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator ==(const list & x,const list & y)
```

AST · строки 1333–1334

```
1334 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1631787"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1340 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator !=(const list & x,const list & y)
```

AST · строки 1340–1341

```
1341 Возвращает !(x == y)
```

<a id="sym-1631788"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1347 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <(const list & x,const list & y)
```

AST · строки 1347–1348

```
1348 Возвращает boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1631789"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1354 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >(const list & x,const list & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1354–1355

```
1355 Возвращает y < x
```

<a id="sym-1631790"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1361 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator <=(const list & x,const list & y)
```

AST · строки 1361–1362

```
1362 Возвращает !(y < x)
```

<a id="sym-1631791"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1368 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::operator >=(const list & x,const list & y)
```

AST · строки 1368–1369

```
1369 Возвращает !(x < y)
```

<a id="sym-1631792"></a>

## boost::container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1374 · function

```
void boost::container::swap(list & x,list & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1374–1376

```
1376 Вызывает x.swap(y)
```

<a id="sym-1631793"></a>

## boost::container::list::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1385 · function

```
void boost::container::list::priv_move_assign(BOOST_RV_REF (list)x,dtl::bool_<true>)
```

AST · строки 1385–1393

```
1388 Вызывает this->clear()
1390 Вызывает this->AllocHolder::move_assign_alloc(x)
1392 Записывает в this->icont() значение boost::move(x.icont())
```

<a id="sym-1631794"></a>

## boost::container::list::priv_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1395 · function

```
void boost::container::list::priv_move_assign(BOOST_RV_REF (list)x,dtl::bool_<false>)
```

AST · строки 1395–1405

```
1399 Если (this->node_alloc() == x.node_alloc())
1400   Вызывает this->priv_move_assign(boost::move(x), dtl::true_())
1402 Иначе
1403   Вызывает this->assign(boost::make_move_iterator(x.begin()), boost::make_move_iterator(x.end()))
```

<a id="sym-1631795"></a>

## boost::container::list::priv_is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1407 · function

```
bool boost::container::list::priv_is_linked(const_iterator const position)
```

AST · строки 1407–1412

```
1409 Объявляет — const_iterator cur(position);
1411 Возвращает (--(++cur)) == position && (++(--cur)) == position
```

<a id="sym-1631796"></a>

## boost::container::list::priv_try_shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1414 · function

```
bool boost::container::list::priv_try_shrink(size_type new_size)
```

AST · строки 1414–1440

```
1416 Объявляет — const size_type len = this->size();
1417 Если (len > new_size)
1418   Объявляет — const const_iterator iend = this->cend();
1419   Объявляет — size_type to_erase = len - new_size;
1420   Объявляет — const_iterator ifirst;
1421   Если (to_erase < len/2u)
1422     Записывает в ifirst значение iend
1423     Цикл с условием — while(to_erase--)
1424       Операция — --ifirst
1427   Иначе
1428     Записывает в ifirst значение this->cbegin()
1429     Объявляет — size_type to_skip = len - to_erase;
1430     Цикл с условием — while(to_skip--)
1431       Операция — ++ifirst
1434   Вызывает this->erase(ifirst, iend)
1435   Возвращает true
1437 Иначе
1438   Возвращает false
```

<a id="sym-1631797"></a>

## boost::container::list::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1442 · function

```
iterator boost::container::list::priv_insert(const_iterator p,const T & x)
```

AST · строки 1442–1447

```
1444 Вызывает BOOST_ASSERT((priv_is_linked)(p))
1445 Объявляет — NodePtr tmp = AllocHolder::create_node(x);
1446 Возвращает iterator(this->icont().insert(p.get(), *tmp))
```

<a id="sym-1631798"></a>

## boost::container::list::priv_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1449 · function

```
iterator boost::container::list::priv_insert(const_iterator p,BOOST_RV_REF (T)x)
```

AST · строки 1449–1454

```
1451 Вызывает BOOST_ASSERT((priv_is_linked)(p))
1452 Объявляет — NodePtr tmp = AllocHolder::create_node(boost::move(x));
1453 Возвращает iterator(this->icont().insert(p.get(), *tmp))
```

<a id="sym-1631799"></a>

## boost::container::list::priv_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1457 · function

```
void boost::container::list::priv_push_back(BOOST_FWD_REF (U)x)
```

AST · строки 1457–1458

```
1458 Вызывает this->icont().push_back(*this->create_node(::boost::forward<U>(x)))
```

<a id="sym-1631800"></a>

## boost::container::list::priv_push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1461 · function

```
void boost::container::list::priv_push_front(BOOST_FWD_REF (U)x)
```

AST · строки 1461–1462

```
1462 Вызывает this->icont().push_front(*this->create_node(::boost::forward<U>(x)))
```

<a id="sym-1631801"></a>

## boost::container::list::insertion_functor::insertion_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1474 · function

```
boost::container::list::insertion_functor::insertion_functor(Icont & icont,typename Icont::const_iterator pos)
```

AST · строки 1474–1476

```
1475 Инициализирует — : icont_(icont), pos_(pos)
1476 Пустое тело функции.
```

<a id="sym-1631802"></a>

## boost::container::list::insertion_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1478 · function

```
void boost::container::list::insertion_functor::operator ()(Node & n)
```

Передаёт управление this->icont_.insert с аргументами pos_, n. Сам вызов записан как отдельная инструкция.

AST · строки 1478–1481

```
1480 Вызывает this->icont_.insert(pos_, n)
```

<a id="sym-1631803"></a>

## boost::container::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1492 · prototype

```
boost::container::list(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631804"></a>

## boost::container::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/list.hpp, строка 1496 · prototype

```
boost::container::list(InputIterator,InputIterator,ValueAllocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631805"></a>

## boost::container::map::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 143 · function

```
map () boost::container::map::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value && dtl::is_nothrow_default_constructible<Compare>::value)
```

AST · строки 143–146

```
145 Инициализирует — : base_t()
146 Пустое тело функции.
```

<a id="sym-1631806"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 152 · function

```
boost::container::map::map(const Compare & comp,const allocator_type & a)
```

AST · строки 152–154

```
153 Инициализирует — : base_t(comp, a)
154 Пустое тело функции.
```

<a id="sym-1631807"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 159 · function

```
boost::container::map::map(const Compare & comp)
```

AST · строки 159–161

```
160 Инициализирует — : base_t(comp)
161 Пустое тело функции.
```

<a id="sym-1631808"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 166 · function

```
boost::container::map::map(const allocator_type & a)
```

AST · строки 166–168

```
167 Инициализирует — : base_t(a)
168 Пустое тело функции.
```

<a id="sym-1631809"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 176 · function

```
boost::container::map::map(InputIterator first,InputIterator last)
```

AST · строки 176–178

```
177 Инициализирует — : base_t(true, first, last)
178 Пустое тело функции.
```

<a id="sym-1631810"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 186 · function

```
boost::container::map::map(InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 186–188

```
187 Инициализирует — : base_t(true, first, last, Compare(), a)
188 Пустое тело функции.
```

<a id="sym-1631811"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 196 · function

```
boost::container::map::map(InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 196–198

```
197 Инициализирует — : base_t(true, first, last, comp)
198 Пустое тело функции.
```

<a id="sym-1631812"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 206 · function

```
boost::container::map::map(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 206–208

```
207 Инициализирует — : base_t(true, first, last, comp, a)
208 Пустое тело функции.
```

<a id="sym-1631813"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 221 · function

```
boost::container::map::map(ordered_unique_range_t,InputIterator first,InputIterator last)
```

AST · строки 221–223

```
222 Инициализирует — : base_t(ordered_range, first, last)
223 Пустое тело функции.
```

<a id="sym-1631814"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 236 · function

```
boost::container::map::map(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 236–238

```
237 Инициализирует — : base_t(ordered_range, first, last, comp)
238 Пустое тело функции.
```

<a id="sym-1631815"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 251 · function

```
boost::container::map::map(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 251–254

```
253 Инициализирует — : base_t(ordered_range, first, last, comp, a)
254 Пустое тело функции.
```

<a id="sym-1631816"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 267 · function

```
boost::container::map::map(ordered_unique_range_t,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 267–269

```
268 Инициализирует — : base_t(ordered_range, first, last, Compare(), a)
269 Пустое тело функции.
```

<a id="sym-1631817"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 278 · function

```
boost::container::map::map(std::initializer_list<value_type> il)
```

AST · строки 278–280

```
279 Инициализирует — : base_t(true, il.begin(), il.end())
280 Пустое тело функции.
```

<a id="sym-1631818"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 287 · function

```
boost::container::map::map(std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 287–289

```
288 Инициализирует — : base_t(true, il.begin(), il.end(), comp)
289 Пустое тело функции.
```

<a id="sym-1631819"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 296 · function

```
boost::container::map::map(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 296–298

```
297 Инициализирует — : base_t(true, il.begin(), il.end(), Compare(), a)
298 Пустое тело функции.
```

<a id="sym-1631820"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 305 · function

```
boost::container::map::map(std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 305–307

```
306 Инициализирует — : base_t(true, il.begin(), il.end(), comp, a)
307 Пустое тело функции.
```

<a id="sym-1631821"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 318 · function

```
boost::container::map::map(ordered_unique_range_t,std::initializer_list<value_type> il)
```

AST · строки 318–320

```
319 Инициализирует — : base_t(ordered_range, il.begin(), il.end())
320 Пустое тело функции.
```

<a id="sym-1631822"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 332 · function

```
boost::container::map::map(ordered_unique_range_t,std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 332–334

```
333 Инициализирует — : base_t(ordered_range, il.begin(), il.end(), comp)
334 Пустое тело функции.
```

<a id="sym-1631823"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 346 · function

```
boost::container::map::map(ordered_unique_range_t,std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 346–349

```
348 Инициализирует — : base_t(ordered_range, il.begin(), il.end(), comp, a)
349 Пустое тело функции.
```

<a id="sym-1631824"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 356 · function

```
boost::container::map::map(const map & x)
```

AST · строки 356–358

```
357 Инициализирует — : base_t(static_cast<const base_t&>(x))
358 Пустое тело функции.
```

<a id="sym-1631825"></a>

## boost::container::map::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 366 · function

```
boost::container::map::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 366–368

```
367 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, x))
368 Пустое тело функции.
```

<a id="sym-1631826"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 373 · function

```
boost::container::map::map(const map & x,const allocator_type & a)
```

AST · строки 373–375

```
374 Инициализирует — : base_t(static_cast<const base_t&>(x), a)
375 Пустое тело функции.
```

<a id="sym-1631827"></a>

## boost::container::map::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 383 · function

```
boost::container::map::map(BOOST_RV_REF (map)x,const allocator_type & a)
```

AST · строки 383–385

```
384 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, x), a)
385 Пустое тело функции.
```

<a id="sym-1631828"></a>

## boost::container::map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 390 · function

```
map & boost::container::map::operator =(BOOST_COPY_ASSIGN_REF (map)x)
```

Границы Ctags с фрагментами · строки 390–391

```
391 Возвращает static_cast<map&>(this->base_t::operator=(static_cast<const base_t&>(x)))
```

<a id="sym-1631829"></a>

## boost::container::map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 401 · function

```
map & boost::container::map::operator =(BOOST_RV_REF (map)x)
```

Границы Ctags с фрагментами · строки 401–405

```
405 Возвращает static_cast<map&>(this->base_t::operator=(BOOST_MOVE_BASE(base_t, x)))
```

<a id="sym-1631830"></a>

## boost::container::map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 410 · function

```
map & boost::container::map::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 410–415

```
412 Вызывает this->clear()
413 Вызывает insert(il.begin(), il.end())
414 Возвращает *this
```

<a id="sym-1631831"></a>

## boost::container::map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 424 · prototype

```
allocator_type boost::container::map::get_allocator() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a copy of the allocator that
!   was passed to the object's constructor.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631832"></a>

## boost::container::map::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 433 · prototype

```
stored_allocator_type & boost::container::map::get_stored_allocator()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reference to the internal allocator.
!
! <b>Throws</b>: Nothing
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1631833"></a>

## boost::container::map::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 442 · prototype

```
const stored_allocator_type & boost::container::map::get_stored_allocator() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reference to the internal allocator.
!
! <b>Throws</b>: Nothing
!
! <b>Complexity</b>: Constant.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1631834"></a>

## boost::container::map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 449 · prototype

```
iterator boost::container::map::begin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631835"></a>

## boost::container::map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 456 · prototype

```
const_iterator boost::container::map::begin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631836"></a>

## boost::container::map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 463 · prototype

```
const_iterator boost::container::map::cbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the first element contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631837"></a>

## boost::container::map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 470 · prototype

```
iterator boost::container::map::end()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631838"></a>

## boost::container::map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 477 · prototype

```
const_iterator boost::container::map::end() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631839"></a>

## boost::container::map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 484 · prototype

```
const_iterator boost::container::map::cend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator to the end of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631840"></a>

## boost::container::map::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 492 · prototype

```
reverse_iterator boost::container::map::rbegin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631841"></a>

## boost::container::map::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 500 · prototype

```
const_reverse_iterator boost::container::map::rbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631842"></a>

## boost::container::map::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 508 · prototype

```
const_reverse_iterator boost::container::map::crbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the beginning
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631843"></a>

## boost::container::map::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 516 · prototype

```
reverse_iterator boost::container::map::rend()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631844"></a>

## boost::container::map::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 524 · prototype

```
const_reverse_iterator boost::container::map::rend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631845"></a>

## boost::container::map::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 532 · prototype

```
const_reverse_iterator boost::container::map::crend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the end
! of the reversed container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631846"></a>

## boost::container::map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 539 · prototype

```
bool boost::container::map::empty() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns true if the container contains no elements.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631847"></a>

## boost::container::map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 546 · prototype

```
size_type boost::container::map::size() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the number of the elements contained in the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631848"></a>

## boost::container::map::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 553 · prototype

```
size_type boost::container::map::max_size() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the largest possible size of the container.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631849"></a>

## boost::container::map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 564 · prototype

```
mapped_type & boost::container::map::operator [](const key_type & k)
```

[Разбор связанной реализации](symbols-1632.md#sym-1631851)

Комментарий исходника

```
! <b>Effects</b>: If there is no key equivalent to x in the map, inserts
! value_type(x, T()) into the map.
!
! <b>Returns</b>: A reference to the mapped_type corresponding to x in *this.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631850"></a>

## boost::container::map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 572 · prototype

```
mapped_type & boost::container::map::operator [](key_type && k)
```

Комментарий исходника

```
! <b>Effects</b>: If there is no key equivalent to x in the map, inserts
! value_type(boost::move(x), T()) into the map (the key is move-constructed)
!
! <b>Returns</b>: A reference to the mapped_type corresponding to x in *this.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631851"></a>

## boost::container::map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 575 · function

```
mapped_type & boost::container::map::operator [](const key_type & k)
```

Возвращает результат this->priv_subscript с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 575–575

```
575 Возвращает this->priv_subscript(k)
```

<a id="sym-1631852"></a>

## boost::container::map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 576 · function

```
mapped_type & boost::container::map::operator [](BOOST_RV_REF (key_type)k)
```

Границы Ctags · строки 576–576

```
576 Возвращает this->priv_subscript(::boost::move(k))
```

<a id="sym-1631853"></a>

## boost::container::map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 594 · function

```
boost::container::map::insert_or_assign(const key_type & k,BOOST_FWD_REF (M)obj)
```

AST · строки 594–595

```
595 Возвращает this->base_t::insert_or_assign(const_iterator(), k, ::boost::forward<M>(obj))
```

<a id="sym-1631854"></a>

## boost::container::map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 610 · function

```
std::pair<iterator,bool> boost::container::map::insert_or_assign(BOOST_RV_REF (key_type)k,BOOST_FWD_REF (M)obj)
```

Границы Ctags · строки 610–611

```
611 Возвращает this->base_t::insert_or_assign(const_iterator(), ::boost::move(k), ::boost::forward<M>(obj))
```

<a id="sym-1631855"></a>

## boost::container::map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 628 · function

```
iterator boost::container::map::insert_or_assign(const_iterator hint,const key_type & k,BOOST_FWD_REF (M)obj)
```

AST · строки 628–629

```
629 Возвращает this->base_t::insert_or_assign(hint, k, ::boost::forward<M>(obj)).first
```

<a id="sym-1631856"></a>

## boost::container::map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 646 · function

```
iterator boost::container::map::insert_or_assign(const_iterator hint,BOOST_RV_REF (key_type)k,BOOST_FWD_REF (M)obj)
```

AST · строки 646–647

```
647 Возвращает this->base_t::insert_or_assign(hint, ::boost::move(k), ::boost::forward<M>(obj)).first
```

<a id="sym-1631857"></a>

## boost::container::map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 652 · function

```
T & boost::container::map::at(const key_type & k)
```

Границы Ctags · строки 652–659

```
654 Объявляет — iterator i = this->find(k);
655 Если (i == this->end())
656   Вызывает throw_out_of_range("map::at key not found")
658 Возвращает i->second
```

<a id="sym-1631858"></a>

## boost::container::map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 664 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const T & boost::container::map::at(const key_type & k) const
```

Границы Ctags · строки 664–671

```
666 Объявляет — const_iterator i = this->find(k);
667 Если (i == this->end())
668   Вызывает throw_out_of_range("map::at key not found")
670 Возвращает i->second
```

<a id="sym-1631859"></a>

## boost::container::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 687 · function

```
std::pair<iterator,bool> boost::container::map::insert(const value_type & x)
```

Возвращает результат this->base_t::insert_unique_convertible с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–688

```
688 Возвращает this->base_t::insert_unique_convertible(x)
```

<a id="sym-1631860"></a>

## boost::container::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 698 · function

```
std::pair<iterator,bool> boost::container::map::insert(BOOST_RV_REF (value_type)x)
```

AST · строки 698–699

```
699 Возвращает this->base_t::insert_unique_convertible(boost::move(x))
```

<a id="sym-1631861"></a>

## boost::container::map::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 710 · function

```
boost::container::map::BOOST_CONTAINER_DOC1ST(std::pair<iterator BOOST_MOVE_I bool>,typename dtl::enable_if_c<dtl::is_convertible<Pair BOOST_MOVE_I value_type>::value||dtl::is_convertible<Pair BOOST_MOVE_I movable_value_type>::value BOOST_MOVE_I std::pair<iterator BOOST_MOVE_I bool>>::type)
```

Границы Ctags · строки 710–717

```
717 Возвращает this->base_t::emplace_unique(boost::forward<Pair>(x))
```

<a id="sym-1631862"></a>

## boost::container::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 719 · function

```
iterator boost::container::map::insert(const_iterator p,const value_type & x)
```

Возвращает результат this->base_t::insert_unique_hint_convertible с аргументами p, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–720

```
720 Возвращает this->base_t::insert_unique_hint_convertible(p, x)
```

<a id="sym-1631863"></a>

## boost::container::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 731 · function

```
iterator boost::container::map::insert(const_iterator p,BOOST_RV_REF (value_type)x)
```

AST · строки 731–732

```
732 Возвращает this->base_t::insert_unique_hint_convertible(p, boost::move(x))
```

<a id="sym-1631864"></a>

## boost::container::map::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 744 · function

```
boost::container::map::BOOST_CONTAINER_DOC1ST(iterator,typename dtl::enable_if_c<dtl::is_convertible<Pair BOOST_MOVE_I value_type>::value||dtl::is_convertible<Pair BOOST_MOVE_I movable_value_type>::value BOOST_MOVE_I iterator>::type)
```

Границы Ctags · строки 744–751

```
751 Возвращает this->base_t::emplace_hint_unique(p, boost::forward<Pair>(x))
```

<a id="sym-1631865"></a>

## boost::container::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 797 · function

```
void boost::container::map::insert(InputIterator first,InputIterator last)
```

Передаёт управление this->base_t::insert_unique_range с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 797–798

```
798 Вызывает this->base_t::insert_unique_range(first, last)
```

<a id="sym-1631866"></a>

## boost::container::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 805 · function

```
void boost::container::map::insert(std::initializer_list<value_type> il)
```

AST · строки 805–806

```
806 Вызывает this->base_t::insert_unique_range(il.begin(), il.end())
```

<a id="sym-1631867"></a>

## boost::container::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 822 · function

```
insert_return_type boost::container::map::insert(BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 822–827

```
824 Объявляет — typename base_t::node_type n(boost::move(nh));
825 Объявляет — typename base_t::insert_return_type base_ret(this->base_t::insert_unique_node(boost::move(n)));
826 Возвращает insert_return_type (base_ret.inserted, base_ret.position, boost::move(base_ret.node))
```

<a id="sym-1631868"></a>

## boost::container::map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 834 · function

```
insert_return_type boost::container::map::insert(const_iterator hint,BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 834–839

```
836 Объявляет — typename base_t::node_type n(boost::move(nh));
837 Объявляет — typename base_t::insert_return_type base_ret(this->base_t::insert_unique_node(hint, boost::move(n)));
838 Возвращает insert_return_type (base_ret.inserted, base_ret.position, boost::move(base_ret.node))
```

<a id="sym-1631869"></a>

## boost::container::map::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 855 · function

```
std::pair<iterator,bool> boost::container::map::emplace(BOOST_FWD_REF (Args)...args)
```

AST · строки 855–856

```
856 Возвращает this->base_t::emplace_unique(boost::forward<Args>(args)...)
```

<a id="sym-1631870"></a>

## boost::container::map::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 869 · function

```
iterator boost::container::map::emplace_hint(const_iterator p,BOOST_FWD_REF (Args)...args)
```

AST · строки 869–870

```
870 Возвращает this->base_t::emplace_hint_unique(p, boost::forward<Args>(args)...)
```

<a id="sym-1631871"></a>

## boost::container::map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 884 · function

```
std::pair<iterator,bool> boost::container::map::try_emplace(const key_type & k,BOOST_FWD_REF (Args)...args)
```

AST · строки 884–885

```
885 Возвращает this->base_t::try_emplace(const_iterator(), k, boost::forward<Args>(args)...)
```

<a id="sym-1631872"></a>

## boost::container::map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 899 · function

```
iterator boost::container::map::try_emplace(const_iterator hint,const key_type & k,BOOST_FWD_REF (Args)...args)
```

AST · строки 899–900

```
900 Возвращает this->base_t::try_emplace(hint, k, boost::forward<Args>(args)...).first
```

<a id="sym-1631873"></a>

## boost::container::map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 914 · function

```
std::pair<iterator,bool> boost::container::map::try_emplace(BOOST_RV_REF (key_type)k,BOOST_FWD_REF (Args)...args)
```

Границы Ctags · строки 914–915

```
915 Возвращает this->base_t::try_emplace(const_iterator(), boost::move(k), boost::forward<Args>(args)...)
```

<a id="sym-1631874"></a>

## boost::container::map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 929 · function

```
iterator boost::container::map::try_emplace(const_iterator hint,BOOST_RV_REF (key_type)k,BOOST_FWD_REF (Args)...args)
```

AST · строки 929–930

```
930 Возвращает this->base_t::try_emplace(hint, boost::move(k), boost::forward<Args>(args)...).first
```

<a id="sym-1631875"></a>

## boost::container::map::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 959 · function

```
boost::container::map::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_MAP_EMPLACE_CODE)
```

Возвращает результат this->base_t::erase_unique с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 959–970

```
970 Возвращает this->base_t::erase_unique(x)
```

<a id="sym-1631876"></a>

## boost::container::map::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 979 · function

```
boost::container::map::BOOST_CONTAINER_DOC1ST(size_type,typename dtl::enable_if_c<dtl::is_transparent<key_compare>::value &&!dtl::is_convertible<K BOOST_MOVE_I iterator>::value &&!dtl::is_convertible<K BOOST_MOVE_I const_iterator>::value BOOST_MOVE_I size_type>::type)
```

Возвращает результат this->base_t::erase_unique с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–987

```
987 Возвращает this->base_t::erase_unique(x)
```

<a id="sym-1631877"></a>

## boost::container::map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 998 · prototype

```
iterator boost::container::map::erase(const_iterator p)
```

Комментарий исходника

```
! <b>Effects</b>: Erases the element pointed to by p.
!
! <b>Returns</b>: Returns an iterator pointing to the element immediately
!   following q prior to the element being erased. If no such element exists,
!   returns end().
!
! <b>Complexity</b>: Amortized constant time
```

<a id="sym-1631878"></a>

## boost::container::map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1005 · prototype

```
iterator boost::container::map::erase(const_iterator first,const_iterator last)
```

Комментарий исходника

```
! <b>Effects</b>: Erases all the elements in the range [first, last).
!
! <b>Returns</b>: Returns last.
!
! <b>Complexity</b>: log(size())+N where N is the distance from first to last.
```

<a id="sym-1631879"></a>

## boost::container::map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1016 · function

```
node_type boost::container::map::extract(const key_type & k)
```

AST · строки 1016–1021

```
1018 Объявляет — typename base_t::node_type base_nh(this->base_t::extract(k));
1019 Объявляет — node_type nh(boost::move(base_nh));
1020 Возвращает BOOST_MOVE_RET(node_type, nh)
```

<a id="sym-1631880"></a>

## boost::container::map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1028 · function

```
node_type boost::container::map::extract(const_iterator position)
```

AST · строки 1028–1033

```
1030 Объявляет — typename base_t::node_type base_nh(this->base_t::extract(position));
1031 Объявляет — node_type nh(boost::move(base_nh));
1032 Возвращает BOOST_MOVE_RET(node_type, nh)
```

<a id="sym-1631881"></a>

## boost::container::map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1050 · function

```
void boost::container::map::merge(map<Key,T,C2,Allocator,Options> & source)
```

AST · строки 1050–1055

```
1052 Операция — typedef dtl::tree <value_type_impl, select_1st_t, C2, Allocator, Options> base2_t;
1054 Вызывает this->merge_unique(static_cast<base2_t&>(source))
```

<a id="sym-1631882"></a>

## boost::container::map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1059 · function

```
void boost::container::map::merge(BOOST_RV_REF_BEG map<Key,T,C2,Allocator,Options> BOOST_RV_REF_END source)
```

AST · строки 1059–1060

```
1060 Возвращает this->merge(static_cast<map<Key, T, C2, Allocator, Options>&>(source))
```

<a id="sym-1631883"></a>

## boost::container::map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1064 · function

```
void boost::container::map::merge(multimap<Key,T,C2,Allocator,Options> & source)
```

AST · строки 1064–1069

```
1066 Операция — typedef dtl::tree <value_type_impl, select_1st_t, C2, Allocator, Options> base2_t;
1068 Вызывает this->base_t::merge_unique(static_cast<base2_t&>(source))
```

<a id="sym-1631884"></a>

## boost::container::map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1073 · function

```
void boost::container::map::merge(BOOST_RV_REF_BEG multimap<Key,T,C2,Allocator,Options> BOOST_RV_REF_END source)
```

AST · строки 1073–1074

```
1074 Возвращает this->merge(static_cast<multimap<Key, T, C2, Allocator, Options>&>(source))
```

<a id="sym-1631885"></a>

## boost::container::map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1082 · prototype

```
void boost::container::map::swap(map & x)
```

Комментарий исходника

```
! <b>Effects</b>: Swaps the contents of *this and x.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631886"></a>

## boost::container::map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1091 · prototype

```
void boost::container::map::clear()
```

Комментарий исходника

```
! <b>Effects</b>: erase(begin(),end()).
!
! <b>Postcondition</b>: size() == 0.
!
! <b>Complexity</b>: linear in size().
```

<a id="sym-1631887"></a>

## boost::container::map::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1097 · prototype

```
key_compare boost::container::map::key_comp() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the comparison object out
!   of which a was constructed.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631888"></a>

## boost::container::map::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1103 · prototype

```
value_compare boost::container::map::value_comp() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns an object of value_compare constructed out
!   of the comparison object.
!
! <b>Complexity</b>: Constant.
```

<a id="sym-1631889"></a>

## boost::container::map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1109 · prototype

```
iterator boost::container::map::find(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631890"></a>

## boost::container::map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1115 · prototype

```
const_iterator boost::container::map::find(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const_iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631891"></a>

## boost::container::map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1125 · prototype

```
iterator boost::container::map::find(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631892"></a>

## boost::container::map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1135 · prototype

```
const_iterator boost::container::map::find(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const_iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631893"></a>

## boost::container::map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1143 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::map::count(const key_type & x) const
```

AST · строки 1143–1144

```
1144 Возвращает static_cast<size_type>(this->find(x) != this->cend())
```

<a id="sym-1631894"></a>

## boost::container::map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1154 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::map::count(const K & x) const
```

AST · строки 1154–1155

```
1155 Возвращает static_cast<size_type>(this->find(x) != this->cend())
```

<a id="sym-1631895"></a>

## boost::container::map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1163 · prototype

```
bool boost::container::map::contains(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: Returns true if there is an element with key
!   equivalent to key in the container, otherwise false.
!
! <b>Complexity</b>: log(size()).
```

<a id="sym-1631896"></a>

## boost::container::map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1173 · prototype

```
bool boost::container::map::contains(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: Returns true if there is an element with key
!   equivalent to key in the container, otherwise false.
!
! <b>Complexity</b>: log(size()).
```

<a id="sym-1631897"></a>

## boost::container::map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1179 · prototype

```
iterator boost::container::map::lower_bound(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to the first element with key not less
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631898"></a>

## boost::container::map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1185 · prototype

```
const_iterator boost::container::map::lower_bound(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to the first element with key not
!   less than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631899"></a>

## boost::container::map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1195 · prototype

```
iterator boost::container::map::lower_bound(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to the first element with key not less
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631900"></a>

## boost::container::map::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1205 · prototype

```
const_iterator boost::container::map::lower_bound(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const iterator pointing to the first element with key not
!   less than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631901"></a>

## boost::container::map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1211 · prototype

```
iterator boost::container::map::upper_bound(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to the first element with key greater
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631902"></a>

## boost::container::map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1217 · prototype

```
const_iterator boost::container::map::upper_bound(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to the first element with key
!   greater than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631903"></a>

## boost::container::map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1227 · prototype

```
iterator boost::container::map::upper_bound(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to the first element with key greater
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631904"></a>

## boost::container::map::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1237 · prototype

```
const_iterator boost::container::map::upper_bound(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const iterator pointing to the first element with key
!   greater than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631905"></a>

## boost::container::map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1242 · prototype

```
std::pair<iterator,iterator> boost::container::map::equal_range(const key_type & x)
```

Комментарий исходника

```
! <b>Effects</b>: Equivalent to std::make_pair(this->lower_bound(k), this->upper_bound(k)).
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631906"></a>

## boost::container::map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1247 · prototype

```
std::pair<const_iterator,const_iterator> boost::container::map::equal_range(const key_type & x) const
```

Комментарий исходника

```
! <b>Effects</b>: Equivalent to std::make_pair(this->lower_bound(k), this->upper_bound(k)).
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631907"></a>

## boost::container::map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1256 · prototype

```
std::pair<iterator,iterator> boost::container::map::equal_range(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Effects</b>: Equivalent to std::make_pair(this->lower_bound(k), this->upper_bound(k)).
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631908"></a>

## boost::container::map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1265 · prototype

```
std::pair<const_iterator,const_iterator> boost::container::map::equal_range(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Effects</b>: Equivalent to std::make_pair(this->lower_bound(k), this->upper_bound(k)).
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631909"></a>

## boost::container::map::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1270 · prototype

```
void boost::container::map::rebalance()
```

Комментарий исходника

```
! <b>Effects</b>: Rebalances the tree. It's a no-op for Red-Black and AVL trees.
!
! <b>Complexity</b>: Linear
```

<a id="sym-1631910"></a>

## boost::container::map::priv_subscript

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1314 · function

```
mapped_type & boost::container::map::priv_subscript(BOOST_FWD_REF (KeyConvertible)k)
```

Границы Ctags · строки 1314–1317

```
1316 Возвращает this->try_emplace(boost::forward<KeyConvertible>(k)).first->second
```

<a id="sym-1631911"></a>

## boost::container::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1324 · prototype

```
boost::container::map(InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631912"></a>

## boost::container::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1329 · prototype

```
boost::container::map(InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631913"></a>

## boost::container::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1347 · prototype

```
boost::container::map(InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631914"></a>

## boost::container::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1354 · prototype

```
boost::container::map(ordered_unique_range_t,InputIterator,InputIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631915"></a>

## boost::container::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1359 · prototype

```
boost::container::map(ordered_unique_range_t,InputIterator,InputIterator,AllocatorOrCompare const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631916"></a>

## boost::container::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1377 · prototype

```
boost::container::map(ordered_unique_range_t,InputIterator,InputIterator,Compare const &,Allocator const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1631917"></a>

## boost::container::multimap::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1490 · function

```
multimap () boost::container::multimap::BOOST_NOEXCEPT_IF(dtl::is_nothrow_default_constructible<allocator_type>::value && dtl::is_nothrow_default_constructible<Compare>::value)
```

AST · строки 1490–1493

```
1492 Инициализирует — : base_t()
1493 Пустое тело функции.
```

<a id="sym-1631918"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1499 · function

```
boost::container::multimap::multimap(const allocator_type & a)
```

AST · строки 1499–1501

```
1500 Инициализирует — : base_t(a)
1501 Пустое тело функции.
```

<a id="sym-1631919"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1506 · function

```
boost::container::multimap::multimap(const Compare & comp)
```

AST · строки 1506–1508

```
1507 Инициализирует — : base_t(comp)
1508 Пустое тело функции.
```

<a id="sym-1631920"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1513 · function

```
boost::container::multimap::multimap(const Compare & comp,const allocator_type & a)
```

AST · строки 1513–1515

```
1514 Инициализирует — : base_t(comp, a)
1515 Пустое тело функции.
```

<a id="sym-1631921"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1523 · function

```
boost::container::multimap::multimap(InputIterator first,InputIterator last)
```

AST · строки 1523–1525

```
1524 Инициализирует — : base_t(false, first, last)
1525 Пустое тело функции.
```

<a id="sym-1631922"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1533 · function

```
boost::container::multimap::multimap(InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 1533–1535

```
1534 Инициализирует — : base_t(false, first, last, Compare(), a)
1535 Пустое тело функции.
```

<a id="sym-1631923"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1543 · function

```
boost::container::multimap::multimap(InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 1543–1545

```
1544 Инициализирует — : base_t(false, first, last, comp)
1545 Пустое тело функции.
```

<a id="sym-1631924"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1553 · function

```
boost::container::multimap::multimap(InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 1553–1556

```
1555 Инициализирует — : base_t(false, first, last, comp, a)
1556 Пустое тело функции.
```

<a id="sym-1631925"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1568 · function

```
boost::container::multimap::multimap(ordered_range_t,InputIterator first,InputIterator last)
```

AST · строки 1568–1570

```
1569 Инициализирует — : base_t(ordered_range, first, last)
1570 Пустое тело функции.
```

<a id="sym-1631926"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1582 · function

```
boost::container::multimap::multimap(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 1582–1584

```
1583 Инициализирует — : base_t(ordered_range, first, last, comp)
1584 Пустое тело функции.
```

<a id="sym-1631927"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1596 · function

```
boost::container::multimap::multimap(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 1596–1599

```
1598 Инициализирует — : base_t(ordered_range, first, last, comp, a)
1599 Пустое тело функции.
```

<a id="sym-1631928"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1611 · function

```
boost::container::multimap::multimap(ordered_range_t,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 1611–1613

```
1612 Инициализирует — : base_t(ordered_range, first, last, Compare(), a)
1613 Пустое тело функции.
```

<a id="sym-1631929"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1621 · function

```
boost::container::multimap::multimap(std::initializer_list<value_type> il)
```

AST · строки 1621–1623

```
1622 Инициализирует — : base_t(false, il.begin(), il.end())
1623 Пустое тело функции.
```

<a id="sym-1631930"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1630 · function

```
boost::container::multimap::multimap(std::initializer_list<value_type> il,const allocator_type & a)
```

AST · строки 1630–1632

```
1631 Инициализирует — : base_t(false, il.begin(), il.end(), Compare(), a)
1632 Пустое тело функции.
```

<a id="sym-1631931"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1639 · function

```
boost::container::multimap::multimap(std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 1639–1641

```
1640 Инициализирует — : base_t(false, il.begin(), il.end(), comp)
1641 Пустое тело функции.
```

<a id="sym-1631932"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1648 · function

```
boost::container::multimap::multimap(std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 1648–1650

```
1649 Инициализирует — : base_t(false, il.begin(), il.end(), comp, a)
1650 Пустое тело функции.
```

<a id="sym-1631933"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1662 · function

```
boost::container::multimap::multimap(ordered_range_t,std::initializer_list<value_type> il)
```

AST · строки 1662–1664

```
1663 Инициализирует — : base_t(ordered_range, il.begin(), il.end())
1664 Пустое тело функции.
```

<a id="sym-1631934"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1675 · function

```
boost::container::multimap::multimap(ordered_range_t,std::initializer_list<value_type> il,const Compare & comp)
```

AST · строки 1675–1677

```
1676 Инициализирует — : base_t(ordered_range, il.begin(), il.end(), comp)
1677 Пустое тело функции.
```

<a id="sym-1631935"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1688 · function

```
boost::container::multimap::multimap(ordered_range_t,std::initializer_list<value_type> il,const Compare & comp,const allocator_type & a)
```

AST · строки 1688–1690

```
1689 Инициализирует — : base_t(ordered_range, il.begin(), il.end(), comp, a)
1690 Пустое тело функции.
```

<a id="sym-1631936"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1697 · function

```
boost::container::multimap::multimap(const multimap & x)
```

AST · строки 1697–1699

```
1698 Инициализирует — : base_t(static_cast<const base_t&>(x))
1699 Пустое тело функции.
```

<a id="sym-1631937"></a>

## boost::container::multimap::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1707 · function

```
boost::container::multimap::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 1707–1709

```
1708 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, x))
1709 Пустое тело функции.
```

<a id="sym-1631938"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1714 · function

```
boost::container::multimap::multimap(const multimap & x,const allocator_type & a)
```

AST · строки 1714–1716

```
1715 Инициализирует — : base_t(static_cast<const base_t&>(x), a)
1716 Пустое тело функции.
```

<a id="sym-1631939"></a>

## boost::container::multimap::multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1723 · function

```
boost::container::multimap::multimap(BOOST_RV_REF (multimap)x,const allocator_type & a)
```

AST · строки 1723–1725

```
1724 Инициализирует — : base_t(BOOST_MOVE_BASE(base_t, x), a)
1725 Пустое тело функции.
```

<a id="sym-1631940"></a>

## boost::container::multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1730 · function

```
multimap & boost::container::multimap::operator =(BOOST_COPY_ASSIGN_REF (multimap)x)
```

Границы Ctags с фрагментами · строки 1730–1731

```
1731 Возвращает static_cast<multimap&>(this->base_t::operator=(static_cast<const base_t&>(x)))
```

<a id="sym-1631941"></a>

## boost::container::multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1736 · function

```
multimap & boost::container::multimap::operator =(BOOST_RV_REF (multimap)x)
```

Границы Ctags с фрагментами · строки 1736–1740

```
1740 Возвращает static_cast<multimap&>(this->base_t::operator=(BOOST_MOVE_BASE(base_t, x)))
```

<a id="sym-1631942"></a>

## boost::container::multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1745 · function

```
multimap & boost::container::multimap::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 1745–1750

```
1747 Вызывает this->clear()
1748 Вызывает insert(il.begin(), il.end())
1749 Возвращает *this
```

<a id="sym-1631943"></a>

## boost::container::multimap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1756 · prototype

```
allocator_type boost::container::multimap::get_allocator() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::get_allocator()
```

<a id="sym-1631944"></a>

## boost::container::multimap::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1759 · prototype

```
stored_allocator_type & boost::container::multimap::get_stored_allocator()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::get_stored_allocator()
```

<a id="sym-1631945"></a>

## boost::container::multimap::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1762 · prototype

```
const stored_allocator_type & boost::container::multimap::get_stored_allocator() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::get_stored_allocator() const
```

<a id="sym-1631946"></a>

## boost::container::multimap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1765 · prototype

```
iterator boost::container::multimap::begin()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::begin()
```

<a id="sym-1631947"></a>

## boost::container::multimap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1768 · prototype

```
const_iterator boost::container::multimap::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::begin() const
```

<a id="sym-1631948"></a>

## boost::container::multimap::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1771 · prototype

```
const_iterator boost::container::multimap::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::cbegin() const
```

<a id="sym-1631949"></a>

## boost::container::multimap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1774 · prototype

```
iterator boost::container::multimap::end()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::end()
```

<a id="sym-1631950"></a>

## boost::container::multimap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1777 · prototype

```
const_iterator boost::container::multimap::end() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::end() const
```

<a id="sym-1631951"></a>

## boost::container::multimap::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1780 · prototype

```
const_iterator boost::container::multimap::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::cend() const
```

<a id="sym-1631952"></a>

## boost::container::multimap::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1783 · prototype

```
reverse_iterator boost::container::multimap::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rbegin()
```

<a id="sym-1631953"></a>

## boost::container::multimap::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1786 · prototype

```
const_reverse_iterator boost::container::multimap::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rbegin() const
```

<a id="sym-1631954"></a>

## boost::container::multimap::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1789 · prototype

```
const_reverse_iterator boost::container::multimap::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::crbegin() const
```

<a id="sym-1631955"></a>

## boost::container::multimap::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1792 · prototype

```
reverse_iterator boost::container::multimap::rend()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rend()
```

<a id="sym-1631956"></a>

## boost::container::multimap::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1795 · prototype

```
const_reverse_iterator boost::container::multimap::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::rend() const
```

<a id="sym-1631957"></a>

## boost::container::multimap::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1798 · prototype

```
const_reverse_iterator boost::container::multimap::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::crend() const
```

<a id="sym-1631958"></a>

## boost::container::multimap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1801 · prototype

```
bool boost::container::multimap::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::empty() const
```

<a id="sym-1631959"></a>

## boost::container::multimap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1804 · prototype

```
size_type boost::container::multimap::size() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::size() const
```

<a id="sym-1631960"></a>

## boost::container::multimap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1807 · prototype

```
size_type boost::container::multimap::max_size() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::max_size() const
```

<a id="sym-1631961"></a>

## boost::container::multimap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1823 · function

```
iterator boost::container::multimap::emplace(BOOST_FWD_REF (Args)...args)
```

AST · строки 1823–1824

```
1824 Возвращает this->base_t::emplace_equal(boost::forward<Args>(args)...)
```

<a id="sym-1631962"></a>

## boost::container::multimap::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1836 · function

```
iterator boost::container::multimap::emplace_hint(const_iterator p,BOOST_FWD_REF (Args)...args)
```

AST · строки 1836–1837

```
1837 Возвращает this->base_t::emplace_hint_equal(p, boost::forward<Args>(args)...)
```

<a id="sym-1631963"></a>

## boost::container::multimap::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1850 · function

```
boost::container::multimap::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_MULTIMAP_EMPLACE_CODE)
```

Возвращает результат this->base_t::insert_equal_convertible с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1850–1860

```
1860 Возвращает this->base_t::insert_equal_convertible(x)
```

<a id="sym-1631964"></a>

## boost::container::multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1866 · function

```
iterator boost::container::multimap::insert(BOOST_RV_REF (value_type)x)
```

AST · строки 1866–1867

```
1867 Возвращает this->base_t::insert_equal_convertible(boost::move(x))
```

<a id="sym-1631965"></a>

## boost::container::multimap::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1874 · function

```
boost::container::multimap::BOOST_CONTAINER_DOC1ST(iterator,typename dtl::enable_if_c<dtl::is_convertible<Pair BOOST_MOVE_I value_type>::value||dtl::is_convertible<Pair BOOST_MOVE_I movable_value_type>::value BOOST_MOVE_I iterator>::type)
```

Границы Ctags · строки 1874–1881

```
1881 Возвращает this->base_t::emplace_equal(boost::forward<Pair>(x))
```

<a id="sym-1631966"></a>

## boost::container::multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1891 · function

```
iterator boost::container::multimap::insert(const_iterator p,const value_type & x)
```

Возвращает результат this->base_t::insert_equal_hint_convertible с аргументами p, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1891–1892

```
1892 Возвращает this->base_t::insert_equal_hint_convertible(p, x)
```

<a id="sym-1631967"></a>

## boost::container::multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1902 · function

```
iterator boost::container::multimap::insert(const_iterator p,BOOST_RV_REF (movable_value_type)x)
```

AST · строки 1902–1903

```
1903 Возвращает this->base_t::insert_equal_hint_convertible(p, boost::move(x))
```

<a id="sym-1631968"></a>

## boost::container::multimap::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1914 · function

```
boost::container::multimap::BOOST_CONTAINER_DOC1ST(iterator,typename dtl::enable_if_c<dtl::is_convertible<Pair BOOST_MOVE_I value_type>::value||dtl::is_convertible<Pair BOOST_MOVE_I movable_value_type>::value BOOST_MOVE_I iterator>::type)
```

Границы Ctags · строки 1914–1921

```
1921 Возвращает this->base_t::emplace_hint_equal(p, boost::forward<Pair>(x))
```

<a id="sym-1631969"></a>

## boost::container::multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1929 · function

```
void boost::container::multimap::insert(InputIterator first,InputIterator last)
```

Передаёт управление this->base_t::insert_equal_range с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1929–1930

```
1930 Вызывает this->base_t::insert_equal_range(first, last)
```

<a id="sym-1631970"></a>

## boost::container::multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1936 · function

```
void boost::container::multimap::insert(std::initializer_list<value_type> il)
```

AST · строки 1936–1937

```
1937 Вызывает this->base_t::insert_equal_range(il.begin(), il.end())
```

<a id="sym-1631971"></a>

## boost::container::multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1948 · function

```
iterator boost::container::multimap::insert(BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 1948–1952

```
1950 Объявляет — typename base_t::node_type n(boost::move(nh));
1951 Возвращает this->base_t::insert_equal_node(boost::move(n))
```

<a id="sym-1631972"></a>

## boost::container::multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1959 · function

```
iterator boost::container::multimap::insert(const_iterator hint,BOOST_RV_REF_BEG_IF_CXX11 node_type BOOST_RV_REF_END_IF_CXX11 nh)
```

AST · строки 1959–1963

```
1961 Объявляет — typename base_t::node_type n(boost::move(nh));
1962 Возвращает this->base_t::insert_equal_node(hint, boost::move(n))
```

<a id="sym-1631973"></a>

## boost::container::multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1968 · prototype

```
iterator boost::container::multimap::erase(const_iterator p)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::erase(const_iterator)
```

<a id="sym-1631974"></a>

## boost::container::multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1971 · prototype

```
size_type boost::container::multimap::erase(const key_type & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::erase(const key_type&)
```

<a id="sym-1631975"></a>

## boost::container::multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1974 · prototype

```
iterator boost::container::multimap::erase(const_iterator first,const_iterator last)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::erase(const_iterator,const_iterator)
```

<a id="sym-1631976"></a>

## boost::container::multimap::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1978 · function

```
node_type boost::container::multimap::extract(const key_type & k)
```

AST · строки 1978–1982

```
1980 Объявляет — typename base_t::node_type base_nh(this->base_t::extract(k));
1981 Возвращает node_type(boost::move(base_nh))
```

<a id="sym-1631977"></a>

## boost::container::multimap::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 1985 · function

```
node_type boost::container::multimap::extract(const_iterator position)
```

AST · строки 1985–1989

```
1987 Объявляет — typename base_t::node_type base_nh(this->base_t::extract(position));
1988 Возвращает node_type (boost::move(base_nh))
```

<a id="sym-1631978"></a>

## boost::container::multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2005 · function

```
void boost::container::multimap::merge(multimap<Key,T,C2,Allocator,Options> & source)
```

AST · строки 2005–2010

```
2007 Операция — typedef dtl::tree <value_type_impl, select_1st_t, C2, Allocator, Options> base2_t;
2009 Вызывает this->base_t::merge_equal(static_cast<base2_t&>(source))
```

<a id="sym-1631979"></a>

## boost::container::multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2014 · function

```
void boost::container::multimap::merge(BOOST_RV_REF_BEG multimap<Key,T,C2,Allocator,Options> BOOST_RV_REF_END source)
```

AST · строки 2014–2015

```
2015 Возвращает this->merge(static_cast<multimap<Key, T, C2, Allocator, Options>&>(source))
```

<a id="sym-1631980"></a>

## boost::container::multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2019 · function

```
void boost::container::multimap::merge(map<Key,T,C2,Allocator,Options> & source)
```

AST · строки 2019–2024

```
2021 Операция — typedef dtl::tree <value_type_impl, select_1st_t, C2, Allocator, Options> base2_t;
2023 Вызывает this->base_t::merge_equal(static_cast<base2_t&>(source))
```

<a id="sym-1631981"></a>

## boost::container::multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2028 · function

```
void boost::container::multimap::merge(BOOST_RV_REF_BEG map<Key,T,C2,Allocator,Options> BOOST_RV_REF_END source)
```

AST · строки 2028–2029

```
2029 Возвращает this->merge(static_cast<map<Key, T, C2, Allocator, Options>&>(source))
```

<a id="sym-1631982"></a>

## boost::container::multimap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2033 · prototype

```
void boost::container::multimap::swap(multiset & x)
```

Комментарий исходника

```
! @copydoc ::boost::container::set::swap
```

<a id="sym-1631983"></a>

## boost::container::multimap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2038 · prototype

```
void boost::container::multimap::clear()
```

Комментарий исходника

```
! @copydoc ::boost::container::set::clear
```

<a id="sym-1631984"></a>

## boost::container::multimap::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2041 · prototype

```
key_compare boost::container::multimap::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::key_comp
```

<a id="sym-1631985"></a>

## boost::container::multimap::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2044 · prototype

```
value_compare boost::container::multimap::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::container::set::value_comp
```

<a id="sym-1631986"></a>

## boost::container::multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2050 · prototype

```
iterator boost::container::multimap::find(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631987"></a>

## boost::container::multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2056 · prototype

```
const_iterator boost::container::multimap::find(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631988"></a>

## boost::container::multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2066 · prototype

```
iterator boost::container::multimap::find(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631989"></a>

## boost::container::multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2076 · prototype

```
const_iterator boost::container::multimap::find(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const_iterator pointing to an element with the key
!   equivalent to x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic.
```

<a id="sym-1631990"></a>

## boost::container::multimap::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2081 · prototype

```
size_type boost::container::multimap::count(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: The number of elements with key equivalent to x.
!
! <b>Complexity</b>: log(size())+count(k)
```

<a id="sym-1631991"></a>

## boost::container::multimap::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2090 · prototype

```
size_type boost::container::multimap::count(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: The number of elements with key equivalent to x.
!
! <b>Complexity</b>: log(size())+count(k)
```

<a id="sym-1631992"></a>

## boost::container::multimap::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2096 · prototype

```
bool boost::container::multimap::contains(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: Returns true if there is an element with key
!   equivalent to key in the container, otherwise false.
!
! <b>Complexity</b>: log(size()).
```

<a id="sym-1631993"></a>

## boost::container::multimap::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2106 · prototype

```
bool boost::container::multimap::contains(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: Returns true if there is an element with key
!   equivalent to key in the container, otherwise false.
!
! <b>Complexity</b>: log(size()).
```

<a id="sym-1631994"></a>

## boost::container::multimap::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2112 · prototype

```
iterator boost::container::multimap::lower_bound(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to the first element with key not less
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631995"></a>

## boost::container::multimap::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2118 · prototype

```
const_iterator boost::container::multimap::lower_bound(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to the first element with key not
!   less than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631996"></a>

## boost::container::multimap::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2128 · prototype

```
iterator boost::container::multimap::lower_bound(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to the first element with key not less
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631997"></a>

## boost::container::multimap::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2138 · prototype

```
const_iterator boost::container::multimap::lower_bound(const K & x) const
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: A const iterator pointing to the first element with key not
!   less than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631998"></a>

## boost::container::multimap::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2144 · prototype

```
iterator boost::container::multimap::upper_bound(const key_type & x)
```

Комментарий исходника

```
! <b>Returns</b>: An iterator pointing to the first element with key greater
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1631999"></a>

## boost::container::multimap::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2150 · prototype

```
const_iterator boost::container::multimap::upper_bound(const key_type & x) const
```

Комментарий исходника

```
! <b>Returns</b>: A const iterator pointing to the first element with key
!   greater than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

<a id="sym-1632000"></a>

## boost::container::multimap::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/map.hpp, строка 2160 · prototype

```
iterator boost::container::multimap::upper_bound(const K & x)
```

Комментарий исходника

```
! <b>Requires</b>: This overload is available only if
! key_compare::is_transparent exists.
!
! <b>Returns</b>: An iterator pointing to the first element with key greater
!   than x, or end() if such an element is not found.
!
! <b>Complexity</b>: Logarithmic
```

