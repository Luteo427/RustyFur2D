# Записи 1675001–1676000

[По модулям](README.md) · [Предыдущий том](symbols-1675.md) · [Следующий том](symbols-1677.md)

<a id="sym-1675001"></a>

## boost::intrusive::list_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 727 · function

```
void boost::intrusive::list_impl::clear()
```

Границы Ctags с фрагментами · строки 727–736

```
729 Вложенное определение — BOOST_IF_CONSTEXPR(safemode_or_autounlink){
732 Операция — else{ node_algorithms::init_header(this->get_root_node())
734 Вызывает this->priv_size_traits().set_size(size_type(0))
```

<a id="sym-1675002"></a>

## boost::intrusive::list_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 750 · function

```
void boost::intrusive::list_impl::clear_and_dispose(Disposer disposer)
```

AST с фрагментами · строки 750–762

```
752 Объявляет — const_iterator it(this->begin()), itend(this->end());
753 Цикл с условием — while(it != itend)
754   Объявляет — node_ptr to_erase(it.pointed_node());
755   Операция — ++it
756   Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
757   Вызывает node_algorithms::init(to_erase)
758   Вызывает disposer(priv_value_traits().to_value_ptr(to_erase))
760 Вызывает node_algorithms::init_header(this->get_root_node())
761 Вызывает this->priv_size_traits().set_size(0)
```

<a id="sym-1675003"></a>

## boost::intrusive::list_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 779 · function

```
void boost::intrusive::list_impl::clone_from(const list_impl & src,Cloner cloner,Disposer disposer)
```

AST · строки 779–789

```
781 Вызывает this->clear_and_dispose(disposer)
782 Объявляет — detail::exception_disposer<list_impl, Disposer> rollback(*this, disposer);
784 Объявляет — const_iterator b(src.begin()), e(src.end());
785 Цикл — for(; b != e; ++b)
786   Вызывает this->push_back(*cloner(*b))
788 Вызывает rollback.release()
```

<a id="sym-1675004"></a>

## boost::intrusive::list_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 806 · function

```
void boost::intrusive::list_impl::clone_from(BOOST_RV_REF (list_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 806–816

```
808 Вызывает this->clear_and_dispose(disposer)
809 Объявляет — detail::exception_disposer<list_impl, Disposer> rollback(*this, disposer);
811 Объявляет — iterator b(src.begin()), e(src.end());
812 Цикл — for(; b != e; ++b)
813   Вызывает this->push_back(*cloner(*b))
815 Вызывает rollback.release()
```

<a id="sym-1675005"></a>

## boost::intrusive::list_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 829 · function

```
iterator boost::intrusive::list_impl::insert(const_iterator p,reference value)
```

AST · строки 829–836

```
831 Объявляет — node_ptr to_insert = this->priv_value_traits().to_node_ptr(value);
832 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::inited(to_insert))
833 Вызывает node_algorithms::link_before(p.pointed_node(), to_insert)
834 Вызывает this->priv_size_traits().increment()
835 Возвращает iterator(to_insert, this->priv_value_traits_ptr())
```

<a id="sym-1675006"></a>

## boost::intrusive::list_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 850 · function

```
void boost::intrusive::list_impl::insert(const_iterator p,Iterator b,Iterator e)
```

AST · строки 850–854

```
852 Цикл — for (; b != e; ++b)
853   Вызывает this->insert(p, *b)
```

<a id="sym-1675007"></a>

## boost::intrusive::list_impl::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 872 · function

```
void boost::intrusive::list_impl::assign(Iterator b,Iterator e)
```

AST · строки 872–876

```
874 Вызывает this->clear()
875 Вызывает this->insert(this->cend(), b, e)
```

<a id="sym-1675008"></a>

## boost::intrusive::list_impl::dispose_and_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 895 · function

```
void boost::intrusive::list_impl::dispose_and_assign(Disposer disposer,Iterator b,Iterator e)
```

AST · строки 895–899

```
897 Вызывает this->clear_and_dispose(disposer)
898 Вызывает this->insert(this->cend(), b, e)
```

<a id="sym-1675009"></a>

## boost::intrusive::list_impl::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 912 · function

```
void boost::intrusive::list_impl::splice(const_iterator p,list_impl & x)
```

AST · строки 912–922

```
914 Если (!x.empty())
915   Вызывает node_algorithms::transfer (p.pointed_node(), x.begin().pointed_node(), x.end().pointed_node())
917   Объявляет — size_traits &thist = this->priv_size_traits();
918   Объявляет — size_traits &xt = x.priv_size_traits();
919   Вызывает thist.increase(xt.get_size())
920   Вызывает xt.set_size(size_type(0))
```

<a id="sym-1675010"></a>

## boost::intrusive::list_impl::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 937 · function

```
void boost::intrusive::list_impl::splice(const_iterator p,list_impl & x,const_iterator new_ele)
```

AST · строки 937–942

```
939 Вызывает node_algorithms::transfer(p.pointed_node(), new_ele.pointed_node())
940 Вызывает x.priv_size_traits().decrement()
941 Вызывает this->priv_size_traits().increment()
```

<a id="sym-1675011"></a>

## boost::intrusive::list_impl::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 957 · function

```
void boost::intrusive::list_impl::splice(const_iterator p,list_impl & x,const_iterator f,const_iterator e)
```

Границы Ctags с фрагментами · строки 957–963

```
959 Вызывает BOOST_IF_CONSTEXPR(constant_time_size) this->splice(p, x, f, e, node_algorithms::distance(f.pointed_node(), e.pointed_node()))
961 Объявляет — else this->splice(p, x, f, e, 1);
```

<a id="sym-1675012"></a>

## boost::intrusive::list_impl::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 978 · function

```
void boost::intrusive::list_impl::splice(const_iterator p,list_impl & x,const_iterator f,const_iterator e,size_type n)
```

AST с фрагментами · строки 978–993

```
980 Если (n)
981   Вложенное определение — BOOST_IF_CONSTEXPR(constant_time_size){
989   Операция — else{ node_algorithms::transfer(p.pointed_node(), f.pointed_node(), e.pointed_node())
```

<a id="sym-1675013"></a>

## boost::intrusive::list_impl::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1006 · function

```
void boost::intrusive::list_impl::sort()
```

AST · строки 1006–1007

```
1007 Вызывает this->sort(value_less<value_type>())
```

<a id="sym-1675014"></a>

## boost::intrusive::list_impl::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1025 · function

```
void boost::intrusive::list_impl::sort(Predicate p)
```

AST · строки 1025–1047

```
1027 Если (node_traits::get_next(this->get_root_node()) != node_traits::get_previous(this->get_root_node()))
1029   Объявляет — list_impl carry(this->priv_value_traits());
1030   Объявляет — detail::array_initializer<list_impl, 64> counter(this->priv_value_traits());
1031   Объявляет — int fill = 0;
1032   Цикл с условием — while(!this->empty())
1033     Вызывает carry.splice(carry.cbegin(), *this, this->cbegin())
1034     Объявляет — int i = 0;
1035     Цикл с условием — while(i < fill && !counter[i].empty())
1036       Вызывает counter[i].merge(carry, p)
1037       Вызывает carry.swap(counter[i++])
1039     Вызывает carry.swap(counter[i])
1040     Если (i == fill)
1041       Операция — ++fill
1043   Цикл — for (int i = 1; i < fill; ++i)
1044     Вызывает counter[i].merge(counter[i-1], p)
1045   Вызывает this->swap(counter[fill-1])
```

<a id="sym-1675015"></a>

## boost::intrusive::list_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1060 · function

```
void boost::intrusive::list_impl::merge(list_impl & x)
```

AST · строки 1060–1061

```
1061 Вызывает this->merge(x, value_less<value_type>())
```

<a id="sym-1675016"></a>

## boost::intrusive::list_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1078 · function

```
void boost::intrusive::list_impl::merge(list_impl & x,Predicate p)
```

AST · строки 1078–1100

```
1080 Объявляет — const_iterator e(this->cend()), ex(x.cend());
1081 Объявляет — const_iterator b(this->cbegin());
1082 Цикл с условием — while(!x.empty())
1083   Объявляет — const_iterator ix(x.cbegin());
1084   Цикл с условием — while (b != e && !p(*ix, *b))
1085     Операция — ++b
1087   Если (b == e)
1089     Вызывает this->splice(e, x)
1090     Выходит из ближайшего цикла или switch — break;
1092   Иначе
1093     Объявляет — size_type n(0);
1094     Тело цикла — do
1095       Операция — ++ix
1095       Операция — ++n
1094     Условие продолжения — (ix != ex && p(*ix, *b))
1097     Вызывает this->splice(b, x, x.begin(), ix, n)
```

<a id="sym-1675017"></a>

## boost::intrusive::list_impl::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1109 · function

```
void boost::intrusive::list_impl::reverse()
```

Границы Ctags · строки 1109–1110

```
1110 Вызывает node_algorithms::reverse(this->get_root_node())
```

<a id="sym-1675018"></a>

## boost::intrusive::list_impl::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1121 · function

```
void boost::intrusive::list_impl::remove(const_reference value)
```

AST · строки 1121–1122

```
1122 Вызывает this->remove_if(detail::equal_to_value<const_reference>(value))
```

<a id="sym-1675019"></a>

## boost::intrusive::list_impl::remove_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1136 · function

```
void boost::intrusive::list_impl::remove_and_dispose(const_reference value,Disposer disposer)
```

AST · строки 1136–1137

```
1137 Вызывает this->remove_and_dispose_if(detail::equal_to_value<const_reference>(value), disposer)
```

<a id="sym-1675020"></a>

## boost::intrusive::list_impl::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1149 · function

```
void boost::intrusive::list_impl::remove_if(Pred pred)
```

AST · строки 1149–1160

```
1151 Объявляет — const node_ptr root_node = this->get_root_node();
1152 Объявляет — typename node_algorithms::stable_partition_info info;
1153 Вызывает node_algorithms::stable_partition (node_traits::get_next(root_node), root_node, detail::key_nodeptr_comp<Pred, value_traits>(pred, &this->priv_value_traits()), info)
1157 Вызывает this->erase( const_iterator(node_traits::get_next(root_node), this->priv_value_traits_ptr()) , const_iterator(info.beg_2st_partition, this->priv_value_traits_ptr()) , info.num_1st_partition)
```

<a id="sym-1675021"></a>

## boost::intrusive::list_impl::remove_and_dispose_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1175 · function

```
void boost::intrusive::list_impl::remove_and_dispose_if(Pred pred,Disposer disposer)
```

AST · строки 1175–1186

```
1177 Объявляет — const node_ptr root_node = this->get_root_node();
1178 Объявляет — typename node_algorithms::stable_partition_info info;
1179 Вызывает node_algorithms::stable_partition (node_traits::get_next(root_node), root_node, detail::key_nodeptr_comp<Pred, value_traits>(pred, &this->priv_value_traits()), info)
1183 Вызывает this->erase_and_dispose( const_iterator(node_traits::get_next(root_node), this->priv_value_traits_ptr()) , const_iterator(info.beg_2st_partition, this->priv_value_traits_ptr()) , disposer)
```

<a id="sym-1675022"></a>

## boost::intrusive::list_impl::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1197 · function

```
void boost::intrusive::list_impl::unique()
```

AST · строки 1197–1198

```
1198 Вызывает this->unique_and_dispose(value_equal<value_type>(), detail::null_disposer())
```

<a id="sym-1675023"></a>

## boost::intrusive::list_impl::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1211 · function

```
void boost::intrusive::list_impl::unique(BinaryPredicate pred)
```

AST · строки 1211–1212

```
1212 Вызывает this->unique_and_dispose(pred, detail::null_disposer())
```

<a id="sym-1675024"></a>

## boost::intrusive::list_impl::unique_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1227 · function

```
void boost::intrusive::list_impl::unique_and_dispose(Disposer disposer)
```

AST · строки 1227–1228

```
1228 Вызывает this->unique_and_dispose(value_equal<value_type>(), disposer)
```

<a id="sym-1675025"></a>

## boost::intrusive::list_impl::unique_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1243 · function

```
void boost::intrusive::list_impl::unique_and_dispose(BinaryPredicate pred,Disposer disposer)
```

AST · строки 1243–1261

```
1245 Объявляет — const_iterator itend(this->cend());
1246 Объявляет — const_iterator cur(this->cbegin());
1248 Если (cur != itend)
1249   Объявляет — const_iterator after(cur);
1250   Операция — ++after
1251   Цикл с условием — while(after != itend)
1252     Если (pred(*cur, *after))
1253       Записывает в after значение this->erase_and_dispose(after, disposer)
1255     Иначе
1256       Записывает в cur значение after
1257       Операция — ++after
```

<a id="sym-1675026"></a>

## boost::intrusive::list_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1274 · function

```
iterator boost::intrusive::list_impl::s_iterator_to(reference value)
```

AST · строки 1274–1279

```
1276 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!stateful_value_traits))
1277 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!node_algorithms::inited(value_traits::to_node_ptr(value)))
1278 Возвращает iterator(value_traits::to_node_ptr(value), const_value_traits_ptr())
```

<a id="sym-1675027"></a>

## boost::intrusive::list_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1292 · function

```
const_iterator boost::intrusive::list_impl::s_iterator_to(const_reference value)
```

AST · строки 1292–1298

```
1294 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!stateful_value_traits))
1295 Объявляет — reference r =*detail::uncast(pointer_traits<const_pointer>::pointer_to(value));
1296 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!node_algorithms::inited(value_traits::to_node_ptr(r)))
1297 Возвращает const_iterator(value_traits::to_node_ptr(r), const_value_traits_ptr())
```

<a id="sym-1675028"></a>

## boost::intrusive::list_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1309 · function

```
iterator boost::intrusive::list_impl::iterator_to(reference value)
```

AST · строки 1309–1313

```
1311 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!node_algorithms::inited(this->priv_value_traits().to_node_ptr(value)))
1312 Возвращает iterator(this->priv_value_traits().to_node_ptr(value), this->priv_value_traits_ptr())
```

<a id="sym-1675029"></a>

## boost::intrusive::list_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1324 · function

```
const_iterator boost::intrusive::list_impl::iterator_to(const_reference value) const
```

AST · строки 1324–1329

```
1326 Объявляет — reference r = *detail::uncast(pointer_traits<const_pointer>::pointer_to(value));
1327 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!node_algorithms::inited(this->priv_value_traits().to_node_ptr(r)))
1328 Возвращает const_iterator(this->priv_value_traits().to_node_ptr(r), this->priv_value_traits_ptr())
```

<a id="sym-1675030"></a>

## boost::intrusive::list_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1337 · function

```
void boost::intrusive::list_impl::check() const
```

AST с фрагментами · строки 1337–1365

```
1339 Объявляет — const_node_ptr header_ptr = get_root_node();
1341 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(node_traits::get_next(header_ptr))
1342 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(node_traits::get_previous(header_ptr))
1344 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT((node_traits::get_next(header_ptr) == header_ptr) == (node_traits::get_previous(header_ptr) == header_ptr))
1346 Если (node_traits::get_next(header_ptr) == header_ptr)
1348   Вызывает BOOST_IF_CONSTEXPR(constant_time_size)
1349   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(this->priv_size_traits().get_size() == 0)
1350   Завершает вызов без значения
1352 Объявляет — size_t node_count = 0;
1352 Операция — (void)node_count
1353 Объявляет — const_node_ptr p = header_ptr;
1354 Цикл с условием — while (true)
1356   Объявляет — const_node_ptr next_p = node_traits::get_next(p);
1357   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(next_p)
1358   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(node_traits::get_previous(next_p) == p)
1359   Записывает в p значение next_p
1360   Если (p == header_ptr)
1360     Выходит из ближайшего цикла или switch — break;
1361   Операция — ++node_count
1363 Вызывает BOOST_IF_CONSTEXPR(constant_time_size)
1364 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(this->priv_size_traits().get_size() == node_count)
```

<a id="sym-1675031"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1367 · function

```
bool boost::intrusive::operator ==(const list_impl & x,const list_impl & y)
```

AST · строки 1367–1373

```
1369 Если (constant_time_size && x.size() != y.size())
1370   Возвращает false
1372 Возвращает ::boost::intrusive::algo_equal(x.cbegin(), x.cend(), y.cbegin(), y.cend())
```

<a id="sym-1675032"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1375 · function

```
bool boost::intrusive::operator !=(const list_impl & x,const list_impl & y)
```

AST · строки 1375–1376

```
1376 Возвращает !(x == y)
```

<a id="sym-1675033"></a>

## boost::intrusive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1378 · function

```
bool boost::intrusive::operator <(const list_impl & x,const list_impl & y)
```

AST · строки 1378–1379

```
1379 Возвращает ::boost::intrusive::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1675034"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1381 · function

```
bool boost::intrusive::operator >(const list_impl & x,const list_impl & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1381–1382

```
1382 Возвращает y < x
```

<a id="sym-1675035"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1384 · function

```
bool boost::intrusive::operator <=(const list_impl & x,const list_impl & y)
```

AST · строки 1384–1385

```
1385 Возвращает !(y < x)
```

<a id="sym-1675036"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1387 · function

```
bool boost::intrusive::operator >=(const list_impl & x,const list_impl & y)
```

AST · строки 1387–1388

```
1388 Возвращает !(x < y)
```

<a id="sym-1675037"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1390 · function

```
void boost::intrusive::swap(list_impl & x,list_impl & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1390–1391

```
1391 Вызывает x.swap(y)
```

<a id="sym-1675038"></a>

## boost::intrusive::list_impl::priv_container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1397 · function

```
BOOST_INTRUSIVE_NO_DANGLING list_impl & boost::intrusive::list_impl::priv_container_from_end_iterator(const const_iterator & end_iterator)
```

Границы Ctags · строки 1397–1408

```
1399 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((has_container_from_iterator))
1400 Объявляет — node_ptr p = end_iterator.pointed_node();
1401 Объявляет — header_holder_type* h = header_holder_type::get_holder(p);
1402 Объявляет — root_plus_size* r = detail::parent_from_member < root_plus_size, header_holder_type>(h, &root_plus_size::m_header);
1404 Объявляет — data_t *d = detail::parent_from_member<data_t, root_plus_size> ( r, &data_t::root_plus_size_);
1406 Объявляет — list_impl *s = detail::parent_from_member<list_impl, data_t>(d, &list_impl::data_);
1407 Возвращает *s
```

<a id="sym-1675039"></a>

## boost::intrusive::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1479 · function

```
boost::intrusive::list::list()
```

AST · строки 1479–1481

```
1480 Инициализирует — : Base()
1481 Пустое тело функции.
```

<a id="sym-1675040"></a>

## boost::intrusive::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1483 · function

```
boost::intrusive::list::list(const value_traits & v_traits)
```

AST · строки 1483–1485

```
1484 Инициализирует — : Base(v_traits)
1485 Пустое тело функции.
```

<a id="sym-1675041"></a>

## boost::intrusive::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1488 · function

```
boost::intrusive::list::list(Iterator b,Iterator e,const value_traits & v_traits=value_traits ())
```

AST · строки 1488–1490

```
1489 Инициализирует — : Base(b, e, v_traits)
1490 Пустое тело функции.
```

<a id="sym-1675042"></a>

## boost::intrusive::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1492 · function

```
boost::intrusive::list::list(BOOST_RV_REF (list)x)
```

AST · строки 1492–1494

```
1493 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
1494 Пустое тело функции.
```

<a id="sym-1675043"></a>

## boost::intrusive::list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1496 · function

```
list & boost::intrusive::list::operator =(BOOST_RV_REF (list)x)
```

Границы Ctags с фрагментами · строки 1496–1497

```
1497 Возвращает static_cast<list &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1675044"></a>

## boost::intrusive::list::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1500 · function

```
void boost::intrusive::list::clone_from(const list & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 1500–1501

```
1501 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1675045"></a>

## boost::intrusive::list::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1504 · function

```
void boost::intrusive::list::clone_from(BOOST_RV_REF (list)src,Cloner cloner,Disposer disposer)
```

AST · строки 1504–1505

```
1505 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1675046"></a>

## boost::intrusive::list::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1508 · function

```
BOOST_INTRUSIVE_NO_DANGLING list & boost::intrusive::list::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 1508–1509

```
1509 Возвращает static_cast<list &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675047"></a>

## boost::intrusive::list::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list.hpp, строка 1512 · function

```
BOOST_INTRUSIVE_NO_DANGLING const list & boost::intrusive::list::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 1512–1513

```
1513 Возвращает static_cast<const list &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675048"></a>

## boost::intrusive::list_base_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 120 · prototype

```
list_base_hook & boost::intrusive::list_base_hook::operator =(const list_base_hook &)
```

Комментарий исходника

```
! <b>Effects</b>: Empty function. The argument is ignored.
!
! <b>Throws</b>: Nothing.
!
! <b>Rationale</b>: Providing an assignment operator
!   makes classes using the hook STL-compliant without forcing the
!   user to do some additional work. \c swap can be used to emulate
!   move-semantics.
```

<a id="sym-1675049"></a>

## boost::intrusive::list_base_hook::~list_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 128 · prototype

```
boost::intrusive::list_base_hook::~list_base_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c normal_link, the destructor does
!   nothing (ie. no code is generated). If link_mode is \c safe_link and the
!   object is stored in an list an assertion is raised. If link_mode is
!   \c auto_unlink and \c is_linked() is true, the node is unlinked.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675050"></a>

## boost::intrusive::list_base_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 142 · prototype

```
void boost::intrusive::list_base_hook::swap_nodes(list_base_hook & other)
```

Комментарий исходника

```
! <b>Effects</b>: Swapping two nodes swaps the position of the elements
!   related to those nodes in one or two containers. That is, if the node
!   this is part of the element e1, the node x is part of the element e2
!   and both elements are included in the containers s1 and s2, then after
!   the swap-operation e1 is in s2 at the position of e2 and e2 is in s1
!   at the position of e1. If one element is not in a container, then
!   after the swap-operation the other element is not in a container.
!   Iterators to e1 and e2 related to those nodes are invalidated.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675051"></a>

## boost::intrusive::list_base_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 151 · prototype

```
bool boost::intrusive::list_base_hook::is_linked() const
```

Комментарий исходника

```
! <b>Precondition</b>: link_mode must be \c safe_link or \c auto_unlink.
!
! <b>Returns</b>: true, if the node belongs to a container, false
!   otherwise. This function can be used to test whether \c list::iterator_to
!   will return a valid iterator.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1675052"></a>

## boost::intrusive::list_base_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 157 · prototype

```
void boost::intrusive::list_base_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675053"></a>

## boost::intrusive::list_member_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 243 · prototype

```
list_member_hook & boost::intrusive::list_member_hook::operator =(const list_member_hook &)
```

Комментарий исходника

```
! <b>Effects</b>: Empty function. The argument is ignored.
!
! <b>Throws</b>: Nothing.
!
! <b>Rationale</b>: Providing an assignment operator
!   makes classes using the hook STL-compliant without forcing the
!   user to do some additional work. \c swap can be used to emulate
!   move-semantics.
```

<a id="sym-1675054"></a>

## boost::intrusive::list_member_hook::~list_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 251 · prototype

```
boost::intrusive::list_member_hook::~list_member_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c normal_link, the destructor does
!   nothing (ie. no code is generated). If link_mode is \c safe_link and the
!   object is stored in an list an assertion is raised. If link_mode is
!   \c auto_unlink and \c is_linked() is true, the node is unlinked.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675055"></a>

## boost::intrusive::list_member_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 265 · prototype

```
void boost::intrusive::list_member_hook::swap_nodes(list_member_hook & other)
```

Комментарий исходника

```
! <b>Effects</b>: Swapping two nodes swaps the position of the elements
!   related to those nodes in one or two containers. That is, if the node
!   this is part of the element e1, the node x is part of the element e2
!   and both elements are included in the containers s1 and s2, then after
!   the swap-operation e1 is in s2 at the position of e2 and e2 is in s1
!   at the position of e1. If one element is not in a container, then
!   after the swap-operation the other element is not in a container.
!   Iterators to e1 and e2 related to those nodes are invalidated.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675056"></a>

## boost::intrusive::list_member_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 274 · prototype

```
bool boost::intrusive::list_member_hook::is_linked() const
```

Комментарий исходника

```
! <b>Precondition</b>: link_mode must be \c safe_link or \c auto_unlink.
!
! <b>Returns</b>: true, if the node belongs to a container, false
!   otherwise. This function can be used to test whether \c list::iterator_to
!   will return a valid iterator.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1675057"></a>

## boost::intrusive::list_member_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/list_hook.hpp, строка 280 · prototype

```
void boost::intrusive::list_member_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675058"></a>

## boost::intrusive::member_value_traits::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/member_value_traits.hpp, строка 60 · function

```
BOOST_INTRUSIVE_FORCEINLINE node_ptr boost::intrusive::member_value_traits::to_node_ptr(reference value)
```

Границы Ctags · строки 60–61

```
61 Возвращает pointer_traits<node_ptr>::pointer_to(value.*PtrToMember)
```

<a id="sym-1675059"></a>

## boost::intrusive::member_value_traits::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/member_value_traits.hpp, строка 63 · function

```
BOOST_INTRUSIVE_FORCEINLINE const_node_ptr boost::intrusive::member_value_traits::to_node_ptr(const_reference value)
```

AST · строки 63–64

```
64 Возвращает pointer_traits<const_node_ptr>::pointer_to(value.*PtrToMember)
```

<a id="sym-1675060"></a>

## boost::intrusive::member_value_traits::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/member_value_traits.hpp, строка 66 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::member_value_traits::to_value_ptr(node_ptr n)
```

Границы Ctags · строки 66–70

```
68 Возвращает pointer_traits<pointer>::pointer_to(*detail::parent_from_member<value_type, node> (boost::movelib::to_raw_pointer(n), PtrToMember))
```

<a id="sym-1675061"></a>

## boost::intrusive::member_value_traits::to_value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/member_value_traits.hpp, строка 72 · function

```
BOOST_INTRUSIVE_FORCEINLINE const_pointer boost::intrusive::member_value_traits::to_value_ptr(const_node_ptr n)
```

AST · строки 72–77

```
74 Возвращает pointer_traits<const_pointer>::pointer_to(*detail::parent_from_member<value_type, node> (boost::movelib::to_raw_pointer(n), PtrToMember))
```

<a id="sym-1675062"></a>

## boost::intrusive::get_parent_from_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/parent_from_member.hpp, строка 33 · function

```
BOOST_INTRUSIVE_FORCEINLINE Parent * boost::intrusive::get_parent_from_member(Member * member,const Member Parent::* ptr_to_member)
```

AST · строки 33–34

```
34 Возвращает ::boost::intrusive::detail::parent_from_member(member, ptr_to_member)
```

<a id="sym-1675063"></a>

## boost::intrusive::get_parent_from_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/parent_from_member.hpp, строка 41 · function

```
BOOST_INTRUSIVE_FORCEINLINE const Parent * boost::intrusive::get_parent_from_member(const Member * member,const Member Parent::* ptr_to_member)
```

AST · строки 41–42

```
42 Возвращает ::boost::intrusive::detail::parent_from_member(member, ptr_to_member)
```

<a id="sym-1675064"></a>

## boost::intrusive::pointer_plus_bits::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_plus_bits.hpp, строка 84 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_plus_bits::get_pointer(pointer n)
```

Границы Ctags · строки 84–85

```
85 Возвращает pointer(uintptr_t(n) & uintptr_t(~Mask))
```

<a id="sym-1675065"></a>

## boost::intrusive::pointer_plus_bits::set_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_plus_bits.hpp, строка 87 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::pointer_plus_bits::set_pointer(pointer & n,pointer p)
```

Границы Ctags · строки 87–91

```
89 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(0 == (uintptr_t(p) & Mask))
90 Записывает в n значение pointer(uintptr_t(p) | (uintptr_t(n) & Mask))
```

<a id="sym-1675066"></a>

## boost::intrusive::pointer_plus_bits::get_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_plus_bits.hpp, строка 93 · function

```
BOOST_INTRUSIVE_FORCEINLINE std::size_t boost::intrusive::pointer_plus_bits::get_bits(pointer n)
```

Границы Ctags · строки 93–94

```
94 Возвращает std::size_t(uintptr_t(n) & Mask)
```

<a id="sym-1675067"></a>

## boost::intrusive::pointer_plus_bits::set_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_plus_bits.hpp, строка 96 · function

```
BOOST_INTRUSIVE_FORCEINLINE void boost::intrusive::pointer_plus_bits::set_bits(pointer & n,std::size_t c)
```

Границы Ctags · строки 96–100

```
98 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(uintptr_t(c) <= Mask)
99 Записывает в n значение pointer(uintptr_t((get_pointer)(n)) | uintptr_t(c))
```

<a id="sym-1675068"></a>

## boost::intrusive::pointer_has_rebind::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_rebind.hpp, строка 36 · function

```
boost::intrusive::pointer_has_rebind::any::any(const V &)
```

AST файла · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1675069"></a>

## boost::intrusive::pointer_has_rebind::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_rebind.hpp, строка 39 · prototype

```
char boost::intrusive::pointer_has_rebind::test(int,typename X::template rebind<U> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675070"></a>

## boost::intrusive::pointer_has_rebind::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_rebind.hpp, строка 42 · prototype

```
int boost::intrusive::pointer_has_rebind::test(any<int>,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675071"></a>

## boost::intrusive::pointer_has_rebind_other::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_rebind.hpp, строка 51 · function

```
boost::intrusive::pointer_has_rebind_other::any::any(const V &)
```

AST файла · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1675072"></a>

## boost::intrusive::pointer_has_rebind_other::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_rebind.hpp, строка 54 · prototype

```
char boost::intrusive::pointer_has_rebind_other::test(int,typename X::template rebind<U>::other *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675073"></a>

## boost::intrusive::pointer_has_rebind_other::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_rebind.hpp, строка 57 · prototype

```
int boost::intrusive::pointer_has_rebind_other::test(any<int>,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675074"></a>

## boost::intrusive::pointer_traits::pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 133 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::pointer_to(reference r)
```

Границы Ctags · строки 133–142

```
137 Объявляет — const bool value = boost::intrusive::detail:: has_member_function_callable_with_pointer_to <Ptr, Ptr (*)(reference)>::value;
140 Объявляет — boost::intrusive::detail::bool_<value> flag;
141 Возвращает pointer_traits::priv_pointer_to(flag, r)
```

<a id="sym-1675075"></a>

## boost::intrusive::pointer_traits::static_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 153 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::static_cast_from(const UPtr & uptr)
```

Границы Ctags · строки 153–163

```
155 Операция — typedef const UPtr &RefArg;
156 Объявляет — const bool value = boost::intrusive::detail:: has_member_function_callable_with_static_cast_from <pointer, pointer(*)(RefArg)>::value || boost::intrusive::detail:: has_member_function_callable_with_static_cast_from <pointer, pointer(*)(UPtr)>::value;
162 Возвращает pointer_traits::priv_static_cast_from(boost::intrusive::detail::bool_<value>(), uptr)
```

<a id="sym-1675076"></a>

## boost::intrusive::pointer_traits::const_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 174 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::const_cast_from(const UPtr & uptr)
```

Границы Ctags · строки 174–184

```
176 Операция — typedef const UPtr &RefArg;
177 Объявляет — const bool value = boost::intrusive::detail:: has_member_function_callable_with_const_cast_from <pointer, pointer(*)(RefArg)>::value || boost::intrusive::detail:: has_member_function_callable_with_const_cast_from <pointer, pointer(*)(UPtr)>::value;
183 Возвращает pointer_traits::priv_const_cast_from(boost::intrusive::detail::bool_<value>(), uptr)
```

<a id="sym-1675077"></a>

## boost::intrusive::pointer_traits::dynamic_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 195 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::dynamic_cast_from(const UPtr & uptr)
```

Границы Ctags · строки 195–205

```
197 Операция — typedef const UPtr &RefArg;
198 Объявляет — const bool value = boost::intrusive::detail:: has_member_function_callable_with_dynamic_cast_from <pointer, pointer(*)(RefArg)>::value || boost::intrusive::detail:: has_member_function_callable_with_dynamic_cast_from <pointer, pointer(*)(UPtr)>::value;
204 Возвращает pointer_traits::priv_dynamic_cast_from(boost::intrusive::detail::bool_<value>(), uptr)
```

<a id="sym-1675078"></a>

## boost::intrusive::pointer_traits::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 211 · function

```
BOOST_INTRUSIVE_FORCEINLINE T * boost::intrusive::pointer_traits::to_raw_pointer(T * p)
```

AST · строки 211–212

```
212 Возвращает p
```

<a id="sym-1675079"></a>

## boost::intrusive::pointer_traits::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 216 · function

```
BOOST_INTRUSIVE_FORCEINLINE typename pointer_traits<Pointer>::element_type * boost::intrusive::pointer_traits::to_raw_pointer(const Pointer & p)
```

AST с фрагментами · строки 216–217

```
217 Возвращает pointer_traits::to_raw_pointer(p.operator->())
```

<a id="sym-1675080"></a>

## boost::intrusive::pointer_traits::priv_pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 220 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::priv_pointer_to(boost::intrusive::detail::true_,reference r)
```

Возвращает результат Ptr::pointer_to с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 220–221

```
221 Возвращает Ptr::pointer_to(r)
```

<a id="sym-1675081"></a>

## boost::intrusive::pointer_traits::priv_pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 223 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::priv_pointer_to(boost::intrusive::detail::false_,reference r)
```

Границы Ctags · строки 223–224

```
224 Возвращает pointer(boost::intrusive::detail::addressof(r))
```

<a id="sym-1675082"></a>

## boost::intrusive::pointer_traits::priv_static_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 228 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::priv_static_cast_from(boost::intrusive::detail::true_,const UPtr & uptr)
```

Возвращает результат Ptr::static_cast_from с аргументами uptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 228–229

```
229 Возвращает Ptr::static_cast_from(uptr)
```

<a id="sym-1675083"></a>

## boost::intrusive::pointer_traits::priv_static_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 232 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::priv_static_cast_from(boost::intrusive::detail::false_,const UPtr & uptr)
```

Границы Ctags · строки 232–233

```
233 Возвращает uptr ? pointer_to(*static_cast<element_type*>(to_raw_pointer(uptr))) : pointer()
```

<a id="sym-1675084"></a>

## boost::intrusive::pointer_traits::priv_const_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 237 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::priv_const_cast_from(boost::intrusive::detail::true_,const UPtr & uptr)
```

Возвращает результат Ptr::const_cast_from с аргументами uptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–238

```
238 Возвращает Ptr::const_cast_from(uptr)
```

<a id="sym-1675085"></a>

## boost::intrusive::pointer_traits::priv_const_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 241 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::priv_const_cast_from(boost::intrusive::detail::false_,const UPtr & uptr)
```

Границы Ctags · строки 241–242

```
242 Возвращает uptr ? pointer_to(const_cast<element_type&>(*uptr)) : pointer()
```

<a id="sym-1675086"></a>

## boost::intrusive::pointer_traits::priv_dynamic_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 246 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::priv_dynamic_cast_from(boost::intrusive::detail::true_,const UPtr & uptr)
```

Возвращает результат Ptr::dynamic_cast_from с аргументами uptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 246–247

```
247 Возвращает Ptr::dynamic_cast_from(uptr)
```

<a id="sym-1675087"></a>

## boost::intrusive::pointer_traits::priv_dynamic_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 250 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::priv_dynamic_cast_from(boost::intrusive::detail::false_,const UPtr & uptr)
```

Границы Ctags · строки 250–251

```
251 Возвращает uptr ? pointer_to(dynamic_cast<element_type&>(*uptr)) : pointer()
```

<a id="sym-1675088"></a>

## boost::intrusive::pointer_traits::pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 299 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::pointer_to(reference r)
```

Возвращает результат boost::intrusive::detail::addressof с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 299–300

```
300 Возвращает boost::intrusive::detail::addressof(r)
```

<a id="sym-1675089"></a>

## boost::intrusive::pointer_traits::static_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 305 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::static_cast_from(U * uptr)
```

Границы Ctags · строки 305–306

```
306 Возвращает static_cast<pointer>(uptr)
```

<a id="sym-1675090"></a>

## boost::intrusive::pointer_traits::const_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 311 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::const_cast_from(U * uptr)
```

Границы Ctags · строки 311–312

```
312 Возвращает const_cast<pointer>(uptr)
```

<a id="sym-1675091"></a>

## boost::intrusive::pointer_traits::dynamic_cast_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/pointer_traits.hpp, строка 317 · function

```
BOOST_INTRUSIVE_FORCEINLINE pointer boost::intrusive::pointer_traits::dynamic_cast_from(U * uptr)
```

Границы Ctags · строки 317–318

```
318 Возвращает dynamic_cast<pointer>(uptr)
```

<a id="sym-1675092"></a>

## boost::intrusive::adldft::priority_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/priority_compare.hpp, строка 34 · function

```
bool boost::intrusive::adldft::priority_order(const T & t,const U & u)
```

Результат определяет оператор < для левого операнда t и правого операнда u.

AST · строки 34–35

```
35 Возвращает t < u
```

<a id="sym-1675093"></a>

## boost::intrusive::priority_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/priority_compare.hpp, строка 49 · function

```
bool boost::intrusive::priority_compare::operator ()(const T & val,const T & val2) const
```

AST · строки 49–53

```
51 Объявляет — using adldft::priority_order;
52 Возвращает priority_order(val, val2)
```

<a id="sym-1675094"></a>

## boost::intrusive::priority_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/priority_compare.hpp, строка 60 · function

```
bool boost::intrusive::priority_compare::operator ()(const T & t,const U & u) const
```

AST · строки 60–64

```
62 Объявляет — using adldft::priority_order;
63 Возвращает priority_order(t, u)
```

<a id="sym-1675095"></a>

## boost::intrusive::rbtree_impl::rbtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 124 · function

```
boost::intrusive::rbtree_impl::rbtree_impl()
```

AST · строки 124–126

```
125 Инициализирует — : tree_type()
126 Пустое тело функции.
```

<a id="sym-1675096"></a>

## boost::intrusive::rbtree_impl::rbtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 129 · function

```
boost::intrusive::rbtree_impl::rbtree_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 129–131

```
130 Инициализирует — : tree_type(cmp, v_traits)
131 Пустое тело функции.
```

<a id="sym-1675097"></a>

## boost::intrusive::rbtree_impl::rbtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 135 · function

```
boost::intrusive::rbtree_impl::rbtree_impl(bool unique,Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 135–139

```
138 Инициализирует — : tree_type(unique, b, e, cmp, v_traits)
139 Пустое тело функции.
```

<a id="sym-1675098"></a>

## boost::intrusive::rbtree_impl::rbtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 142 · function

```
boost::intrusive::rbtree_impl::rbtree_impl(BOOST_RV_REF (rbtree_impl)x)
```

Границы Ctags · строки 142–144

```
144 Пустое тело функции.
```

<a id="sym-1675099"></a>

## boost::intrusive::rbtree_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 147 · function

```
rbtree_impl & boost::intrusive::rbtree_impl::operator =(BOOST_RV_REF (rbtree_impl)x)
```

Границы Ctags · строки 147–148

```
148 Возвращает static_cast<rbtree_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1675100"></a>

## boost::intrusive::rbtree_impl::~rbtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 152 · prototype

```
boost::intrusive::rbtree_impl::~rbtree_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::~bstree()
```

<a id="sym-1675101"></a>

## boost::intrusive::rbtree_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 155 · prototype

```
iterator boost::intrusive::rbtree_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()
```

<a id="sym-1675102"></a>

## boost::intrusive::rbtree_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 158 · prototype

```
const_iterator boost::intrusive::rbtree_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()const
```

<a id="sym-1675103"></a>

## boost::intrusive::rbtree_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 161 · prototype

```
const_iterator boost::intrusive::rbtree_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cbegin()const
```

<a id="sym-1675104"></a>

## boost::intrusive::rbtree_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 164 · prototype

```
iterator boost::intrusive::rbtree_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()
```

<a id="sym-1675105"></a>

## boost::intrusive::rbtree_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 167 · prototype

```
const_iterator boost::intrusive::rbtree_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()const
```

<a id="sym-1675106"></a>

## boost::intrusive::rbtree_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 170 · prototype

```
const_iterator boost::intrusive::rbtree_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cend()const
```

<a id="sym-1675107"></a>

## boost::intrusive::rbtree_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 173 · prototype

```
reverse_iterator boost::intrusive::rbtree_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()
```

<a id="sym-1675108"></a>

## boost::intrusive::rbtree_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 176 · prototype

```
const_reverse_iterator boost::intrusive::rbtree_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()const
```

<a id="sym-1675109"></a>

## boost::intrusive::rbtree_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 179 · prototype

```
const_reverse_iterator boost::intrusive::rbtree_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crbegin()const
```

<a id="sym-1675110"></a>

## boost::intrusive::rbtree_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 182 · prototype

```
reverse_iterator boost::intrusive::rbtree_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()
```

<a id="sym-1675111"></a>

## boost::intrusive::rbtree_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 185 · prototype

```
const_reverse_iterator boost::intrusive::rbtree_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()const
```

<a id="sym-1675112"></a>

## boost::intrusive::rbtree_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 188 · prototype

```
const_reverse_iterator boost::intrusive::rbtree_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crend()const
```

<a id="sym-1675113"></a>

## boost::intrusive::rbtree_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 191 · prototype

```
iterator boost::intrusive::rbtree_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()
```

<a id="sym-1675114"></a>

## boost::intrusive::rbtree_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 194 · prototype

```
const_iterator boost::intrusive::rbtree_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()const
```

<a id="sym-1675115"></a>

## boost::intrusive::rbtree_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 197 · prototype

```
const_iterator boost::intrusive::rbtree_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::croot()const
```

<a id="sym-1675116"></a>

## boost::intrusive::rbtree_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 200 · prototype

```
rbtree_impl & boost::intrusive::rbtree_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(iterator)
```

<a id="sym-1675117"></a>

## boost::intrusive::rbtree_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 203 · prototype

```
const rbtree_impl & boost::intrusive::rbtree_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(const_iterator)
```

<a id="sym-1675118"></a>

## boost::intrusive::rbtree_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 206 · prototype

```
rbtree_impl & boost::intrusive::rbtree_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(iterator)
```

<a id="sym-1675119"></a>

## boost::intrusive::rbtree_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 209 · prototype

```
const rbtree_impl & boost::intrusive::rbtree_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(const_iterator)
```

<a id="sym-1675120"></a>

## boost::intrusive::rbtree_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 212 · prototype

```
key_compare boost::intrusive::rbtree_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::key_comp()const
```

<a id="sym-1675121"></a>

## boost::intrusive::rbtree_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 215 · prototype

```
value_compare boost::intrusive::rbtree_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::value_comp()const
```

<a id="sym-1675122"></a>

## boost::intrusive::rbtree_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 218 · prototype

```
bool boost::intrusive::rbtree_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::empty()const
```

<a id="sym-1675123"></a>

## boost::intrusive::rbtree_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 221 · prototype

```
size_type boost::intrusive::rbtree_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::size()const
```

<a id="sym-1675124"></a>

## boost::intrusive::rbtree_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 224 · prototype

```
void boost::intrusive::rbtree_impl::swap(rbtree_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::swap
```

<a id="sym-1675125"></a>

## boost::intrusive::rbtree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 228 · prototype

```
void boost::intrusive::rbtree_impl::clone_from(const rbtree_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clone_from(const bstree&,Cloner,Disposer)
```

<a id="sym-1675126"></a>

## boost::intrusive::rbtree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 238 · function

```
void boost::intrusive::rbtree_impl::clone_from(BOOST_RV_REF (rbtree_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 238–239

```
239 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1675127"></a>

## boost::intrusive::rbtree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 245 · prototype

```
void boost::intrusive::rbtree_impl::clone_from(rbtree_impl && src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clone_from(bstree&&,Cloner,Disposer)
```

<a id="sym-1675128"></a>

## boost::intrusive::rbtree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 248 · prototype

```
iterator boost::intrusive::rbtree_impl::insert_equal(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_equal(reference)
```

<a id="sym-1675129"></a>

## boost::intrusive::rbtree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 251 · prototype

```
iterator boost::intrusive::rbtree_impl::insert_equal(const_iterator hint,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_equal(const_iterator,reference)
```

<a id="sym-1675130"></a>

## boost::intrusive::rbtree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 255 · prototype

```
void boost::intrusive::rbtree_impl::insert_equal(Iterator b,Iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_equal(Iterator,Iterator)
```

<a id="sym-1675131"></a>

## boost::intrusive::rbtree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 258 · prototype

```
std::pair<iterator,bool> boost::intrusive::rbtree_impl::insert_unique(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique(reference)
```

<a id="sym-1675132"></a>

## boost::intrusive::rbtree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 261 · prototype

```
iterator boost::intrusive::rbtree_impl::insert_unique(const_iterator hint,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique(const_iterator,reference)
```

<a id="sym-1675133"></a>

## boost::intrusive::rbtree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 265 · prototype

```
std::pair<iterator,bool> boost::intrusive::rbtree_impl::insert_unique_check(const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_check(const KeyType&,KeyTypeKeyCompare,insert_commit_data&)
```

<a id="sym-1675134"></a>

## boost::intrusive::rbtree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 270 · prototype

```
std::pair<iterator,bool> boost::intrusive::rbtree_impl::insert_unique_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_check(const_iterator,const KeyType&,KeyTypeKeyCompare,insert_commit_data&)
```

<a id="sym-1675135"></a>

## boost::intrusive::rbtree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 275 · prototype

```
std::pair<iterator,bool> boost::intrusive::rbtree_impl::insert_unique_check(const key_type & key,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_check(const key_type&,insert_commit_data&)
```

<a id="sym-1675136"></a>

## boost::intrusive::rbtree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 279 · prototype

```
std::pair<iterator,bool> boost::intrusive::rbtree_impl::insert_unique_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_check(const_iterator,const key_type&,insert_commit_data&)
```

<a id="sym-1675137"></a>

## boost::intrusive::rbtree_impl::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 283 · prototype

```
iterator boost::intrusive::rbtree_impl::insert_unique_commit(reference value,const insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_commit
```

<a id="sym-1675138"></a>

## boost::intrusive::rbtree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 287 · prototype

```
void boost::intrusive::rbtree_impl::insert_unique(Iterator b,Iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique(Iterator,Iterator)
```

<a id="sym-1675139"></a>

## boost::intrusive::rbtree_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 290 · prototype

```
iterator boost::intrusive::rbtree_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_before
```

<a id="sym-1675140"></a>

## boost::intrusive::rbtree_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 293 · prototype

```
void boost::intrusive::rbtree_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::push_back
```

<a id="sym-1675141"></a>

## boost::intrusive::rbtree_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 296 · prototype

```
void boost::intrusive::rbtree_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::push_front
```

<a id="sym-1675142"></a>

## boost::intrusive::rbtree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 299 · prototype

```
iterator boost::intrusive::rbtree_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const_iterator)
```

<a id="sym-1675143"></a>

## boost::intrusive::rbtree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 302 · prototype

```
iterator boost::intrusive::rbtree_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const_iterator,const_iterator)
```

<a id="sym-1675144"></a>

## boost::intrusive::rbtree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 305 · prototype

```
size_type boost::intrusive::rbtree_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const key_type &key)
```

<a id="sym-1675145"></a>

## boost::intrusive::rbtree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 309 · prototype

```
size_type boost::intrusive::rbtree_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675146"></a>

## boost::intrusive::rbtree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 313 · prototype

```
iterator boost::intrusive::rbtree_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1675147"></a>

## boost::intrusive::rbtree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 317 · prototype

```
iterator boost::intrusive::rbtree_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1675148"></a>

## boost::intrusive::rbtree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 321 · prototype

```
size_type boost::intrusive::rbtree_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1675149"></a>

## boost::intrusive::rbtree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 325 · prototype

```
size_type boost::intrusive::rbtree_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1675150"></a>

## boost::intrusive::rbtree_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 328 · prototype

```
void boost::intrusive::rbtree_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clear
```

<a id="sym-1675151"></a>

## boost::intrusive::rbtree_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 332 · prototype

```
void boost::intrusive::rbtree_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clear_and_dispose
```

<a id="sym-1675152"></a>

## boost::intrusive::rbtree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 335 · prototype

```
size_type boost::intrusive::rbtree_impl::count(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::count(const key_type &)const
```

<a id="sym-1675153"></a>

## boost::intrusive::rbtree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 339 · prototype

```
size_type boost::intrusive::rbtree_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::count(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675154"></a>

## boost::intrusive::rbtree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 342 · prototype

```
iterator boost::intrusive::rbtree_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)
```

<a id="sym-1675155"></a>

## boost::intrusive::rbtree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 346 · prototype

```
iterator boost::intrusive::rbtree_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675156"></a>

## boost::intrusive::rbtree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 349 · prototype

```
const_iterator boost::intrusive::rbtree_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)const
```

<a id="sym-1675157"></a>

## boost::intrusive::rbtree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 353 · prototype

```
const_iterator boost::intrusive::rbtree_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675158"></a>

## boost::intrusive::rbtree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 356 · prototype

```
iterator boost::intrusive::rbtree_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)
```

<a id="sym-1675159"></a>

## boost::intrusive::rbtree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 360 · prototype

```
iterator boost::intrusive::rbtree_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675160"></a>

## boost::intrusive::rbtree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 363 · prototype

```
const_iterator boost::intrusive::rbtree_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)const
```

<a id="sym-1675161"></a>

## boost::intrusive::rbtree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 367 · prototype

```
const_iterator boost::intrusive::rbtree_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675162"></a>

## boost::intrusive::rbtree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 370 · prototype

```
iterator boost::intrusive::rbtree_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)
```

<a id="sym-1675163"></a>

## boost::intrusive::rbtree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 374 · prototype

```
iterator boost::intrusive::rbtree_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675164"></a>

## boost::intrusive::rbtree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 377 · prototype

```
const_iterator boost::intrusive::rbtree_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)const
```

<a id="sym-1675165"></a>

## boost::intrusive::rbtree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 381 · prototype

```
const_iterator boost::intrusive::rbtree_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675166"></a>

## boost::intrusive::rbtree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 384 · prototype

```
std::pair<iterator,iterator> boost::intrusive::rbtree_impl::equal_range(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const key_type &)
```

<a id="sym-1675167"></a>

## boost::intrusive::rbtree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 388 · prototype

```
std::pair<iterator,iterator> boost::intrusive::rbtree_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675168"></a>

## boost::intrusive::rbtree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 392 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::rbtree_impl::equal_range(const key_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675169"></a>

## boost::intrusive::rbtree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 397 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::rbtree_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675170"></a>

## boost::intrusive::rbtree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 400 · prototype

```
std::pair<iterator,iterator> boost::intrusive::rbtree_impl::bounded_range(const key_type & lower,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1675171"></a>

## boost::intrusive::rbtree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 405 · prototype

```
std::pair<iterator,iterator> boost::intrusive::rbtree_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1675172"></a>

## boost::intrusive::rbtree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 410 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::rbtree_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675173"></a>

## boost::intrusive::rbtree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 414 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::rbtree_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1675174"></a>

## boost::intrusive::rbtree_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 418 · prototype

```
iterator boost::intrusive::rbtree_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(reference)
```

<a id="sym-1675175"></a>

## boost::intrusive::rbtree_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 421 · prototype

```
const_iterator boost::intrusive::rbtree_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(const_reference)
```

<a id="sym-1675176"></a>

## boost::intrusive::rbtree_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 424 · prototype

```
iterator boost::intrusive::rbtree_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(reference)
```

<a id="sym-1675177"></a>

## boost::intrusive::rbtree_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 427 · prototype

```
const_iterator boost::intrusive::rbtree_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(const_reference)const
```

<a id="sym-1675178"></a>

## boost::intrusive::rbtree_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 430 · prototype

```
void boost::intrusive::rbtree_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::init_node(reference)
```

<a id="sym-1675179"></a>

## boost::intrusive::rbtree_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 433 · prototype

```
pointer boost::intrusive::rbtree_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::unlink_leftmost_without_rebalance
```

<a id="sym-1675180"></a>

## boost::intrusive::rbtree_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 436 · prototype

```
void boost::intrusive::rbtree_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::replace_node
```

<a id="sym-1675181"></a>

## boost::intrusive::rbtree_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 439 · prototype

```
void boost::intrusive::rbtree_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::remove_node
```

<a id="sym-1675182"></a>

## boost::intrusive::rbtree_impl::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 443 · prototype

```
void boost::intrusive::rbtree_impl::merge_unique(rbtree<T,Options2...> &)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_unique(bstree<T, Options2...>&)
```

<a id="sym-1675183"></a>

## boost::intrusive::rbtree_impl::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 447 · prototype

```
void boost::intrusive::rbtree_impl::merge_equal(rbtree<T,Options2...> &)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_equal(bstree<T, Options2...>&)
```

<a id="sym-1675184"></a>

## boost::intrusive::rbtree::rbtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 540 · function

```
boost::intrusive::rbtree::rbtree()
```

AST · строки 540–542

```
541 Инициализирует — : Base()
542 Пустое тело функции.
```

<a id="sym-1675185"></a>

## boost::intrusive::rbtree::rbtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 544 · function

```
boost::intrusive::rbtree::rbtree(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 544–546

```
545 Инициализирует — : Base(cmp, v_traits)
546 Пустое тело функции.
```

<a id="sym-1675186"></a>

## boost::intrusive::rbtree::rbtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 549 · function

```
boost::intrusive::rbtree::rbtree(bool unique,Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 549–553

```
552 Инициализирует — : Base(unique, b, e, cmp, v_traits)
553 Пустое тело функции.
```

<a id="sym-1675187"></a>

## boost::intrusive::rbtree::rbtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 555 · function

```
boost::intrusive::rbtree::rbtree(BOOST_RV_REF (rbtree)x)
```

AST · строки 555–557

```
556 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
557 Пустое тело функции.
```

<a id="sym-1675188"></a>

## boost::intrusive::rbtree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 559 · function

```
rbtree & boost::intrusive::rbtree::operator =(BOOST_RV_REF (rbtree)x)
```

Границы Ctags с фрагментами · строки 559–560

```
560 Возвращает static_cast<rbtree &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1675189"></a>

## boost::intrusive::rbtree::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 563 · function

```
void boost::intrusive::rbtree::clone_from(const rbtree & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 563–564

```
564 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1675190"></a>

## boost::intrusive::rbtree::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 567 · function

```
void boost::intrusive::rbtree::clone_from(BOOST_RV_REF (rbtree)src,Cloner cloner,Disposer disposer)
```

AST · строки 567–568

```
568 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1675191"></a>

## boost::intrusive::rbtree::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 571 · function

```
BOOST_INTRUSIVE_NO_DANGLING rbtree & boost::intrusive::rbtree::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 571–572

```
572 Возвращает static_cast<rbtree &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675192"></a>

## boost::intrusive::rbtree::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 575 · function

```
BOOST_INTRUSIVE_NO_DANGLING const rbtree & boost::intrusive::rbtree::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 575–576

```
576 Возвращает static_cast<const rbtree &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675193"></a>

## boost::intrusive::rbtree::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 579 · function

```
BOOST_INTRUSIVE_NO_DANGLING rbtree & boost::intrusive::rbtree::container_from_iterator(iterator it)
```

Границы Ctags · строки 579–580

```
580 Возвращает static_cast<rbtree &>(Base::container_from_iterator(it))
```

<a id="sym-1675194"></a>

## boost::intrusive::rbtree::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree.hpp, строка 583 · function

```
BOOST_INTRUSIVE_NO_DANGLING const rbtree & boost::intrusive::rbtree::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 583–584

```
584 Возвращает static_cast<const rbtree &>(Base::container_from_iterator(it))
```

<a id="sym-1675195"></a>

## boost::intrusive::rbtree_node_cloner::rbtree_node_cloner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 53 · function

```
boost::intrusive::rbtree_node_cloner::rbtree_node_cloner(F f)
```

AST · строки 53–55

```
54 Инициализирует — : base_t(f)
55 Пустое тело функции.
```

<a id="sym-1675196"></a>

## boost::intrusive::rbtree_node_cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 57 · function

```
node_ptr boost::intrusive::rbtree_node_cloner::operator ()(node_ptr p)
```

AST · строки 57–62

```
59 Объявляет — node_ptr n = base_t::get()(p);
60 Вызывает NodeTraits::set_color(n, NodeTraits::get_color(p))
61 Возвращает n
```

<a id="sym-1675197"></a>

## boost::intrusive::detail::rbtree_node_checker::return_type::return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 80 · function

```
boost::intrusive::detail::rbtree_node_checker::return_type::return_type()
```

AST · строки 80–80

```
80 Инициализирует — : black_count_(0)
80 Пустое тело функции.
```

<a id="sym-1675198"></a>

## boost::intrusive::detail::rbtree_node_checker::rbtree_node_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 84 · function

```
boost::intrusive::detail::rbtree_node_checker::rbtree_node_checker(const NodePtrCompare & comp,ExtraChecker extra_checker)
```

AST · строки 84–86

```
85 Инициализирует — : base_checker_t(comp, extra_checker)
86 Пустое тело функции.
```

<a id="sym-1675199"></a>

## boost::intrusive::detail::rbtree_node_checker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 88 · function

```
void boost::intrusive::detail::rbtree_node_checker::operator () (const_node_ptr p,const return_type & check_return_left,const return_type & check_return_right,return_type & check_return)
```

AST · строки 88–108

```
93 Если (node_traits::get_color(p) == node_traits::red())
95   Объявляет — const node_ptr p_left(node_traits::get_left(p));
95   Операция — (void)p_left
96   Объявляет — const node_ptr p_right(node_traits::get_right(p));
96   Операция — (void)p_right
97   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!p_left || node_traits::get_color(p_left) == node_traits::black())
98   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!p_right || node_traits::get_color(p_right) == node_traits::black())
100   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(node_traits::get_parent(node_traits::get_parent(p)) != p)
103 Объявляет — const std::size_t l_black_count = check_return_left.black_count_;
104 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(l_black_count == check_return_right.black_count_)
105 Записывает в check_return.black_count_ значение l_black_count + static_cast<std::size_t>(node_traits::get_color(p) == node_traits::black())
107 Вызывает base_checker_t::operator()(p, check_return_left, check_return_right, check_return)
```

<a id="sym-1675200"></a>

## boost::intrusive::rbtree_algorithms::get_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 194 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::get_header(const_node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::get_header(const_node_ptr)
```

<a id="sym-1675201"></a>

## boost::intrusive::rbtree_algorithms::begin_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 197 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::begin_node(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::begin_node
```

<a id="sym-1675202"></a>

## boost::intrusive::rbtree_algorithms::end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 200 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::end_node(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::end_node
```

<a id="sym-1675203"></a>

## boost::intrusive::rbtree_algorithms::swap_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 203 · prototype

```
void boost::intrusive::rbtree_algorithms::swap_tree(node_ptr header1,node_ptr header2)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::swap_tree
```

<a id="sym-1675204"></a>

## boost::intrusive::rbtree_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 208 · function

```
void boost::intrusive::rbtree_algorithms::swap_nodes(node_ptr node1,node_ptr node2)
```

AST · строки 208–215

```
210 Если (node1 == node2)
211   Завершает вызов без значения
213 Объявляет — node_ptr header1(bstree_algo::get_header(node1)), header2(bstree_algo::get_header(node2));
214 Вызывает swap_nodes(node1, header1, node2, header2)
```

<a id="sym-1675205"></a>

## boost::intrusive::rbtree_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 218 · function

```
void boost::intrusive::rbtree_algorithms::swap_nodes(node_ptr node1,node_ptr header1,node_ptr node2,node_ptr header2)
```

AST · строки 218–227

```
220 Если (node1 == node2)
220   Завершает вызов без значения
222 Вызывает bstree_algo::swap_nodes(node1, header1, node2, header2)
224 Объявляет — color c = NodeTraits::get_color(node1);
225 Вызывает NodeTraits::set_color(node1, NodeTraits::get_color(node2))
226 Вызывает NodeTraits::set_color(node2, c)
```

<a id="sym-1675206"></a>

## boost::intrusive::rbtree_algorithms::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 230 · function

```
void boost::intrusive::rbtree_algorithms::replace_node(node_ptr node_to_be_replaced,node_ptr new_node)
```

AST · строки 230–235

```
232 Если (node_to_be_replaced == new_node)
233   Завершает вызов без значения
234 Вызывает replace_node(node_to_be_replaced, bstree_algo::get_header(node_to_be_replaced), new_node)
```

<a id="sym-1675207"></a>

## boost::intrusive::rbtree_algorithms::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 238 · function

```
void boost::intrusive::rbtree_algorithms::replace_node(node_ptr node_to_be_replaced,node_ptr header,node_ptr new_node)
```

AST · строки 238–242

```
240 Вызывает bstree_algo::replace_node(node_to_be_replaced, header, new_node)
241 Вызывает NodeTraits::set_color(new_node, NodeTraits::get_color(node_to_be_replaced))
```

<a id="sym-1675208"></a>

## boost::intrusive::rbtree_algorithms::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 245 · function

```
void boost::intrusive::rbtree_algorithms::unlink(node_ptr n)
```

AST · строки 245–253

```
247 Объявляет — node_ptr x = NodeTraits::get_parent(n);
248 Если (x)
249   Цикл с условием — while(!is_header(x))
250     Записывает в x значение NodeTraits::get_parent(x)
251   Вызывает erase(x, n)
```

<a id="sym-1675209"></a>

## boost::intrusive::rbtree_algorithms::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 257 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::unlink_leftmost_without_rebalance(node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::unlink_leftmost_without_rebalance
```

<a id="sym-1675210"></a>

## boost::intrusive::rbtree_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 260 · prototype

```
bool boost::intrusive::rbtree_algorithms::unique(const_node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::unique(const_node_ptr)
```

<a id="sym-1675211"></a>

## boost::intrusive::rbtree_algorithms::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 263 · prototype

```
std::size_t boost::intrusive::rbtree_algorithms::size(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::size(const_node_ptr)
```

<a id="sym-1675212"></a>

## boost::intrusive::rbtree_algorithms::next_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 266 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::next_node(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::next_node(const_node_ptr)
```

<a id="sym-1675213"></a>

## boost::intrusive::rbtree_algorithms::prev_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 269 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::prev_node(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::prev_node(const_node_ptr)
```

<a id="sym-1675214"></a>

## boost::intrusive::rbtree_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 272 · prototype

```
void boost::intrusive::rbtree_algorithms::init(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::init(node_ptr)
```

<a id="sym-1675215"></a>

## boost::intrusive::rbtree_algorithms::init_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 276 · function

```
void boost::intrusive::rbtree_algorithms::init_header(node_ptr header)
```

AST · строки 276–280

```
278 Вызывает bstree_algo::init_header(header)
279 Вызывает NodeTraits::set_color(header, NodeTraits::red())
```

<a id="sym-1675216"></a>

## boost::intrusive::rbtree_algorithms::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 283 · function

```
node_ptr boost::intrusive::rbtree_algorithms::erase(node_ptr header,node_ptr z)
```

AST · строки 283–289

```
285 Объявляет — typename bstree_algo::data_for_rebalance info;
286 Вызывает bstree_algo::erase(header, z, info)
287 Вызывает rebalance_after_erasure(header, z, info)
288 Возвращает z
```

<a id="sym-1675217"></a>

## boost::intrusive::rbtree_algorithms::transfer_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 293 · function

```
bool boost::intrusive::rbtree_algorithms::transfer_unique(node_ptr header1,NodePtrCompare comp,node_ptr header2,node_ptr z)
```

AST · строки 293–303

```
296 Объявляет — typename bstree_algo::data_for_rebalance info;
297 Объявляет — bool const transferred = bstree_algo::transfer_unique(header1, comp, header2, z, info);
298 Если (transferred)
299   Вызывает rebalance_after_erasure(header2, z, info)
300   Вызывает rebalance_after_insertion(header1, z)
302 Возвращает transferred
```

<a id="sym-1675218"></a>

## boost::intrusive::rbtree_algorithms::transfer_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 307 · function

```
void boost::intrusive::rbtree_algorithms::transfer_equal(node_ptr header1,NodePtrCompare comp,node_ptr header2,node_ptr z)
```

AST · строки 307–314

```
310 Объявляет — typename bstree_algo::data_for_rebalance info;
311 Вызывает bstree_algo::transfer_equal(header1, comp, header2, z, info)
312 Вызывает rebalance_after_erasure(header2, z, info)
313 Вызывает rebalance_after_insertion(header1, z)
```

<a id="sym-1675219"></a>

## boost::intrusive::rbtree_algorithms::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 318 · function

```
void boost::intrusive::rbtree_algorithms::clone(const_node_ptr source_header,node_ptr target_header,Cloner cloner,Disposer disposer)
```

AST · строки 318–323

```
321 Объявляет — rbtree_node_cloner<NodeTraits, Cloner> new_cloner(cloner);
322 Вызывает bstree_algo::clone(source_header, target_header, new_cloner, disposer)
```

<a id="sym-1675220"></a>

## boost::intrusive::rbtree_algorithms::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 328 · prototype

```
void boost::intrusive::rbtree_algorithms::clear_and_dispose(node_ptr header,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::clear_and_dispose(const_node_ptr,Disposer)
```

<a id="sym-1675221"></a>

## boost::intrusive::rbtree_algorithms::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 332 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::lower_bound(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::lower_bound(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675222"></a>

## boost::intrusive::rbtree_algorithms::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 337 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::upper_bound(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::upper_bound(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675223"></a>

## boost::intrusive::rbtree_algorithms::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 342 · prototype

```
node_ptr boost::intrusive::rbtree_algorithms::find(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::find(const_node_ptr, const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675224"></a>

## boost::intrusive::rbtree_algorithms::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 347 · prototype

```
std::pair<node_ptr,node_ptr> boost::intrusive::rbtree_algorithms::equal_range(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::equal_range(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675225"></a>

## boost::intrusive::rbtree_algorithms::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 352 · prototype

```
std::pair<node_ptr,node_ptr> boost::intrusive::rbtree_algorithms::bounded_range(const_node_ptr eader,const KeyType & lower_key,const KeyType & upper_key,KeyNodePtrCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::bounded_range(const_node_ptr,const KeyType&,const KeyType&,KeyNodePtrCompare,bool,bool)
```

<a id="sym-1675226"></a>

## boost::intrusive::rbtree_algorithms::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 358 · prototype

```
std::size_t boost::intrusive::rbtree_algorithms::count(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::count(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675227"></a>

## boost::intrusive::rbtree_algorithms::insert_equal_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 364 · function

```
node_ptr boost::intrusive::rbtree_algorithms::insert_equal_upper_bound(node_ptr h,node_ptr new_node,NodePtrCompare comp)
```

AST · строки 364–370

```
367 Вызывает bstree_algo::insert_equal_upper_bound(h, new_node, comp)
368 Вызывает rebalance_after_insertion(h, new_node)
369 Возвращает new_node
```

<a id="sym-1675228"></a>

## boost::intrusive::rbtree_algorithms::insert_equal_lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 374 · function

```
node_ptr boost::intrusive::rbtree_algorithms::insert_equal_lower_bound(node_ptr h,node_ptr new_node,NodePtrCompare comp)
```

AST · строки 374–380

```
377 Вызывает bstree_algo::insert_equal_lower_bound(h, new_node, comp)
378 Вызывает rebalance_after_insertion(h, new_node)
379 Возвращает new_node
```

<a id="sym-1675229"></a>

## boost::intrusive::rbtree_algorithms::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 384 · function

```
node_ptr boost::intrusive::rbtree_algorithms::insert_equal(node_ptr header,node_ptr hint,node_ptr new_node,NodePtrCompare comp)
```

AST · строки 384–390

```
387 Вызывает bstree_algo::insert_equal(header, hint, new_node, comp)
388 Вызывает rebalance_after_insertion(header, new_node)
389 Возвращает new_node
```

<a id="sym-1675230"></a>

## boost::intrusive::rbtree_algorithms::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 393 · function

```
node_ptr boost::intrusive::rbtree_algorithms::insert_before(node_ptr header,node_ptr pos,node_ptr new_node)
```

AST · строки 393–399

```
396 Вызывает bstree_algo::insert_before(header, pos, new_node)
397 Вызывает rebalance_after_insertion(header, new_node)
398 Возвращает new_node
```

<a id="sym-1675231"></a>

## boost::intrusive::rbtree_algorithms::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 402 · function

```
void boost::intrusive::rbtree_algorithms::push_back(node_ptr header,node_ptr new_node)
```

AST · строки 402–406

```
404 Вызывает bstree_algo::push_back(header, new_node)
405 Вызывает rebalance_after_insertion(header, new_node)
```

<a id="sym-1675232"></a>

## boost::intrusive::rbtree_algorithms::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 409 · function

```
void boost::intrusive::rbtree_algorithms::push_front(node_ptr header,node_ptr new_node)
```

AST · строки 409–413

```
411 Вызывает bstree_algo::push_front(header, new_node)
412 Вызывает rebalance_after_insertion(header, new_node)
```

<a id="sym-1675233"></a>

## boost::intrusive::rbtree_algorithms::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 418 · prototype

```
std::pair<node_ptr,bool> boost::intrusive::rbtree_algorithms::insert_unique_check(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::insert_unique_check(const_node_ptr,const KeyType&,KeyNodePtrCompare,insert_commit_data&)
```

<a id="sym-1675234"></a>

## boost::intrusive::rbtree_algorithms::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 424 · prototype

```
std::pair<node_ptr,bool> boost::intrusive::rbtree_algorithms::insert_unique_check(const_node_ptr header,node_ptr hint,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::insert_unique_check(const_node_ptr,const_node_ptr,const KeyType&,KeyNodePtrCompare,insert_commit_data&)
```

<a id="sym-1675235"></a>

## boost::intrusive::rbtree_algorithms::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 430 · function

```
void boost::intrusive::rbtree_algorithms::insert_unique_commit(node_ptr header,node_ptr new_value,const insert_commit_data & commit_data)
```

AST · строки 430–435

```
433 Вызывает bstree_algo::insert_unique_commit(header, new_value, commit_data)
434 Вызывает rebalance_after_insertion(header, new_value)
```

<a id="sym-1675236"></a>

## boost::intrusive::rbtree_algorithms::is_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 438 · function

```
bool boost::intrusive::rbtree_algorithms::is_header(const_node_ptr p)
```

AST · строки 438–442

```
440 Возвращает NodeTraits::get_color(p) == NodeTraits::red() && bstree_algo::is_header(p)
```

<a id="sym-1675237"></a>

## boost::intrusive::rbtree_algorithms::rebalance_after_erasure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 447 · function

```
void boost::intrusive::rbtree_algorithms::rebalance_after_erasure(node_ptr header,node_ptr z,const typename bstree_algo::data_for_rebalance & info)
```

AST · строки 447–462

```
450 Объявляет — color new_z_color;
451 Если (info.y != z)
452   Записывает в new_z_color значение NodeTraits::get_color(info.y)
453   Вызывает NodeTraits::set_color(info.y, NodeTraits::get_color(z))
455 Иначе
456   Записывает в new_z_color значение NodeTraits::get_color(z)
459 Если (new_z_color != NodeTraits::red())
460   Вызывает rebalance_after_erasure_restore_invariants(header, info.x, info.x_parent)
```

<a id="sym-1675238"></a>

## boost::intrusive::rbtree_algorithms::rebalance_after_erasure_restore_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 464 · function

```
void boost::intrusive::rbtree_algorithms::rebalance_after_erasure_restore_invariants(node_ptr header,node_ptr x,node_ptr x_parent)
```

AST · строки 464–546

```
466 Цикл с условием — while(1)
467   Если (x_parent == header || (x && NodeTraits::get_color(x) != NodeTraits::black()))
468     Выходит из ближайшего цикла или switch — break;
472   Объявляет — const node_ptr x_parent_left(NodeTraits::get_left(x_parent));
473   Если (x == x_parent_left)
474     Объявляет — node_ptr w = NodeTraits::get_right(x_parent);
475     Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(w)
476     Если (NodeTraits::get_color(w) == NodeTraits::red())
477       Вызывает NodeTraits::set_color(w, NodeTraits::black())
478       Вызывает NodeTraits::set_color(x_parent, NodeTraits::red())
479       Вызывает bstree_algo::rotate_left(x_parent, w, NodeTraits::get_parent(x_parent), header)
480       Записывает в w значение NodeTraits::get_right(x_parent)
481       Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(w)
483     Объявляет — node_ptr const w_left (NodeTraits::get_left(w));
484     Объявляет — node_ptr const w_right(NodeTraits::get_right(w));
485     Если ((!w_left || NodeTraits::get_color(w_left) == NodeTraits::black()) && (!w_right || NodeTraits::get_color(w_right) == NodeTraits::black()))
487       Вызывает NodeTraits::set_color(w, NodeTraits::red())
488       Записывает в x значение x_parent
489       Записывает в x_parent значение NodeTraits::get_parent(x_parent)
491     Иначе
492       Если (!w_right || NodeTraits::get_color(w_right) == NodeTraits::black())
493         Вызывает NodeTraits::set_color(w_left, NodeTraits::black())
494         Вызывает NodeTraits::set_color(w, NodeTraits::red())
495         Вызывает bstree_algo::rotate_right(w, w_left, NodeTraits::get_parent(w), header)
496         Записывает в w значение NodeTraits::get_right(x_parent)
497         Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(w)
499       Вызывает NodeTraits::set_color(w, NodeTraits::get_color(x_parent))
500       Вызывает NodeTraits::set_color(x_parent, NodeTraits::black())
501       Объявляет — const node_ptr new_wright(NodeTraits::get_right(w));
502       Если (new_wright)
503         Вызывает NodeTraits::set_color(new_wright, NodeTraits::black())
504       Вызывает bstree_algo::rotate_left(x_parent, NodeTraits::get_right(x_parent), NodeTraits::get_parent(x_parent), header)
505       Выходит из ближайшего цикла или switch — break;
508   Иначе
510     Объявляет — node_ptr w = x_parent_left;
511     Если (NodeTraits::get_color(w) == NodeTraits::red())
512       Вызывает NodeTraits::set_color(w, NodeTraits::black())
513       Вызывает NodeTraits::set_color(x_parent, NodeTraits::red())
514       Вызывает bstree_algo::rotate_right(x_parent, w, NodeTraits::get_parent(x_parent), header)
515       Записывает в w значение NodeTraits::get_left(x_parent)
516       Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(w)
518     Объявляет — node_ptr const w_left (NodeTraits::get_left(w));
519     Объявляет — node_ptr const w_right(NodeTraits::get_right(w));
520     Если ((!w_right || NodeTraits::get_color(w_right) == NodeTraits::black()) && (!w_left || NodeTraits::get_color(w_left) == NodeTraits::black()))
522       Вызывает NodeTraits::set_color(w, NodeTraits::red())
523       Записывает в x значение x_parent
524       Записывает в x_parent значение NodeTraits::get_parent(x_parent)
526     Иначе
527       Если (!w_left || NodeTraits::get_color(w_left) == NodeTraits::black())
528         Вызывает NodeTraits::set_color(w_right, NodeTraits::black())
529         Вызывает NodeTraits::set_color(w, NodeTraits::red())
530         Вызывает bstree_algo::rotate_left(w, w_right, NodeTraits::get_parent(w), header)
531         Записывает в w значение NodeTraits::get_left(x_parent)
532         Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(w)
534       Вызывает NodeTraits::set_color(w, NodeTraits::get_color(x_parent))
535       Вызывает NodeTraits::set_color(x_parent, NodeTraits::black())
536       Объявляет — const node_ptr new_wleft(NodeTraits::get_left(w));
537       Если (new_wleft)
538         Вызывает NodeTraits::set_color(new_wleft, NodeTraits::black())
539       Вызывает bstree_algo::rotate_right(x_parent, NodeTraits::get_left(x_parent), NodeTraits::get_parent(x_parent), header)
540       Выходит из ближайшего цикла или switch — break;
544 Если (x)
545   Вызывает NodeTraits::set_color(x, NodeTraits::black())
```

<a id="sym-1675239"></a>

## boost::intrusive::rbtree_algorithms::rebalance_after_insertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/rbtree_algorithms.hpp, строка 548 · function

```
void boost::intrusive::rbtree_algorithms::rebalance_after_insertion(node_ptr header,node_ptr p)
```

AST · строки 548–597

```
550 Вызывает NodeTraits::set_color(p, NodeTraits::red())
551 Цикл с условием — while(1)
552   Объявляет — node_ptr p_parent(NodeTraits::get_parent(p));
553   Объявляет — const node_ptr p_grandparent(NodeTraits::get_parent(p_parent));
554   Если (p_parent == header || NodeTraits::get_color(p_parent) == NodeTraits::black() || p_grandparent == header)
555     Выходит из ближайшего цикла или switch — break;
558   Вызывает NodeTraits::set_color(p_grandparent, NodeTraits::red())
559   Объявляет — node_ptr const p_grandparent_left (NodeTraits::get_left (p_grandparent));
560   Объявляет — bool const p_parent_is_left_child = p_parent == p_grandparent_left;
561   Объявляет — node_ptr const x(p_parent_is_left_child ? NodeTraits::get_right(p_grandparent) : p_grandparent_left);
563   Если (x && NodeTraits::get_color(x) == NodeTraits::red())
564     Вызывает NodeTraits::set_color(x, NodeTraits::black())
565     Вызывает NodeTraits::set_color(p_parent, NodeTraits::black())
566     Записывает в p значение p_grandparent
568   Иначе
569     Объявляет — const bool p_is_left_child(NodeTraits::get_left(p_parent) == p);
570     Если (p_parent_is_left_child)
571       Если (!p_is_left_child)
572         Вызывает bstree_algo::rotate_left_no_parent_fix(p_parent, p)
577         Записывает в p_parent значение p
579       Вызывает bstree_algo::rotate_right(p_grandparent, p_parent, NodeTraits::get_parent(p_grandparent), header)
581     Иначе
582       Если (p_is_left_child)
583         Вызывает bstree_algo::rotate_right_no_parent_fix(p_parent, p)
588         Записывает в p_parent значение p
590       Вызывает bstree_algo::rotate_left(p_grandparent, p_parent, NodeTraits::get_parent(p_grandparent), header)
592     Вызывает NodeTraits::set_color(p_parent, NodeTraits::black())
593     Выходит из ближайшего цикла или switch — break;
596 Вызывает NodeTraits::set_color(NodeTraits::get_parent(header), NodeTraits::black())
```

<a id="sym-1675240"></a>

## boost::intrusive::set_impl::set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 91 · function

```
boost::intrusive::set_impl::set_impl()
```

AST · строки 91–93

```
92 Инициализирует — : tree_type()
93 Пустое тело функции.
```

<a id="sym-1675241"></a>

## boost::intrusive::set_impl::set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 96 · function

```
boost::intrusive::set_impl::set_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 96–98

```
97 Инициализирует — : tree_type(cmp, v_traits)
98 Пустое тело функции.
```

<a id="sym-1675242"></a>

## boost::intrusive::set_impl::set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 102 · function

```
boost::intrusive::set_impl::set_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 102–106

```
105 Инициализирует — : tree_type(true, b, e, cmp, v_traits)
106 Пустое тело функции.
```

<a id="sym-1675243"></a>

## boost::intrusive::set_impl::set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 109 · function

```
boost::intrusive::set_impl::set_impl(BOOST_RV_REF (set_impl)x)
```

Границы Ctags · строки 109–111

```
111 Пустое тело функции.
```

<a id="sym-1675244"></a>

## boost::intrusive::set_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 114 · function

```
set_impl & boost::intrusive::set_impl::operator =(BOOST_RV_REF (set_impl)x)
```

Границы Ctags · строки 114–115

```
115 Возвращает static_cast<set_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1675245"></a>

## boost::intrusive::set_impl::~set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 119 · prototype

```
boost::intrusive::set_impl::~set_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::~rbtree()
```

<a id="sym-1675246"></a>

## boost::intrusive::set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 122 · prototype

```
iterator boost::intrusive::set_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::begin()
```

<a id="sym-1675247"></a>

## boost::intrusive::set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 125 · prototype

```
const_iterator boost::intrusive::set_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::begin()const
```

<a id="sym-1675248"></a>

## boost::intrusive::set_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 128 · prototype

```
const_iterator boost::intrusive::set_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::cbegin()const
```

<a id="sym-1675249"></a>

## boost::intrusive::set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 131 · prototype

```
iterator boost::intrusive::set_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::end()
```

<a id="sym-1675250"></a>

## boost::intrusive::set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 134 · prototype

```
const_iterator boost::intrusive::set_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::end()const
```

<a id="sym-1675251"></a>

## boost::intrusive::set_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 137 · prototype

```
const_iterator boost::intrusive::set_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::cend()const
```

<a id="sym-1675252"></a>

## boost::intrusive::set_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 140 · prototype

```
reverse_iterator boost::intrusive::set_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::rbegin()
```

<a id="sym-1675253"></a>

## boost::intrusive::set_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 143 · prototype

```
const_reverse_iterator boost::intrusive::set_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::rbegin()const
```

<a id="sym-1675254"></a>

## boost::intrusive::set_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 146 · prototype

```
const_reverse_iterator boost::intrusive::set_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::crbegin()const
```

<a id="sym-1675255"></a>

## boost::intrusive::set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 149 · prototype

```
reverse_iterator boost::intrusive::set_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::rend()
```

<a id="sym-1675256"></a>

## boost::intrusive::set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 152 · prototype

```
const_reverse_iterator boost::intrusive::set_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::rend()const
```

<a id="sym-1675257"></a>

## boost::intrusive::set_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 155 · prototype

```
const_reverse_iterator boost::intrusive::set_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::crend()const
```

<a id="sym-1675258"></a>

## boost::intrusive::set_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 158 · prototype

```
iterator boost::intrusive::set_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::root()
```

<a id="sym-1675259"></a>

## boost::intrusive::set_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 161 · prototype

```
const_iterator boost::intrusive::set_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::root()const
```

<a id="sym-1675260"></a>

## boost::intrusive::set_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 164 · prototype

```
const_iterator boost::intrusive::set_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::croot()const
```

<a id="sym-1675261"></a>

## boost::intrusive::set_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 167 · prototype

```
set_impl & boost::intrusive::set_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::container_from_end_iterator(iterator)
```

<a id="sym-1675262"></a>

## boost::intrusive::set_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 170 · prototype

```
const set_impl & boost::intrusive::set_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::container_from_end_iterator(const_iterator)
```

<a id="sym-1675263"></a>

## boost::intrusive::set_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 173 · prototype

```
set_impl & boost::intrusive::set_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::container_from_iterator(iterator)
```

<a id="sym-1675264"></a>

## boost::intrusive::set_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 176 · prototype

```
const set_impl & boost::intrusive::set_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::container_from_iterator(const_iterator)
```

<a id="sym-1675265"></a>

## boost::intrusive::set_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 179 · prototype

```
key_compare boost::intrusive::set_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::key_comp()const
```

<a id="sym-1675266"></a>

## boost::intrusive::set_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 182 · prototype

```
value_compare boost::intrusive::set_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::value_comp()const
```

<a id="sym-1675267"></a>

## boost::intrusive::set_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 185 · prototype

```
bool boost::intrusive::set_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::empty()const
```

<a id="sym-1675268"></a>

## boost::intrusive::set_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 188 · prototype

```
size_type boost::intrusive::set_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::size()const
```

<a id="sym-1675269"></a>

## boost::intrusive::set_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 191 · prototype

```
void boost::intrusive::set_impl::swap(set_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::swap
```

<a id="sym-1675270"></a>

## boost::intrusive::set_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 195 · prototype

```
void boost::intrusive::set_impl::clone_from(const set_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::clone_from(const rbtree&,Cloner,Disposer)
```

<a id="sym-1675271"></a>

## boost::intrusive::set_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 205 · function

```
void boost::intrusive::set_impl::clone_from(BOOST_RV_REF (set_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 205–206

```
206 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1675272"></a>

## boost::intrusive::set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 209 · function

```
std::pair<iterator,bool> boost::intrusive::set_impl::insert(reference value)
```

Возвращает результат tree_type::insert_unique с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–210

```
210 Возвращает tree_type::insert_unique(value)
```

<a id="sym-1675273"></a>

## boost::intrusive::set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 213 · function

```
iterator boost::intrusive::set_impl::insert(const_iterator hint,reference value)
```

Возвращает результат tree_type::insert_unique с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–214

```
214 Возвращает tree_type::insert_unique(hint, value)
```

<a id="sym-1675274"></a>

## boost::intrusive::set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 217 · function

```
std::pair<iterator,bool> boost::intrusive::set_impl::insert_check(const key_type & key,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами key, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
219 Возвращает tree_type::insert_unique_check(key, commit_data)
```

<a id="sym-1675275"></a>

## boost::intrusive::set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 222 · function

```
std::pair<iterator,bool> boost::intrusive::set_impl::insert_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами hint, key, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
225 Возвращает tree_type::insert_unique_check(hint, key, commit_data)
```

<a id="sym-1675276"></a>

## boost::intrusive::set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 229 · function

```
std::pair<iterator,bool> boost::intrusive::set_impl::insert_check(const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами key, comp, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–231

```
231 Возвращает tree_type::insert_unique_check(key, comp, commit_data)
```

<a id="sym-1675277"></a>

## boost::intrusive::set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 235 · function

```
std::pair<iterator,bool> boost::intrusive::set_impl::insert_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами hint, key, comp, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
238 Возвращает tree_type::insert_unique_check(hint, key, comp, commit_data)
```

<a id="sym-1675278"></a>

## boost::intrusive::set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 242 · function

```
void boost::intrusive::set_impl::insert(Iterator b,Iterator e)
```

Передаёт управление tree_type::insert_unique с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 242–243

```
243 Вызывает tree_type::insert_unique(b, e)
```

<a id="sym-1675279"></a>

## boost::intrusive::set_impl::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 246 · function

```
iterator boost::intrusive::set_impl::insert_commit(reference value,const insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_commit с аргументами value, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–247

```
247 Возвращает tree_type::insert_unique_commit(value, commit_data)
```

<a id="sym-1675280"></a>

## boost::intrusive::set_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 251 · prototype

```
iterator boost::intrusive::set_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::insert_before
```

<a id="sym-1675281"></a>

## boost::intrusive::set_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 254 · prototype

```
void boost::intrusive::set_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::push_back
```

<a id="sym-1675282"></a>

## boost::intrusive::set_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 257 · prototype

```
void boost::intrusive::set_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::push_front
```

<a id="sym-1675283"></a>

## boost::intrusive::set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 260 · prototype

```
iterator boost::intrusive::set_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase(const_iterator)
```

<a id="sym-1675284"></a>

## boost::intrusive::set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 263 · prototype

```
iterator boost::intrusive::set_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase(const_iterator,const_iterator)
```

<a id="sym-1675285"></a>

## boost::intrusive::set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 266 · prototype

```
size_type boost::intrusive::set_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase(const key_type &)
```

<a id="sym-1675286"></a>

## boost::intrusive::set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 270 · prototype

```
size_type boost::intrusive::set_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675287"></a>

## boost::intrusive::set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 274 · prototype

```
iterator boost::intrusive::set_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1675288"></a>

## boost::intrusive::set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 278 · prototype

```
iterator boost::intrusive::set_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1675289"></a>

## boost::intrusive::set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 282 · prototype

```
size_type boost::intrusive::set_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1675290"></a>

## boost::intrusive::set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 286 · prototype

```
size_type boost::intrusive::set_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1675291"></a>

## boost::intrusive::set_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 289 · prototype

```
void boost::intrusive::set_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::clear
```

<a id="sym-1675292"></a>

## boost::intrusive::set_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 293 · prototype

```
void boost::intrusive::set_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::clear_and_dispose
```

<a id="sym-1675293"></a>

## boost::intrusive::set_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 298 · function

```
size_type boost::intrusive::set_impl::count(const key_type & key) const
```

AST · строки 298–299

```
299 Возвращает static_cast<size_type>(this->tree_type::find(key) != this->tree_type::cend())
```

<a id="sym-1675294"></a>

## boost::intrusive::set_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 303 · function

```
size_type boost::intrusive::set_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 303–304

```
304 Возвращает static_cast<size_type>(this->tree_type::find(key, comp) != this->tree_type::cend())
```

<a id="sym-1675295"></a>

## boost::intrusive::set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 309 · prototype

```
iterator boost::intrusive::set_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::lower_bound(const key_type &)
```

<a id="sym-1675296"></a>

## boost::intrusive::set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 313 · prototype

```
iterator boost::intrusive::set_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675297"></a>

## boost::intrusive::set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 316 · prototype

```
const_iterator boost::intrusive::set_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::lower_bound(const key_type &)const
```

<a id="sym-1675298"></a>

## boost::intrusive::set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 320 · prototype

```
const_iterator boost::intrusive::set_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675299"></a>

## boost::intrusive::set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 323 · prototype

```
iterator boost::intrusive::set_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::upper_bound(const key_type &)
```

<a id="sym-1675300"></a>

## boost::intrusive::set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 327 · prototype

```
iterator boost::intrusive::set_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675301"></a>

## boost::intrusive::set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 330 · prototype

```
const_iterator boost::intrusive::set_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::upper_bound(const key_type &)const
```

<a id="sym-1675302"></a>

## boost::intrusive::set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 334 · prototype

```
const_iterator boost::intrusive::set_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675303"></a>

## boost::intrusive::set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 337 · prototype

```
iterator boost::intrusive::set_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::find(const key_type &)
```

<a id="sym-1675304"></a>

## boost::intrusive::set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 341 · prototype

```
iterator boost::intrusive::set_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675305"></a>

## boost::intrusive::set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 344 · prototype

```
const_iterator boost::intrusive::set_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::find(const key_type &)const
```

<a id="sym-1675306"></a>

## boost::intrusive::set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 348 · prototype

```
const_iterator boost::intrusive::set_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675307"></a>

## boost::intrusive::set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 353 · function

```
std::pair<iterator,iterator> boost::intrusive::set_impl::equal_range(const key_type & key)
```

Возвращает результат this->tree_type::lower_bound_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–354

```
354 Возвращает this->tree_type::lower_bound_range(key)
```

<a id="sym-1675308"></a>

## boost::intrusive::set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 358 · function

```
std::pair<iterator,iterator> boost::intrusive::set_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Возвращает результат this->tree_type::equal_range с аргументами key, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–359

```
359 Возвращает this->tree_type::equal_range(key, comp)
```

<a id="sym-1675309"></a>

## boost::intrusive::set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 363 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::set_impl::equal_range(const key_type & key) const
```

Возвращает результат this->tree_type::lower_bound_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–364

```
364 Возвращает this->tree_type::lower_bound_range(key)
```

<a id="sym-1675310"></a>

## boost::intrusive::set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 369 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::set_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Возвращает результат this->tree_type::equal_range с аргументами key, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–370

```
370 Возвращает this->tree_type::equal_range(key, comp)
```

<a id="sym-1675311"></a>

## boost::intrusive::set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 375 · prototype

```
std::pair<iterator,iterator> boost::intrusive::set_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1675312"></a>

## boost::intrusive::set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 380 · prototype

```
std::pair<iterator,iterator> boost::intrusive::set_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1675313"></a>

## boost::intrusive::set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 385 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::set_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675314"></a>

## boost::intrusive::set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 389 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::set_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1675315"></a>

## boost::intrusive::set_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 393 · prototype

```
iterator boost::intrusive::set_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::s_iterator_to(reference)
```

<a id="sym-1675316"></a>

## boost::intrusive::set_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 396 · prototype

```
const_iterator boost::intrusive::set_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::s_iterator_to(const_reference)
```

<a id="sym-1675317"></a>

## boost::intrusive::set_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 399 · prototype

```
iterator boost::intrusive::set_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::iterator_to(reference)
```

<a id="sym-1675318"></a>

## boost::intrusive::set_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 402 · prototype

```
const_iterator boost::intrusive::set_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::iterator_to(const_reference)const
```

<a id="sym-1675319"></a>

## boost::intrusive::set_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 405 · prototype

```
void boost::intrusive::set_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::init_node(reference)
```

<a id="sym-1675320"></a>

## boost::intrusive::set_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 408 · prototype

```
pointer boost::intrusive::set_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::unlink_leftmost_without_rebalance
```

<a id="sym-1675321"></a>

## boost::intrusive::set_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 411 · prototype

```
void boost::intrusive::set_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::replace_node
```

<a id="sym-1675322"></a>

## boost::intrusive::set_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 414 · prototype

```
void boost::intrusive::set_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::remove_node
```

<a id="sym-1675323"></a>

## boost::intrusive::set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 418 · prototype

```
void boost::intrusive::set_impl::merge(set<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::merge_unique
```

<a id="sym-1675324"></a>

## boost::intrusive::set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 422 · prototype

```
void boost::intrusive::set_impl::merge(multiset<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::merge_unique
```

<a id="sym-1675325"></a>

## boost::intrusive::set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 427 · function

```
void boost::intrusive::set_impl::merge(set_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_unique с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–428

```
428 Возвращает tree_type::merge_unique(source)
```

<a id="sym-1675326"></a>

## boost::intrusive::set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 432 · function

```
void boost::intrusive::set_impl::merge(multiset_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_unique с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–433

```
433 Возвращает tree_type::merge_unique(source)
```

<a id="sym-1675327"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 441 · prototype

```
bool boost::intrusive::operator !=(const set_impl<T,Options...> & x,const set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675328"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 444 · prototype

```
bool boost::intrusive::operator >(const set_impl<T,Options...> & x,const set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675329"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 447 · prototype

```
bool boost::intrusive::operator <=(const set_impl<T,Options...> & x,const set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675330"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 450 · prototype

```
bool boost::intrusive::operator >=(const set_impl<T,Options...> & x,const set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675331"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 453 · prototype

```
void boost::intrusive::swap(set_impl<T,Options...> & x,set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675332"></a>

## boost::intrusive::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 527 · function

```
boost::intrusive::set::set()
```

AST · строки 527–529

```
528 Инициализирует — : Base()
529 Пустое тело функции.
```

<a id="sym-1675333"></a>

## boost::intrusive::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 531 · function

```
boost::intrusive::set::set(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 531–533

```
532 Инициализирует — : Base(cmp, v_traits)
533 Пустое тело функции.
```

<a id="sym-1675334"></a>

## boost::intrusive::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 536 · function

```
boost::intrusive::set::set(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 536–540

```
539 Инициализирует — : Base(b, e, cmp, v_traits)
540 Пустое тело функции.
```

<a id="sym-1675335"></a>

## boost::intrusive::set::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 542 · function

```
boost::intrusive::set::set(BOOST_RV_REF (set)x)
```

AST · строки 542–544

```
543 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
544 Пустое тело функции.
```

<a id="sym-1675336"></a>

## boost::intrusive::set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 546 · function

```
set & boost::intrusive::set::operator =(BOOST_RV_REF (set)x)
```

Границы Ctags с фрагментами · строки 546–547

```
547 Возвращает static_cast<set &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1675337"></a>

## boost::intrusive::set::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 550 · function

```
void boost::intrusive::set::clone_from(const set & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 550–551

```
551 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1675338"></a>

## boost::intrusive::set::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 554 · function

```
void boost::intrusive::set::clone_from(BOOST_RV_REF (set)src,Cloner cloner,Disposer disposer)
```

AST · строки 554–555

```
555 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1675339"></a>

## boost::intrusive::set::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 558 · function

```
BOOST_INTRUSIVE_NO_DANGLING set & boost::intrusive::set::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 558–559

```
559 Возвращает static_cast<set &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675340"></a>

## boost::intrusive::set::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 562 · function

```
BOOST_INTRUSIVE_NO_DANGLING const set & boost::intrusive::set::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 562–563

```
563 Возвращает static_cast<const set &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675341"></a>

## boost::intrusive::set::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 566 · function

```
BOOST_INTRUSIVE_NO_DANGLING set & boost::intrusive::set::container_from_iterator(iterator it)
```

Границы Ctags · строки 566–567

```
567 Возвращает static_cast<set &>(Base::container_from_iterator(it))
```

<a id="sym-1675342"></a>

## boost::intrusive::set::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 570 · function

```
BOOST_INTRUSIVE_NO_DANGLING const set & boost::intrusive::set::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 570–571

```
571 Возвращает static_cast<const set &>(Base::container_from_iterator(it))
```

<a id="sym-1675343"></a>

## boost::intrusive::multiset_impl::multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 632 · function

```
boost::intrusive::multiset_impl::multiset_impl()
```

AST · строки 632–634

```
633 Инициализирует — : tree_type()
634 Пустое тело функции.
```

<a id="sym-1675344"></a>

## boost::intrusive::multiset_impl::multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 637 · function

```
boost::intrusive::multiset_impl::multiset_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 637–639

```
638 Инициализирует — : tree_type(cmp, v_traits)
639 Пустое тело функции.
```

<a id="sym-1675345"></a>

## boost::intrusive::multiset_impl::multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 643 · function

```
boost::intrusive::multiset_impl::multiset_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 643–647

```
646 Инициализирует — : tree_type(false, b, e, cmp, v_traits)
647 Пустое тело функции.
```

<a id="sym-1675346"></a>

## boost::intrusive::multiset_impl::multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 650 · function

```
boost::intrusive::multiset_impl::multiset_impl(BOOST_RV_REF (multiset_impl)x)
```

Границы Ctags · строки 650–652

```
652 Пустое тело функции.
```

<a id="sym-1675347"></a>

## boost::intrusive::multiset_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 655 · function

```
multiset_impl & boost::intrusive::multiset_impl::operator =(BOOST_RV_REF (multiset_impl)x)
```

Границы Ctags · строки 655–656

```
656 Возвращает static_cast<multiset_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1675348"></a>

## boost::intrusive::multiset_impl::~multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 660 · prototype

```
boost::intrusive::multiset_impl::~multiset_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::~rbtree()
```

<a id="sym-1675349"></a>

## boost::intrusive::multiset_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 663 · prototype

```
iterator boost::intrusive::multiset_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::begin()
```

<a id="sym-1675350"></a>

## boost::intrusive::multiset_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 666 · prototype

```
const_iterator boost::intrusive::multiset_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::begin()const
```

<a id="sym-1675351"></a>

## boost::intrusive::multiset_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 669 · prototype

```
const_iterator boost::intrusive::multiset_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::cbegin()const
```

<a id="sym-1675352"></a>

## boost::intrusive::multiset_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 672 · prototype

```
iterator boost::intrusive::multiset_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::end()
```

<a id="sym-1675353"></a>

## boost::intrusive::multiset_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 675 · prototype

```
const_iterator boost::intrusive::multiset_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::end()const
```

<a id="sym-1675354"></a>

## boost::intrusive::multiset_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 678 · prototype

```
const_iterator boost::intrusive::multiset_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::cend()const
```

<a id="sym-1675355"></a>

## boost::intrusive::multiset_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 681 · prototype

```
reverse_iterator boost::intrusive::multiset_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::rbegin()
```

<a id="sym-1675356"></a>

## boost::intrusive::multiset_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 684 · prototype

```
const_reverse_iterator boost::intrusive::multiset_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::rbegin()const
```

<a id="sym-1675357"></a>

## boost::intrusive::multiset_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 687 · prototype

```
const_reverse_iterator boost::intrusive::multiset_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::crbegin()const
```

<a id="sym-1675358"></a>

## boost::intrusive::multiset_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 690 · prototype

```
reverse_iterator boost::intrusive::multiset_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::rend()
```

<a id="sym-1675359"></a>

## boost::intrusive::multiset_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 693 · prototype

```
const_reverse_iterator boost::intrusive::multiset_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::rend()const
```

<a id="sym-1675360"></a>

## boost::intrusive::multiset_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 696 · prototype

```
const_reverse_iterator boost::intrusive::multiset_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::crend()const
```

<a id="sym-1675361"></a>

## boost::intrusive::multiset_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 699 · prototype

```
iterator boost::intrusive::multiset_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::root()
```

<a id="sym-1675362"></a>

## boost::intrusive::multiset_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 702 · prototype

```
const_iterator boost::intrusive::multiset_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::root()const
```

<a id="sym-1675363"></a>

## boost::intrusive::multiset_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 705 · prototype

```
const_iterator boost::intrusive::multiset_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::croot()const
```

<a id="sym-1675364"></a>

## boost::intrusive::multiset_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 708 · prototype

```
multiset_impl & boost::intrusive::multiset_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::container_from_end_iterator(iterator)
```

<a id="sym-1675365"></a>

## boost::intrusive::multiset_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 711 · prototype

```
const multiset_impl & boost::intrusive::multiset_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::container_from_end_iterator(const_iterator)
```

<a id="sym-1675366"></a>

## boost::intrusive::multiset_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 714 · prototype

```
multiset_impl & boost::intrusive::multiset_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::container_from_iterator(iterator)
```

<a id="sym-1675367"></a>

## boost::intrusive::multiset_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 717 · prototype

```
const multiset_impl & boost::intrusive::multiset_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::container_from_iterator(const_iterator)
```

<a id="sym-1675368"></a>

## boost::intrusive::multiset_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 720 · prototype

```
key_compare boost::intrusive::multiset_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::key_comp()const
```

<a id="sym-1675369"></a>

## boost::intrusive::multiset_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 723 · prototype

```
value_compare boost::intrusive::multiset_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::value_comp()const
```

<a id="sym-1675370"></a>

## boost::intrusive::multiset_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 726 · prototype

```
bool boost::intrusive::multiset_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::empty()const
```

<a id="sym-1675371"></a>

## boost::intrusive::multiset_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 729 · prototype

```
size_type boost::intrusive::multiset_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::size()const
```

<a id="sym-1675372"></a>

## boost::intrusive::multiset_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 732 · prototype

```
void boost::intrusive::multiset_impl::swap(multiset_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::swap
```

<a id="sym-1675373"></a>

## boost::intrusive::multiset_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 736 · prototype

```
void boost::intrusive::multiset_impl::clone_from(const multiset_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::clone_from(const rbtree&,Cloner,Disposer)
```

<a id="sym-1675374"></a>

## boost::intrusive::multiset_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 746 · function

```
void boost::intrusive::multiset_impl::clone_from(BOOST_RV_REF (multiset_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 746–747

```
747 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1675375"></a>

## boost::intrusive::multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 750 · function

```
iterator boost::intrusive::multiset_impl::insert(reference value)
```

Возвращает результат tree_type::insert_equal с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–751

```
751 Возвращает tree_type::insert_equal(value)
```

<a id="sym-1675376"></a>

## boost::intrusive::multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 754 · function

```
iterator boost::intrusive::multiset_impl::insert(const_iterator hint,reference value)
```

Возвращает результат tree_type::insert_equal с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–755

```
755 Возвращает tree_type::insert_equal(hint, value)
```

<a id="sym-1675377"></a>

## boost::intrusive::multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 759 · function

```
void boost::intrusive::multiset_impl::insert(Iterator b,Iterator e)
```

Передаёт управление tree_type::insert_equal с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 759–760

```
760 Вызывает tree_type::insert_equal(b, e)
```

<a id="sym-1675378"></a>

## boost::intrusive::multiset_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 764 · prototype

```
iterator boost::intrusive::multiset_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::insert_before
```

<a id="sym-1675379"></a>

## boost::intrusive::multiset_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 767 · prototype

```
void boost::intrusive::multiset_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::push_back
```

<a id="sym-1675380"></a>

## boost::intrusive::multiset_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 770 · prototype

```
void boost::intrusive::multiset_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::push_front
```

<a id="sym-1675381"></a>

## boost::intrusive::multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 773 · prototype

```
iterator boost::intrusive::multiset_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase(const_iterator)
```

<a id="sym-1675382"></a>

## boost::intrusive::multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 776 · prototype

```
iterator boost::intrusive::multiset_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase(const_iterator,const_iterator)
```

<a id="sym-1675383"></a>

## boost::intrusive::multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 779 · prototype

```
size_type boost::intrusive::multiset_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase(const key_type &)
```

<a id="sym-1675384"></a>

## boost::intrusive::multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 783 · prototype

```
size_type boost::intrusive::multiset_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675385"></a>

## boost::intrusive::multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 787 · prototype

```
iterator boost::intrusive::multiset_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1675386"></a>

## boost::intrusive::multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 791 · prototype

```
iterator boost::intrusive::multiset_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1675387"></a>

## boost::intrusive::multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 795 · prototype

```
size_type boost::intrusive::multiset_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1675388"></a>

## boost::intrusive::multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 799 · prototype

```
size_type boost::intrusive::multiset_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1675389"></a>

## boost::intrusive::multiset_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 802 · prototype

```
void boost::intrusive::multiset_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::clear
```

<a id="sym-1675390"></a>

## boost::intrusive::multiset_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 806 · prototype

```
void boost::intrusive::multiset_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::clear_and_dispose
```

<a id="sym-1675391"></a>

## boost::intrusive::multiset_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 809 · prototype

```
size_type boost::intrusive::multiset_impl::count(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::count(const key_type &)const
```

<a id="sym-1675392"></a>

## boost::intrusive::multiset_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 813 · prototype

```
size_type boost::intrusive::multiset_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::count(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675393"></a>

## boost::intrusive::multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 816 · prototype

```
iterator boost::intrusive::multiset_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::lower_bound(const key_type &)
```

<a id="sym-1675394"></a>

## boost::intrusive::multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 820 · prototype

```
iterator boost::intrusive::multiset_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675395"></a>

## boost::intrusive::multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 823 · prototype

```
const_iterator boost::intrusive::multiset_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::lower_bound(const key_type &)const
```

<a id="sym-1675396"></a>

## boost::intrusive::multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 827 · prototype

```
const_iterator boost::intrusive::multiset_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675397"></a>

## boost::intrusive::multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 830 · prototype

```
iterator boost::intrusive::multiset_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::upper_bound(const key_type &)
```

<a id="sym-1675398"></a>

## boost::intrusive::multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 834 · prototype

```
iterator boost::intrusive::multiset_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675399"></a>

## boost::intrusive::multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 837 · prototype

```
const_iterator boost::intrusive::multiset_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::upper_bound(const key_type &)const
```

<a id="sym-1675400"></a>

## boost::intrusive::multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 841 · prototype

```
const_iterator boost::intrusive::multiset_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675401"></a>

## boost::intrusive::multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 844 · prototype

```
iterator boost::intrusive::multiset_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::find(const key_type &)
```

<a id="sym-1675402"></a>

## boost::intrusive::multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 848 · prototype

```
iterator boost::intrusive::multiset_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675403"></a>

## boost::intrusive::multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 851 · prototype

```
const_iterator boost::intrusive::multiset_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::find(const key_type &)const
```

<a id="sym-1675404"></a>

## boost::intrusive::multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 855 · prototype

```
const_iterator boost::intrusive::multiset_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675405"></a>

## boost::intrusive::multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 858 · prototype

```
std::pair<iterator,iterator> boost::intrusive::multiset_impl::equal_range(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::equal_range(const key_type &)
```

<a id="sym-1675406"></a>

## boost::intrusive::multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 862 · prototype

```
std::pair<iterator,iterator> boost::intrusive::multiset_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::equal_range(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675407"></a>

## boost::intrusive::multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 866 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::multiset_impl::equal_range(const key_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675408"></a>

## boost::intrusive::multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 871 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::multiset_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675409"></a>

## boost::intrusive::multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 874 · prototype

```
std::pair<iterator,iterator> boost::intrusive::multiset_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1675410"></a>

## boost::intrusive::multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 879 · prototype

```
std::pair<iterator,iterator> boost::intrusive::multiset_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1675411"></a>

## boost::intrusive::multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 884 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::multiset_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675412"></a>

## boost::intrusive::multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 888 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::multiset_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1675413"></a>

## boost::intrusive::multiset_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 892 · prototype

```
iterator boost::intrusive::multiset_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::s_iterator_to(reference)
```

<a id="sym-1675414"></a>

## boost::intrusive::multiset_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 895 · prototype

```
const_iterator boost::intrusive::multiset_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::s_iterator_to(const_reference)
```

<a id="sym-1675415"></a>

## boost::intrusive::multiset_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 898 · prototype

```
iterator boost::intrusive::multiset_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::iterator_to(reference)
```

<a id="sym-1675416"></a>

## boost::intrusive::multiset_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 901 · prototype

```
const_iterator boost::intrusive::multiset_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::iterator_to(const_reference)const
```

<a id="sym-1675417"></a>

## boost::intrusive::multiset_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 904 · prototype

```
void boost::intrusive::multiset_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::init_node(reference)
```

<a id="sym-1675418"></a>

## boost::intrusive::multiset_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 907 · prototype

```
pointer boost::intrusive::multiset_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::unlink_leftmost_without_rebalance
```

<a id="sym-1675419"></a>

## boost::intrusive::multiset_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 910 · prototype

```
void boost::intrusive::multiset_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::replace_node
```

<a id="sym-1675420"></a>

## boost::intrusive::multiset_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 913 · prototype

```
void boost::intrusive::multiset_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::remove_node
```

<a id="sym-1675421"></a>

## boost::intrusive::multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 917 · prototype

```
void boost::intrusive::multiset_impl::merge(multiset<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::merge_equal
```

<a id="sym-1675422"></a>

## boost::intrusive::multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 921 · prototype

```
void boost::intrusive::multiset_impl::merge(set<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::merge_equal
```

<a id="sym-1675423"></a>

## boost::intrusive::multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 926 · function

```
void boost::intrusive::multiset_impl::merge(multiset_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_equal с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–927

```
927 Возвращает tree_type::merge_equal(source)
```

<a id="sym-1675424"></a>

## boost::intrusive::multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 930 · function

```
void boost::intrusive::multiset_impl::merge(set_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_equal с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–931

```
931 Возвращает tree_type::merge_equal(source)
```

<a id="sym-1675425"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 939 · prototype

```
bool boost::intrusive::operator !=(const multiset_impl<T,Options...> & x,const multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675426"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 942 · prototype

```
bool boost::intrusive::operator >(const multiset_impl<T,Options...> & x,const multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675427"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 945 · prototype

```
bool boost::intrusive::operator <=(const multiset_impl<T,Options...> & x,const multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675428"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 948 · prototype

```
bool boost::intrusive::operator >=(const multiset_impl<T,Options...> & x,const multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675429"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 951 · prototype

```
void boost::intrusive::swap(multiset_impl<T,Options...> & x,multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675430"></a>

## boost::intrusive::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1026 · function

```
boost::intrusive::multiset::multiset()
```

AST · строки 1026–1028

```
1027 Инициализирует — : Base()
1028 Пустое тело функции.
```

<a id="sym-1675431"></a>

## boost::intrusive::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1030 · function

```
boost::intrusive::multiset::multiset(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 1030–1032

```
1031 Инициализирует — : Base(cmp, v_traits)
1032 Пустое тело функции.
```

<a id="sym-1675432"></a>

## boost::intrusive::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1035 · function

```
boost::intrusive::multiset::multiset(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 1035–1039

```
1038 Инициализирует — : Base(b, e, cmp, v_traits)
1039 Пустое тело функции.
```

<a id="sym-1675433"></a>

## boost::intrusive::multiset::multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1041 · function

```
boost::intrusive::multiset::multiset(BOOST_RV_REF (multiset)x)
```

AST · строки 1041–1043

```
1042 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
1043 Пустое тело функции.
```

<a id="sym-1675434"></a>

## boost::intrusive::multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1045 · function

```
multiset & boost::intrusive::multiset::operator =(BOOST_RV_REF (multiset)x)
```

Границы Ctags с фрагментами · строки 1045–1046

```
1046 Возвращает static_cast<multiset &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1675435"></a>

## boost::intrusive::multiset::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1049 · function

```
void boost::intrusive::multiset::clone_from(const multiset & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 1049–1050

```
1050 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1675436"></a>

## boost::intrusive::multiset::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1053 · function

```
void boost::intrusive::multiset::clone_from(BOOST_RV_REF (multiset)src,Cloner cloner,Disposer disposer)
```

AST · строки 1053–1054

```
1054 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1675437"></a>

## boost::intrusive::multiset::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1057 · function

```
BOOST_INTRUSIVE_NO_DANGLING multiset & boost::intrusive::multiset::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 1057–1058

```
1058 Возвращает static_cast<multiset &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675438"></a>

## boost::intrusive::multiset::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1061 · function

```
BOOST_INTRUSIVE_NO_DANGLING const multiset & boost::intrusive::multiset::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 1061–1062

```
1062 Возвращает static_cast<const multiset &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675439"></a>

## boost::intrusive::multiset::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1065 · function

```
BOOST_INTRUSIVE_NO_DANGLING multiset & boost::intrusive::multiset::container_from_iterator(iterator it)
```

Границы Ctags · строки 1065–1066

```
1066 Возвращает static_cast<multiset &>(Base::container_from_iterator(it))
```

<a id="sym-1675440"></a>

## boost::intrusive::multiset::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set.hpp, строка 1069 · function

```
BOOST_INTRUSIVE_NO_DANGLING const multiset & boost::intrusive::multiset::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 1069–1070

```
1070 Возвращает static_cast<const multiset &>(Base::container_from_iterator(it))
```

<a id="sym-1675441"></a>

## boost::intrusive::set_base_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 123 · prototype

```
set_base_hook & boost::intrusive::set_base_hook::operator =(const set_base_hook &)
```

Комментарий исходника

```
! <b>Effects</b>: Empty function. The argument is ignored.
!
! <b>Throws</b>: Nothing.
!
! <b>Rationale</b>: Providing an assignment operator
!   makes classes using the hook STL-compliant without forcing the
!   user to do some additional work. \c swap can be used to emulate
!   move-semantics.
```

<a id="sym-1675442"></a>

## boost::intrusive::set_base_hook::~set_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 131 · prototype

```
boost::intrusive::set_base_hook::~set_base_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c normal_link, the destructor does
!   nothing (ie. no code is generated). If link_mode is \c safe_link and the
!   object is stored in a set an assertion is raised. If link_mode is
!   \c auto_unlink and \c is_linked() is true, the node is unlinked.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675443"></a>

## boost::intrusive::set_base_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 145 · prototype

```
void boost::intrusive::set_base_hook::swap_nodes(set_base_hook & other)
```

Комментарий исходника

```
! <b>Effects</b>: Swapping two nodes swaps the position of the elements
!   related to those nodes in one or two containers. That is, if the node
!   this is part of the element e1, the node x is part of the element e2
!   and both elements are included in the containers s1 and s2, then after
!   the swap-operation e1 is in s2 at the position of e2 and e2 is in s1
!   at the position of e1. If one element is not in a container, then
!   after the swap-operation the other element is not in a container.
!   Iterators to e1 and e2 related to those nodes are invalidated.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675444"></a>

## boost::intrusive::set_base_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 154 · prototype

```
bool boost::intrusive::set_base_hook::is_linked() const
```

Комментарий исходника

```
! <b>Precondition</b>: link_mode must be \c safe_link or \c auto_unlink.
!
! <b>Returns</b>: true, if the node belongs to a container, false
!   otherwise. This function can be used to test whether \c set::iterator_to
!   will return a valid iterator.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1675445"></a>

## boost::intrusive::set_base_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 160 · prototype

```
void boost::intrusive::set_base_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675446"></a>

## boost::intrusive::set_member_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 250 · prototype

```
set_member_hook & boost::intrusive::set_member_hook::operator =(const set_member_hook &)
```

Комментарий исходника

```
! <b>Effects</b>: Empty function. The argument is ignored.
!
! <b>Throws</b>: Nothing.
!
! <b>Rationale</b>: Providing an assignment operator
!   makes classes using the hook STL-compliant without forcing the
!   user to do some additional work. \c swap can be used to emulate
!   move-semantics.
```

<a id="sym-1675447"></a>

## boost::intrusive::set_member_hook::~set_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 258 · prototype

```
boost::intrusive::set_member_hook::~set_member_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c normal_link, the destructor does
!   nothing (ie. no code is generated). If link_mode is \c safe_link and the
!   object is stored in a set an assertion is raised. If link_mode is
!   \c auto_unlink and \c is_linked() is true, the node is unlinked.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675448"></a>

## boost::intrusive::set_member_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 272 · prototype

```
void boost::intrusive::set_member_hook::swap_nodes(set_member_hook & other)
```

Комментарий исходника

```
! <b>Effects</b>: Swapping two nodes swaps the position of the elements
!   related to those nodes in one or two containers. That is, if the node
!   this is part of the element e1, the node x is part of the element e2
!   and both elements are included in the containers s1 and s2, then after
!   the swap-operation e1 is in s2 at the position of e2 and e2 is in s1
!   at the position of e1. If one element is not in a container, then
!   after the swap-operation the other element is not in a container.
!   Iterators to e1 and e2 related to those nodes are invalidated.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675449"></a>

## boost::intrusive::set_member_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 281 · prototype

```
bool boost::intrusive::set_member_hook::is_linked() const
```

Комментарий исходника

```
! <b>Precondition</b>: link_mode must be \c safe_link or \c auto_unlink.
!
! <b>Returns</b>: true, if the node belongs to a container, false
!   otherwise. This function can be used to test whether \c set::iterator_to
!   will return a valid iterator.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1675450"></a>

## boost::intrusive::set_member_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/set_hook.hpp, строка 287 · prototype

```
void boost::intrusive::set_member_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675451"></a>

## boost::intrusive::sg_set_impl::sg_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 89 · function

```
boost::intrusive::sg_set_impl::sg_set_impl()
```

AST · строки 89–91

```
90 Инициализирует — : tree_type()
91 Пустое тело функции.
```

<a id="sym-1675452"></a>

## boost::intrusive::sg_set_impl::sg_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 94 · function

```
boost::intrusive::sg_set_impl::sg_set_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 94–96

```
95 Инициализирует — : tree_type(cmp, v_traits)
96 Пустое тело функции.
```

<a id="sym-1675453"></a>

## boost::intrusive::sg_set_impl::sg_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 100 · function

```
boost::intrusive::sg_set_impl::sg_set_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 100–104

```
103 Инициализирует — : tree_type(true, b, e, cmp, v_traits)
104 Пустое тело функции.
```

<a id="sym-1675454"></a>

## boost::intrusive::sg_set_impl::sg_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 107 · function

```
boost::intrusive::sg_set_impl::sg_set_impl(BOOST_RV_REF (sg_set_impl)x)
```

Границы Ctags · строки 107–109

```
109 Пустое тело функции.
```

<a id="sym-1675455"></a>

## boost::intrusive::sg_set_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 112 · function

```
sg_set_impl & boost::intrusive::sg_set_impl::operator =(BOOST_RV_REF (sg_set_impl)x)
```

Границы Ctags · строки 112–113

```
113 Возвращает static_cast<sg_set_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1675456"></a>

## boost::intrusive::sg_set_impl::~sg_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 117 · prototype

```
boost::intrusive::sg_set_impl::~sg_set_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::~sgtree()
```

<a id="sym-1675457"></a>

## boost::intrusive::sg_set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 120 · prototype

```
iterator boost::intrusive::sg_set_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::begin()
```

<a id="sym-1675458"></a>

## boost::intrusive::sg_set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 123 · prototype

```
const_iterator boost::intrusive::sg_set_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::begin()const
```

<a id="sym-1675459"></a>

## boost::intrusive::sg_set_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 126 · prototype

```
const_iterator boost::intrusive::sg_set_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::cbegin()const
```

<a id="sym-1675460"></a>

## boost::intrusive::sg_set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 129 · prototype

```
iterator boost::intrusive::sg_set_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::end()
```

<a id="sym-1675461"></a>

## boost::intrusive::sg_set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 132 · prototype

```
const_iterator boost::intrusive::sg_set_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::end()const
```

<a id="sym-1675462"></a>

## boost::intrusive::sg_set_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 135 · prototype

```
const_iterator boost::intrusive::sg_set_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::cend()const
```

<a id="sym-1675463"></a>

## boost::intrusive::sg_set_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 138 · prototype

```
reverse_iterator boost::intrusive::sg_set_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rbegin()
```

<a id="sym-1675464"></a>

## boost::intrusive::sg_set_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 141 · prototype

```
const_reverse_iterator boost::intrusive::sg_set_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rbegin()const
```

<a id="sym-1675465"></a>

## boost::intrusive::sg_set_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 144 · prototype

```
const_reverse_iterator boost::intrusive::sg_set_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::crbegin()const
```

<a id="sym-1675466"></a>

## boost::intrusive::sg_set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 147 · prototype

```
reverse_iterator boost::intrusive::sg_set_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rend()
```

<a id="sym-1675467"></a>

## boost::intrusive::sg_set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 150 · prototype

```
const_reverse_iterator boost::intrusive::sg_set_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rend()const
```

<a id="sym-1675468"></a>

## boost::intrusive::sg_set_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 153 · prototype

```
const_reverse_iterator boost::intrusive::sg_set_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::crend()const
```

<a id="sym-1675469"></a>

## boost::intrusive::sg_set_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 156 · prototype

```
iterator boost::intrusive::sg_set_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::root()
```

<a id="sym-1675470"></a>

## boost::intrusive::sg_set_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 159 · prototype

```
const_iterator boost::intrusive::sg_set_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::root()const
```

<a id="sym-1675471"></a>

## boost::intrusive::sg_set_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 162 · prototype

```
const_iterator boost::intrusive::sg_set_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::croot()const
```

<a id="sym-1675472"></a>

## boost::intrusive::sg_set_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 165 · prototype

```
sg_set_impl & boost::intrusive::sg_set_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::container_from_end_iterator(iterator)
```

<a id="sym-1675473"></a>

## boost::intrusive::sg_set_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 168 · prototype

```
const sg_set_impl & boost::intrusive::sg_set_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::container_from_end_iterator(const_iterator)
```

<a id="sym-1675474"></a>

## boost::intrusive::sg_set_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 171 · prototype

```
sg_set_impl & boost::intrusive::sg_set_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::container_from_iterator(iterator)
```

<a id="sym-1675475"></a>

## boost::intrusive::sg_set_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 174 · prototype

```
const sg_set_impl & boost::intrusive::sg_set_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::container_from_iterator(const_iterator)
```

<a id="sym-1675476"></a>

## boost::intrusive::sg_set_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 177 · prototype

```
key_compare boost::intrusive::sg_set_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::key_comp()const
```

<a id="sym-1675477"></a>

## boost::intrusive::sg_set_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 180 · prototype

```
value_compare boost::intrusive::sg_set_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::value_comp()const
```

<a id="sym-1675478"></a>

## boost::intrusive::sg_set_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 183 · prototype

```
bool boost::intrusive::sg_set_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::empty()const
```

<a id="sym-1675479"></a>

## boost::intrusive::sg_set_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 186 · prototype

```
size_type boost::intrusive::sg_set_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::size()const
```

<a id="sym-1675480"></a>

## boost::intrusive::sg_set_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 189 · prototype

```
void boost::intrusive::sg_set_impl::swap(sg_set_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::swap
```

<a id="sym-1675481"></a>

## boost::intrusive::sg_set_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 193 · prototype

```
void boost::intrusive::sg_set_impl::clone_from(const sg_set_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::clone_from(const sgtree&,Cloner,Disposer)
```

<a id="sym-1675482"></a>

## boost::intrusive::sg_set_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 203 · function

```
void boost::intrusive::sg_set_impl::clone_from(BOOST_RV_REF (sg_set_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 203–204

```
204 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1675483"></a>

## boost::intrusive::sg_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 207 · function

```
std::pair<iterator,bool> boost::intrusive::sg_set_impl::insert(reference value)
```

Возвращает результат tree_type::insert_unique с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–208

```
208 Возвращает tree_type::insert_unique(value)
```

<a id="sym-1675484"></a>

## boost::intrusive::sg_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 211 · function

```
iterator boost::intrusive::sg_set_impl::insert(const_iterator hint,reference value)
```

Возвращает результат tree_type::insert_unique с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–212

```
212 Возвращает tree_type::insert_unique(hint, value)
```

<a id="sym-1675485"></a>

## boost::intrusive::sg_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 215 · function

```
std::pair<iterator,bool> boost::intrusive::sg_set_impl::insert_check(const key_type & key,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами key, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–217

```
217 Возвращает tree_type::insert_unique_check(key, commit_data)
```

<a id="sym-1675486"></a>

## boost::intrusive::sg_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 220 · function

```
std::pair<iterator,bool> boost::intrusive::sg_set_impl::insert_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами hint, key, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
223 Возвращает tree_type::insert_unique_check(hint, key, commit_data)
```

<a id="sym-1675487"></a>

## boost::intrusive::sg_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 227 · function

```
std::pair<iterator,bool> boost::intrusive::sg_set_impl::insert_check(const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами key, comp, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–229

```
229 Возвращает tree_type::insert_unique_check(key, comp, commit_data)
```

<a id="sym-1675488"></a>

## boost::intrusive::sg_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 233 · function

```
std::pair<iterator,bool> boost::intrusive::sg_set_impl::insert_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами hint, key, comp, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
236 Возвращает tree_type::insert_unique_check(hint, key, comp, commit_data)
```

<a id="sym-1675489"></a>

## boost::intrusive::sg_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 240 · function

```
void boost::intrusive::sg_set_impl::insert(Iterator b,Iterator e)
```

Передаёт управление tree_type::insert_unique с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 240–241

```
241 Вызывает tree_type::insert_unique(b, e)
```

<a id="sym-1675490"></a>

## boost::intrusive::sg_set_impl::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 244 · function

```
iterator boost::intrusive::sg_set_impl::insert_commit(reference value,const insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_commit с аргументами value, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–245

```
245 Возвращает tree_type::insert_unique_commit(value, commit_data)
```

<a id="sym-1675491"></a>

## boost::intrusive::sg_set_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 249 · prototype

```
iterator boost::intrusive::sg_set_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::insert_before
```

<a id="sym-1675492"></a>

## boost::intrusive::sg_set_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 252 · prototype

```
void boost::intrusive::sg_set_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::push_back
```

<a id="sym-1675493"></a>

## boost::intrusive::sg_set_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 255 · prototype

```
void boost::intrusive::sg_set_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::push_front
```

<a id="sym-1675494"></a>

## boost::intrusive::sg_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 258 · prototype

```
iterator boost::intrusive::sg_set_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase(const_iterator)
```

<a id="sym-1675495"></a>

## boost::intrusive::sg_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 261 · prototype

```
iterator boost::intrusive::sg_set_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase(const_iterator,const_iterator)
```

<a id="sym-1675496"></a>

## boost::intrusive::sg_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 264 · prototype

```
size_type boost::intrusive::sg_set_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase(const key_type &)
```

<a id="sym-1675497"></a>

## boost::intrusive::sg_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 268 · prototype

```
size_type boost::intrusive::sg_set_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675498"></a>

## boost::intrusive::sg_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 272 · prototype

```
iterator boost::intrusive::sg_set_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1675499"></a>

## boost::intrusive::sg_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 276 · prototype

```
iterator boost::intrusive::sg_set_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1675500"></a>

## boost::intrusive::sg_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 280 · prototype

```
size_type boost::intrusive::sg_set_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1675501"></a>

## boost::intrusive::sg_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 284 · prototype

```
size_type boost::intrusive::sg_set_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1675502"></a>

## boost::intrusive::sg_set_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 287 · prototype

```
void boost::intrusive::sg_set_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::clear
```

<a id="sym-1675503"></a>

## boost::intrusive::sg_set_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 291 · prototype

```
void boost::intrusive::sg_set_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::clear_and_dispose
```

<a id="sym-1675504"></a>

## boost::intrusive::sg_set_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 296 · function

```
size_type boost::intrusive::sg_set_impl::count(const key_type & key) const
```

AST · строки 296–297

```
297 Возвращает static_cast<size_type>(this->tree_type::find(key) != this->tree_type::cend())
```

<a id="sym-1675505"></a>

## boost::intrusive::sg_set_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 301 · function

```
size_type boost::intrusive::sg_set_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 301–302

```
302 Возвращает static_cast<size_type>(this->tree_type::find(key, comp) != this->tree_type::cend())
```

<a id="sym-1675506"></a>

## boost::intrusive::sg_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 307 · prototype

```
iterator boost::intrusive::sg_set_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::lower_bound(const key_type &)
```

<a id="sym-1675507"></a>

## boost::intrusive::sg_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 311 · prototype

```
iterator boost::intrusive::sg_set_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675508"></a>

## boost::intrusive::sg_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 314 · prototype

```
const_iterator boost::intrusive::sg_set_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::lower_bound(const key_type &)const
```

<a id="sym-1675509"></a>

## boost::intrusive::sg_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 318 · prototype

```
const_iterator boost::intrusive::sg_set_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675510"></a>

## boost::intrusive::sg_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 321 · prototype

```
iterator boost::intrusive::sg_set_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::upper_bound(const key_type &)
```

<a id="sym-1675511"></a>

## boost::intrusive::sg_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 325 · prototype

```
iterator boost::intrusive::sg_set_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675512"></a>

## boost::intrusive::sg_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 328 · prototype

```
const_iterator boost::intrusive::sg_set_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::upper_bound(const key_type &)const
```

<a id="sym-1675513"></a>

## boost::intrusive::sg_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 332 · prototype

```
const_iterator boost::intrusive::sg_set_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675514"></a>

## boost::intrusive::sg_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 335 · prototype

```
iterator boost::intrusive::sg_set_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::find(const key_type &)
```

<a id="sym-1675515"></a>

## boost::intrusive::sg_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 339 · prototype

```
iterator boost::intrusive::sg_set_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675516"></a>

## boost::intrusive::sg_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 342 · prototype

```
const_iterator boost::intrusive::sg_set_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::find(const key_type &)const
```

<a id="sym-1675517"></a>

## boost::intrusive::sg_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 346 · prototype

```
const_iterator boost::intrusive::sg_set_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675518"></a>

## boost::intrusive::sg_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 351 · function

```
std::pair<iterator,iterator> boost::intrusive::sg_set_impl::equal_range(const key_type & key)
```

Возвращает результат this->tree_type::lower_bound_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–352

```
352 Возвращает this->tree_type::lower_bound_range(key)
```

<a id="sym-1675519"></a>

## boost::intrusive::sg_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 356 · function

```
std::pair<iterator,iterator> boost::intrusive::sg_set_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Возвращает результат this->tree_type::equal_range с аргументами key, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–357

```
357 Возвращает this->tree_type::equal_range(key, comp)
```

<a id="sym-1675520"></a>

## boost::intrusive::sg_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 361 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::sg_set_impl::equal_range(const key_type & key) const
```

Возвращает результат this->tree_type::lower_bound_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–362

```
362 Возвращает this->tree_type::lower_bound_range(key)
```

<a id="sym-1675521"></a>

## boost::intrusive::sg_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 367 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::sg_set_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Возвращает результат this->tree_type::equal_range с аргументами key, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–368

```
368 Возвращает this->tree_type::equal_range(key, comp)
```

<a id="sym-1675522"></a>

## boost::intrusive::sg_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 373 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sg_set_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1675523"></a>

## boost::intrusive::sg_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 378 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sg_set_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1675524"></a>

## boost::intrusive::sg_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 383 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sg_set_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675525"></a>

## boost::intrusive::sg_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 387 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sg_set_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1675526"></a>

## boost::intrusive::sg_set_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 391 · prototype

```
iterator boost::intrusive::sg_set_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::s_iterator_to(reference)
```

<a id="sym-1675527"></a>

## boost::intrusive::sg_set_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 394 · prototype

```
const_iterator boost::intrusive::sg_set_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::s_iterator_to(const_reference)
```

<a id="sym-1675528"></a>

## boost::intrusive::sg_set_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 397 · prototype

```
iterator boost::intrusive::sg_set_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::iterator_to(reference)
```

<a id="sym-1675529"></a>

## boost::intrusive::sg_set_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 400 · prototype

```
const_iterator boost::intrusive::sg_set_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::iterator_to(const_reference)const
```

<a id="sym-1675530"></a>

## boost::intrusive::sg_set_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 403 · prototype

```
void boost::intrusive::sg_set_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::init_node(reference)
```

<a id="sym-1675531"></a>

## boost::intrusive::sg_set_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 406 · prototype

```
pointer boost::intrusive::sg_set_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::unlink_leftmost_without_rebalance
```

<a id="sym-1675532"></a>

## boost::intrusive::sg_set_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 409 · prototype

```
void boost::intrusive::sg_set_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::replace_node
```

<a id="sym-1675533"></a>

## boost::intrusive::sg_set_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 412 · prototype

```
void boost::intrusive::sg_set_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::remove_node
```

<a id="sym-1675534"></a>

## boost::intrusive::sg_set_impl::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 415 · prototype

```
void boost::intrusive::sg_set_impl::rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rebalance
```

<a id="sym-1675535"></a>

## boost::intrusive::sg_set_impl::rebalance_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 418 · prototype

```
iterator boost::intrusive::sg_set_impl::rebalance_subtree(iterator root)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rebalance_subtree
```

<a id="sym-1675536"></a>

## boost::intrusive::sg_set_impl::balance_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 421 · prototype

```
float boost::intrusive::sg_set_impl::balance_factor() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::balance_factor()
```

<a id="sym-1675537"></a>

## boost::intrusive::sg_set_impl::balance_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 424 · prototype

```
void boost::intrusive::sg_set_impl::balance_factor(float new_alpha)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::balance_factor(float)
```

<a id="sym-1675538"></a>

## boost::intrusive::sg_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 428 · prototype

```
void boost::intrusive::sg_set_impl::merge(sg_set<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::merge_unique
```

<a id="sym-1675539"></a>

## boost::intrusive::sg_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 432 · prototype

```
void boost::intrusive::sg_set_impl::merge(sg_multiset<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::rbtree::merge_unique
```

<a id="sym-1675540"></a>

## boost::intrusive::sg_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 437 · function

```
void boost::intrusive::sg_set_impl::merge(sg_set_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,FloatingPoint,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_unique с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–438

```
438 Возвращает tree_type::merge_unique(source)
```

<a id="sym-1675541"></a>

## boost::intrusive::sg_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 441 · function

```
void boost::intrusive::sg_set_impl::merge(sg_multiset_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,FloatingPoint,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_unique с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–442

```
442 Возвращает tree_type::merge_unique(source)
```

<a id="sym-1675542"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 450 · prototype

```
bool boost::intrusive::operator !=(const sg_set_impl<T,Options...> & x,const sg_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675543"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 453 · prototype

```
bool boost::intrusive::operator >(const sg_set_impl<T,Options...> & x,const sg_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675544"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 456 · prototype

```
bool boost::intrusive::operator <=(const sg_set_impl<T,Options...> & x,const sg_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675545"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 459 · prototype

```
bool boost::intrusive::operator >=(const sg_set_impl<T,Options...> & x,const sg_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675546"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 462 · prototype

```
void boost::intrusive::swap(sg_set_impl<T,Options...> & x,sg_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675547"></a>

## boost::intrusive::sg_set::sg_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 536 · function

```
boost::intrusive::sg_set::sg_set()
```

AST · строки 536–538

```
537 Инициализирует — : Base()
538 Пустое тело функции.
```

<a id="sym-1675548"></a>

## boost::intrusive::sg_set::sg_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 540 · function

```
boost::intrusive::sg_set::sg_set(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 540–542

```
541 Инициализирует — : Base(cmp, v_traits)
542 Пустое тело функции.
```

<a id="sym-1675549"></a>

## boost::intrusive::sg_set::sg_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 545 · function

```
boost::intrusive::sg_set::sg_set(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 545–549

```
548 Инициализирует — : Base(b, e, cmp, v_traits)
549 Пустое тело функции.
```

<a id="sym-1675550"></a>

## boost::intrusive::sg_set::sg_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 551 · function

```
boost::intrusive::sg_set::sg_set(BOOST_RV_REF (sg_set)x)
```

AST · строки 551–553

```
552 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
553 Пустое тело функции.
```

<a id="sym-1675551"></a>

## boost::intrusive::sg_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 555 · function

```
sg_set & boost::intrusive::sg_set::operator =(BOOST_RV_REF (sg_set)x)
```

Границы Ctags с фрагментами · строки 555–556

```
556 Возвращает static_cast<sg_set &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1675552"></a>

## boost::intrusive::sg_set::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 559 · function

```
void boost::intrusive::sg_set::clone_from(const sg_set & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 559–560

```
560 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1675553"></a>

## boost::intrusive::sg_set::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 563 · function

```
void boost::intrusive::sg_set::clone_from(BOOST_RV_REF (sg_set)src,Cloner cloner,Disposer disposer)
```

AST · строки 563–564

```
564 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1675554"></a>

## boost::intrusive::sg_set::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 567 · function

```
BOOST_INTRUSIVE_NO_DANGLING sg_set & boost::intrusive::sg_set::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 567–568

```
568 Возвращает static_cast<sg_set &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675555"></a>

## boost::intrusive::sg_set::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 571 · function

```
BOOST_INTRUSIVE_NO_DANGLING const sg_set & boost::intrusive::sg_set::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 571–572

```
572 Возвращает static_cast<const sg_set &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675556"></a>

## boost::intrusive::sg_set::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 575 · function

```
BOOST_INTRUSIVE_NO_DANGLING sg_set & boost::intrusive::sg_set::container_from_iterator(iterator it)
```

Границы Ctags · строки 575–576

```
576 Возвращает static_cast<sg_set &>(Base::container_from_iterator(it))
```

<a id="sym-1675557"></a>

## boost::intrusive::sg_set::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 579 · function

```
BOOST_INTRUSIVE_NO_DANGLING const sg_set & boost::intrusive::sg_set::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 579–580

```
580 Возвращает static_cast<const sg_set &>(Base::container_from_iterator(it))
```

<a id="sym-1675558"></a>

## boost::intrusive::sg_multiset_impl::sg_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 641 · function

```
boost::intrusive::sg_multiset_impl::sg_multiset_impl()
```

AST · строки 641–643

```
642 Инициализирует — : tree_type()
643 Пустое тело функции.
```

<a id="sym-1675559"></a>

## boost::intrusive::sg_multiset_impl::sg_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 646 · function

```
boost::intrusive::sg_multiset_impl::sg_multiset_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 646–648

```
647 Инициализирует — : tree_type(cmp, v_traits)
648 Пустое тело функции.
```

<a id="sym-1675560"></a>

## boost::intrusive::sg_multiset_impl::sg_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 652 · function

```
boost::intrusive::sg_multiset_impl::sg_multiset_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 652–656

```
655 Инициализирует — : tree_type(false, b, e, cmp, v_traits)
656 Пустое тело функции.
```

<a id="sym-1675561"></a>

## boost::intrusive::sg_multiset_impl::sg_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 659 · function

```
boost::intrusive::sg_multiset_impl::sg_multiset_impl(BOOST_RV_REF (sg_multiset_impl)x)
```

Границы Ctags · строки 659–661

```
661 Пустое тело функции.
```

<a id="sym-1675562"></a>

## boost::intrusive::sg_multiset_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 664 · function

```
sg_multiset_impl & boost::intrusive::sg_multiset_impl::operator =(BOOST_RV_REF (sg_multiset_impl)x)
```

Границы Ctags · строки 664–665

```
665 Возвращает static_cast<sg_multiset_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1675563"></a>

## boost::intrusive::sg_multiset_impl::~sg_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 669 · prototype

```
boost::intrusive::sg_multiset_impl::~sg_multiset_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::~sgtree()
```

<a id="sym-1675564"></a>

## boost::intrusive::sg_multiset_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 672 · prototype

```
iterator boost::intrusive::sg_multiset_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::begin()
```

<a id="sym-1675565"></a>

## boost::intrusive::sg_multiset_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 675 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::begin()const
```

<a id="sym-1675566"></a>

## boost::intrusive::sg_multiset_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 678 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::cbegin()const
```

<a id="sym-1675567"></a>

## boost::intrusive::sg_multiset_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 681 · prototype

```
iterator boost::intrusive::sg_multiset_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::end()
```

<a id="sym-1675568"></a>

## boost::intrusive::sg_multiset_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 684 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::end()const
```

<a id="sym-1675569"></a>

## boost::intrusive::sg_multiset_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 687 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::cend()const
```

<a id="sym-1675570"></a>

## boost::intrusive::sg_multiset_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 690 · prototype

```
reverse_iterator boost::intrusive::sg_multiset_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rbegin()
```

<a id="sym-1675571"></a>

## boost::intrusive::sg_multiset_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 693 · prototype

```
const_reverse_iterator boost::intrusive::sg_multiset_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rbegin()const
```

<a id="sym-1675572"></a>

## boost::intrusive::sg_multiset_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 696 · prototype

```
const_reverse_iterator boost::intrusive::sg_multiset_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::crbegin()const
```

<a id="sym-1675573"></a>

## boost::intrusive::sg_multiset_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 699 · prototype

```
reverse_iterator boost::intrusive::sg_multiset_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rend()
```

<a id="sym-1675574"></a>

## boost::intrusive::sg_multiset_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 702 · prototype

```
const_reverse_iterator boost::intrusive::sg_multiset_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rend()const
```

<a id="sym-1675575"></a>

## boost::intrusive::sg_multiset_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 705 · prototype

```
const_reverse_iterator boost::intrusive::sg_multiset_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::crend()const
```

<a id="sym-1675576"></a>

## boost::intrusive::sg_multiset_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 708 · prototype

```
iterator boost::intrusive::sg_multiset_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::root()
```

<a id="sym-1675577"></a>

## boost::intrusive::sg_multiset_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 711 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::root()const
```

<a id="sym-1675578"></a>

## boost::intrusive::sg_multiset_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 714 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::croot()const
```

<a id="sym-1675579"></a>

## boost::intrusive::sg_multiset_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 717 · prototype

```
sg_multiset_impl & boost::intrusive::sg_multiset_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::container_from_end_iterator(iterator)
```

<a id="sym-1675580"></a>

## boost::intrusive::sg_multiset_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 720 · prototype

```
const sg_multiset_impl & boost::intrusive::sg_multiset_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::container_from_end_iterator(const_iterator)
```

<a id="sym-1675581"></a>

## boost::intrusive::sg_multiset_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 723 · prototype

```
sg_multiset_impl & boost::intrusive::sg_multiset_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::container_from_iterator(iterator)
```

<a id="sym-1675582"></a>

## boost::intrusive::sg_multiset_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 726 · prototype

```
const sg_multiset_impl & boost::intrusive::sg_multiset_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::container_from_iterator(const_iterator)
```

<a id="sym-1675583"></a>

## boost::intrusive::sg_multiset_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 729 · prototype

```
key_compare boost::intrusive::sg_multiset_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::key_comp()const
```

<a id="sym-1675584"></a>

## boost::intrusive::sg_multiset_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 732 · prototype

```
value_compare boost::intrusive::sg_multiset_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::value_comp()const
```

<a id="sym-1675585"></a>

## boost::intrusive::sg_multiset_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 735 · prototype

```
bool boost::intrusive::sg_multiset_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::empty()const
```

<a id="sym-1675586"></a>

## boost::intrusive::sg_multiset_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 738 · prototype

```
size_type boost::intrusive::sg_multiset_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::size()const
```

<a id="sym-1675587"></a>

## boost::intrusive::sg_multiset_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 741 · prototype

```
void boost::intrusive::sg_multiset_impl::swap(sg_multiset_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::swap
```

<a id="sym-1675588"></a>

## boost::intrusive::sg_multiset_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 745 · prototype

```
void boost::intrusive::sg_multiset_impl::clone_from(const sg_multiset_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::clone_from(const sgtree&,Cloner,Disposer)
```

<a id="sym-1675589"></a>

## boost::intrusive::sg_multiset_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 755 · function

```
void boost::intrusive::sg_multiset_impl::clone_from(BOOST_RV_REF (sg_multiset_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 755–756

```
756 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1675590"></a>

## boost::intrusive::sg_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 759 · function

```
iterator boost::intrusive::sg_multiset_impl::insert(reference value)
```

Возвращает результат tree_type::insert_equal с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–760

```
760 Возвращает tree_type::insert_equal(value)
```

<a id="sym-1675591"></a>

## boost::intrusive::sg_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 763 · function

```
iterator boost::intrusive::sg_multiset_impl::insert(const_iterator hint,reference value)
```

Возвращает результат tree_type::insert_equal с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–764

```
764 Возвращает tree_type::insert_equal(hint, value)
```

<a id="sym-1675592"></a>

## boost::intrusive::sg_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 768 · function

```
void boost::intrusive::sg_multiset_impl::insert(Iterator b,Iterator e)
```

Передаёт управление tree_type::insert_equal с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 768–769

```
769 Вызывает tree_type::insert_equal(b, e)
```

<a id="sym-1675593"></a>

## boost::intrusive::sg_multiset_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 773 · prototype

```
iterator boost::intrusive::sg_multiset_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::insert_before
```

<a id="sym-1675594"></a>

## boost::intrusive::sg_multiset_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 776 · prototype

```
void boost::intrusive::sg_multiset_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::push_back
```

<a id="sym-1675595"></a>

## boost::intrusive::sg_multiset_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 779 · prototype

```
void boost::intrusive::sg_multiset_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::push_front
```

<a id="sym-1675596"></a>

## boost::intrusive::sg_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 782 · prototype

```
iterator boost::intrusive::sg_multiset_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase(const_iterator)
```

<a id="sym-1675597"></a>

## boost::intrusive::sg_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 785 · prototype

```
iterator boost::intrusive::sg_multiset_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase(const_iterator,const_iterator)
```

<a id="sym-1675598"></a>

## boost::intrusive::sg_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 788 · prototype

```
size_type boost::intrusive::sg_multiset_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase(const key_type &)
```

<a id="sym-1675599"></a>

## boost::intrusive::sg_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 792 · prototype

```
size_type boost::intrusive::sg_multiset_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675600"></a>

## boost::intrusive::sg_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 796 · prototype

```
iterator boost::intrusive::sg_multiset_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1675601"></a>

## boost::intrusive::sg_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 800 · prototype

```
iterator boost::intrusive::sg_multiset_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1675602"></a>

## boost::intrusive::sg_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 804 · prototype

```
size_type boost::intrusive::sg_multiset_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1675603"></a>

## boost::intrusive::sg_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 808 · prototype

```
size_type boost::intrusive::sg_multiset_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1675604"></a>

## boost::intrusive::sg_multiset_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 811 · prototype

```
void boost::intrusive::sg_multiset_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::clear
```

<a id="sym-1675605"></a>

## boost::intrusive::sg_multiset_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 815 · prototype

```
void boost::intrusive::sg_multiset_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::clear_and_dispose
```

<a id="sym-1675606"></a>

## boost::intrusive::sg_multiset_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 818 · prototype

```
size_type boost::intrusive::sg_multiset_impl::count(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::count(const key_type &)const
```

<a id="sym-1675607"></a>

## boost::intrusive::sg_multiset_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 822 · prototype

```
size_type boost::intrusive::sg_multiset_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::count(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675608"></a>

## boost::intrusive::sg_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 825 · prototype

```
iterator boost::intrusive::sg_multiset_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::lower_bound(const key_type &)
```

<a id="sym-1675609"></a>

## boost::intrusive::sg_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 829 · prototype

```
iterator boost::intrusive::sg_multiset_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675610"></a>

## boost::intrusive::sg_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 832 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::lower_bound(const key_type &)const
```

<a id="sym-1675611"></a>

## boost::intrusive::sg_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 836 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675612"></a>

## boost::intrusive::sg_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 839 · prototype

```
iterator boost::intrusive::sg_multiset_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::upper_bound(const key_type &)
```

<a id="sym-1675613"></a>

## boost::intrusive::sg_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 843 · prototype

```
iterator boost::intrusive::sg_multiset_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675614"></a>

## boost::intrusive::sg_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 846 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::upper_bound(const key_type &)const
```

<a id="sym-1675615"></a>

## boost::intrusive::sg_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 850 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675616"></a>

## boost::intrusive::sg_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 853 · prototype

```
iterator boost::intrusive::sg_multiset_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::find(const key_type &)
```

<a id="sym-1675617"></a>

## boost::intrusive::sg_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 857 · prototype

```
iterator boost::intrusive::sg_multiset_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675618"></a>

## boost::intrusive::sg_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 860 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::find(const key_type &)const
```

<a id="sym-1675619"></a>

## boost::intrusive::sg_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 864 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675620"></a>

## boost::intrusive::sg_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 867 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sg_multiset_impl::equal_range(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::equal_range(const key_type &)
```

<a id="sym-1675621"></a>

## boost::intrusive::sg_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 871 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sg_multiset_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::equal_range(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675622"></a>

## boost::intrusive::sg_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 875 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sg_multiset_impl::equal_range(const key_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675623"></a>

## boost::intrusive::sg_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 880 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sg_multiset_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675624"></a>

## boost::intrusive::sg_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 883 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sg_multiset_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1675625"></a>

## boost::intrusive::sg_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 888 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sg_multiset_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1675626"></a>

## boost::intrusive::sg_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 893 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sg_multiset_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675627"></a>

## boost::intrusive::sg_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 897 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sg_multiset_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1675628"></a>

## boost::intrusive::sg_multiset_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 901 · prototype

```
iterator boost::intrusive::sg_multiset_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::s_iterator_to(reference)
```

<a id="sym-1675629"></a>

## boost::intrusive::sg_multiset_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 904 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::s_iterator_to(const_reference)
```

<a id="sym-1675630"></a>

## boost::intrusive::sg_multiset_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 907 · prototype

```
iterator boost::intrusive::sg_multiset_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::iterator_to(reference)
```

<a id="sym-1675631"></a>

## boost::intrusive::sg_multiset_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 910 · prototype

```
const_iterator boost::intrusive::sg_multiset_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::iterator_to(const_reference)const
```

<a id="sym-1675632"></a>

## boost::intrusive::sg_multiset_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 913 · prototype

```
void boost::intrusive::sg_multiset_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::init_node(reference)
```

<a id="sym-1675633"></a>

## boost::intrusive::sg_multiset_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 916 · prototype

```
pointer boost::intrusive::sg_multiset_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::unlink_leftmost_without_rebalance
```

<a id="sym-1675634"></a>

## boost::intrusive::sg_multiset_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 919 · prototype

```
void boost::intrusive::sg_multiset_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::replace_node
```

<a id="sym-1675635"></a>

## boost::intrusive::sg_multiset_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 922 · prototype

```
void boost::intrusive::sg_multiset_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::remove_node
```

<a id="sym-1675636"></a>

## boost::intrusive::sg_multiset_impl::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 925 · prototype

```
void boost::intrusive::sg_multiset_impl::rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rebalance
```

<a id="sym-1675637"></a>

## boost::intrusive::sg_multiset_impl::rebalance_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 928 · prototype

```
iterator boost::intrusive::sg_multiset_impl::rebalance_subtree(iterator root)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::rebalance_subtree
```

<a id="sym-1675638"></a>

## boost::intrusive::sg_multiset_impl::balance_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 931 · prototype

```
float boost::intrusive::sg_multiset_impl::balance_factor() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::balance_factor()
```

<a id="sym-1675639"></a>

## boost::intrusive::sg_multiset_impl::balance_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 934 · prototype

```
void boost::intrusive::sg_multiset_impl::balance_factor(float new_alpha)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::sgtree::balance_factor(float)
```

<a id="sym-1675640"></a>

## boost::intrusive::sg_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 938 · prototype

```
void boost::intrusive::sg_multiset_impl::merge(sg_multiset<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::treap::merge_unique
```

<a id="sym-1675641"></a>

## boost::intrusive::sg_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 942 · prototype

```
void boost::intrusive::sg_multiset_impl::merge(sg_set<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::treap::merge_unique
```

<a id="sym-1675642"></a>

## boost::intrusive::sg_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 947 · function

```
void boost::intrusive::sg_multiset_impl::merge(sg_multiset_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,FloatingPoint,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_equal с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–948

```
948 Возвращает tree_type::merge_equal(source)
```

<a id="sym-1675643"></a>

## boost::intrusive::sg_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 951 · function

```
void boost::intrusive::sg_multiset_impl::merge(sg_set_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,FloatingPoint,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_equal с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–952

```
952 Возвращает tree_type::merge_equal(source)
```

<a id="sym-1675644"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 960 · prototype

```
bool boost::intrusive::operator !=(const sg_multiset_impl<T,Options...> & x,const sg_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675645"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 963 · prototype

```
bool boost::intrusive::operator >(const sg_multiset_impl<T,Options...> & x,const sg_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675646"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 966 · prototype

```
bool boost::intrusive::operator <=(const sg_multiset_impl<T,Options...> & x,const sg_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675647"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 969 · prototype

```
bool boost::intrusive::operator >=(const sg_multiset_impl<T,Options...> & x,const sg_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675648"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 972 · prototype

```
void boost::intrusive::swap(sg_multiset_impl<T,Options...> & x,sg_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1675649"></a>

## boost::intrusive::sg_multiset::sg_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1047 · function

```
boost::intrusive::sg_multiset::sg_multiset()
```

AST · строки 1047–1049

```
1048 Инициализирует — : Base()
1049 Пустое тело функции.
```

<a id="sym-1675650"></a>

## boost::intrusive::sg_multiset::sg_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1051 · function

```
boost::intrusive::sg_multiset::sg_multiset(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 1051–1053

```
1052 Инициализирует — : Base(cmp, v_traits)
1053 Пустое тело функции.
```

<a id="sym-1675651"></a>

## boost::intrusive::sg_multiset::sg_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1056 · function

```
boost::intrusive::sg_multiset::sg_multiset(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 1056–1060

```
1059 Инициализирует — : Base(b, e, cmp, v_traits)
1060 Пустое тело функции.
```

<a id="sym-1675652"></a>

## boost::intrusive::sg_multiset::sg_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1062 · function

```
boost::intrusive::sg_multiset::sg_multiset(BOOST_RV_REF (sg_multiset)x)
```

AST · строки 1062–1064

```
1063 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
1064 Пустое тело функции.
```

<a id="sym-1675653"></a>

## boost::intrusive::sg_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1066 · function

```
sg_multiset & boost::intrusive::sg_multiset::operator =(BOOST_RV_REF (sg_multiset)x)
```

Границы Ctags с фрагментами · строки 1066–1067

```
1067 Возвращает static_cast<sg_multiset &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1675654"></a>

## boost::intrusive::sg_multiset::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1070 · function

```
void boost::intrusive::sg_multiset::clone_from(const sg_multiset & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1071

```
1071 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1675655"></a>

## boost::intrusive::sg_multiset::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1074 · function

```
void boost::intrusive::sg_multiset::clone_from(BOOST_RV_REF (sg_multiset)src,Cloner cloner,Disposer disposer)
```

AST · строки 1074–1075

```
1075 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1675656"></a>

## boost::intrusive::sg_multiset::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1078 · function

```
BOOST_INTRUSIVE_NO_DANGLING sg_multiset & boost::intrusive::sg_multiset::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 1078–1079

```
1079 Возвращает static_cast<sg_multiset &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675657"></a>

## boost::intrusive::sg_multiset::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1082 · function

```
BOOST_INTRUSIVE_NO_DANGLING const sg_multiset & boost::intrusive::sg_multiset::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 1082–1083

```
1083 Возвращает static_cast<const sg_multiset &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675658"></a>

## boost::intrusive::sg_multiset::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1086 · function

```
BOOST_INTRUSIVE_NO_DANGLING sg_multiset & boost::intrusive::sg_multiset::container_from_iterator(iterator it)
```

Границы Ctags · строки 1086–1087

```
1087 Возвращает static_cast<sg_multiset &>(Base::container_from_iterator(it))
```

<a id="sym-1675659"></a>

## boost::intrusive::sg_multiset::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sg_set.hpp, строка 1090 · function

```
BOOST_INTRUSIVE_NO_DANGLING const sg_multiset & boost::intrusive::sg_multiset::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 1090–1091

```
1091 Возвращает static_cast<const sg_multiset &>(Base::container_from_iterator(it))
```

<a id="sym-1675660"></a>

## boost::intrusive::detail::calculate_h_sqrt2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 64 · function

```
std::size_t boost::intrusive::detail::calculate_h_sqrt2(std::size_t n)
```

AST · строки 64–68

```
66 Объявляет — std::size_t f_log2 = detail::floor_log2(n);
67 Возвращает (2*f_log2) + static_cast<std::size_t>(n >= detail::sqrt2_pow_2xplus1(f_log2))
```

<a id="sym-1675661"></a>

## boost::intrusive::detail::h_alpha_sqrt2_t::h_alpha_sqrt2_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 72 · function

```
boost::intrusive::detail::h_alpha_sqrt2_t::h_alpha_sqrt2_t(void)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1675662"></a>

## boost::intrusive::detail::h_alpha_sqrt2_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 73 · function

```
std::size_t boost::intrusive::detail::h_alpha_sqrt2_t::operator ()(std::size_t n) const
```

Возвращает результат calculate_h_sqrt2 с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–74

```
74 Возвращает calculate_h_sqrt2(n)
```

<a id="sym-1675663"></a>

## boost::intrusive::detail::alpha_0_75_by_max_size_t::alpha_0_75_by_max_size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 79 · function

```
boost::intrusive::detail::alpha_0_75_by_max_size_t::alpha_0_75_by_max_size_t(void)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1675664"></a>

## boost::intrusive::detail::alpha_0_75_by_max_size_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 81 · function

```
std::size_t boost::intrusive::detail::alpha_0_75_by_max_size_t::operator ()(std::size_t max_tree_size) const
```

AST · строки 81–85

```
83 Объявляет — const std::size_t max_tree_size_limit = ((~std::size_t(0))/std::size_t(3));
84 Возвращает max_tree_size > max_tree_size_limit ? max_tree_size/4*3 : max_tree_size*3/4
```

<a id="sym-1675665"></a>

## boost::intrusive::detail::h_alpha_t::h_alpha_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 96 · function

```
boost::intrusive::detail::h_alpha_t::h_alpha_t(float inv_minus_logalpha)
```

AST · строки 96–98

```
97 Инициализирует — : inv_minus_logalpha_(inv_minus_logalpha)
98 Пустое тело функции.
```

<a id="sym-1675666"></a>

## boost::intrusive::detail::h_alpha_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 100 · function

```
std::size_t boost::intrusive::detail::h_alpha_t::operator ()(std::size_t n) const
```

AST · строки 100–109

```
108 Возвращает static_cast<std::size_t>(detail::fast_log2(float(n))*inv_minus_logalpha_)
```

<a id="sym-1675667"></a>

## boost::intrusive::detail::alpha_by_max_size_t::alpha_by_max_size_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 121 · function

```
boost::intrusive::detail::alpha_by_max_size_t::alpha_by_max_size_t(float alpha)
```

AST · строки 121–123

```
122 Инициализирует — : alpha_(alpha)
123 Пустое тело функции.
```

<a id="sym-1675668"></a>

## boost::intrusive::detail::alpha_by_max_size_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 125 · function

```
float boost::intrusive::detail::alpha_by_max_size_t::operator ()(std::size_t max_tree_size) const
```

AST · строки 125–126

```
126 Возвращает float(max_tree_size)*alpha_
```

<a id="sym-1675669"></a>

## boost::intrusive::detail::alpha_holder::alpha_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 138 · function

```
boost::intrusive::detail::alpha_holder::alpha_holder()
```

AST · строки 138–140

```
139 Инициализирует — : max_tree_size_()
140 Вызывает set_alpha(0.70711f)
```

<a id="sym-1675670"></a>

## boost::intrusive::detail::alpha_holder::get_alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 142 · function

```
float boost::intrusive::detail::alpha_holder::get_alpha() const
```

AST · строки 142–143

```
143 Возвращает alpha_
```

<a id="sym-1675671"></a>

## boost::intrusive::detail::alpha_holder::set_alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 145 · function

```
void boost::intrusive::detail::alpha_holder::set_alpha(float alpha)
```

AST · строки 145–149

```
147 Записывает в alpha_ значение alpha
148 Записывает в inv_minus_logalpha_ значение 1/(-detail::fast_log2(alpha))
```

<a id="sym-1675672"></a>

## boost::intrusive::detail::alpha_holder::get_h_alpha_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 151 · function

```
h_alpha_t boost::intrusive::detail::alpha_holder::get_h_alpha_t() const
```

Возвращает результат h_alpha_t с аргументами inv_minus_logalpha_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–152

```
152 Возвращает h_alpha_t(inv_minus_logalpha_)
```

<a id="sym-1675673"></a>

## boost::intrusive::detail::alpha_holder::get_multiply_by_alpha_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 154 · function

```
multiply_by_alpha_t boost::intrusive::detail::alpha_holder::get_multiply_by_alpha_t() const
```

Возвращает результат multiply_by_alpha_t с аргументами alpha_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–155

```
155 Возвращает multiply_by_alpha_t(alpha_)
```

<a id="sym-1675674"></a>

## boost::intrusive::detail::alpha_holder::get_max_tree_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 157 · function

```
SizeType & boost::intrusive::detail::alpha_holder::get_max_tree_size()
```

Границы Ctags · строки 157–158

```
158 Возвращает max_tree_size_
```

<a id="sym-1675675"></a>

## boost::intrusive::detail::alpha_holder::alpha_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 175 · function

```
boost::intrusive::detail::alpha_holder::alpha_holder()
```

AST · строки 175–177

```
176 Инициализирует — : max_tree_size_()
177 Пустое тело функции.
```

<a id="sym-1675676"></a>

## boost::intrusive::detail::alpha_holder::get_alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 179 · function

```
float boost::intrusive::detail::alpha_holder::get_alpha() const
```

AST · строки 179–180

```
180 Возвращает 0.70710677f
```

<a id="sym-1675677"></a>

## boost::intrusive::detail::alpha_holder::set_alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 182 · function

```
void boost::intrusive::detail::alpha_holder::set_alpha(float)
```

Передаёт управление BOOST_INTRUSIVE_INVARIANT_ASSERT с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(0)
```

<a id="sym-1675678"></a>

## boost::intrusive::detail::alpha_holder::get_h_alpha_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 187 · function

```
h_alpha_t boost::intrusive::detail::alpha_holder::get_h_alpha_t() const
```

Возвращает результат h_alpha_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–188

```
188 Возвращает h_alpha_t()
```

<a id="sym-1675679"></a>

## boost::intrusive::detail::alpha_holder::get_multiply_by_alpha_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 190 · function

```
multiply_by_alpha_t boost::intrusive::detail::alpha_holder::get_multiply_by_alpha_t() const
```

Возвращает результат multiply_by_alpha_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–191

```
191 Возвращает multiply_by_alpha_t()
```

<a id="sym-1675680"></a>

## boost::intrusive::detail::alpha_holder::get_max_tree_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 193 · function

```
SizeType & boost::intrusive::detail::alpha_holder::get_max_tree_size()
```

Границы Ctags · строки 193–194

```
194 Возвращает max_tree_size_
```

<a id="sym-1675681"></a>

## boost::intrusive::sgtree_impl::sgtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 290 · function

```
boost::intrusive::sgtree_impl::sgtree_impl()
```

AST · строки 290–292

```
291 Инициализирует — : tree_type()
292 Пустое тело функции.
```

<a id="sym-1675682"></a>

## boost::intrusive::sgtree_impl::sgtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 295 · function

```
boost::intrusive::sgtree_impl::sgtree_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 295–297

```
296 Инициализирует — : tree_type(cmp, v_traits)
297 Пустое тело функции.
```

<a id="sym-1675683"></a>

## boost::intrusive::sgtree_impl::sgtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 301 · function

```
boost::intrusive::sgtree_impl::sgtree_impl(bool unique,Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 301–310

```
304 Инициализирует — : tree_type(cmp, v_traits)
306 Если (unique)
307   Вызывает this->insert_unique(b, e)
308 Иначе
309   Вызывает this->insert_equal(b, e)
```

<a id="sym-1675684"></a>

## boost::intrusive::sgtree_impl::sgtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 313 · function

```
boost::intrusive::sgtree_impl::sgtree_impl(BOOST_RV_REF (sgtree_impl)x)
```

Границы Ctags · строки 313–315

```
315 Вызывает ::boost::adl_move_swap(this->get_alpha_traits(), x.get_alpha_traits())
```

<a id="sym-1675685"></a>

## boost::intrusive::sgtree_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 318 · function

```
sgtree_impl & boost::intrusive::sgtree_impl::operator =(BOOST_RV_REF (sgtree_impl)x)
```

Границы Ctags · строки 318–322

```
320 Записывает в this->get_alpha_traits() значение x.get_alpha_traits()
321 Возвращает static_cast<sgtree_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1675686"></a>

## boost::intrusive::sgtree_impl::get_alpha_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 327 · function

```
const alpha_traits & boost::intrusive::sgtree_impl::get_alpha_traits() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 327–328

```
328 Возвращает *this
```

<a id="sym-1675687"></a>

## boost::intrusive::sgtree_impl::get_alpha_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 330 · function

```
alpha_traits & boost::intrusive::sgtree_impl::get_alpha_traits()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 330–331

```
331 Возвращает *this
```

<a id="sym-1675688"></a>

## boost::intrusive::sgtree_impl::get_h_alpha_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 333 · function

```
h_alpha_t boost::intrusive::sgtree_impl::get_h_alpha_func() const
```

AST · строки 333–334

```
334 Возвращает this->get_alpha_traits().get_h_alpha_t()
```

<a id="sym-1675689"></a>

## boost::intrusive::sgtree_impl::get_alpha_by_max_size_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 336 · function

```
multiply_by_alpha_t boost::intrusive::sgtree_impl::get_alpha_by_max_size_func() const
```

AST · строки 336–337

```
337 Возвращает this->get_alpha_traits().get_multiply_by_alpha_t()
```

<a id="sym-1675690"></a>

## boost::intrusive::sgtree_impl::~sgtree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 345 · prototype

```
boost::intrusive::sgtree_impl::~sgtree_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::~bstree()
```

<a id="sym-1675691"></a>

## boost::intrusive::sgtree_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 348 · prototype

```
iterator boost::intrusive::sgtree_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()
```

<a id="sym-1675692"></a>

## boost::intrusive::sgtree_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 351 · prototype

```
const_iterator boost::intrusive::sgtree_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()const
```

<a id="sym-1675693"></a>

## boost::intrusive::sgtree_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 354 · prototype

```
const_iterator boost::intrusive::sgtree_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cbegin()const
```

<a id="sym-1675694"></a>

## boost::intrusive::sgtree_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 357 · prototype

```
iterator boost::intrusive::sgtree_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()
```

<a id="sym-1675695"></a>

## boost::intrusive::sgtree_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 360 · prototype

```
const_iterator boost::intrusive::sgtree_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()const
```

<a id="sym-1675696"></a>

## boost::intrusive::sgtree_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 363 · prototype

```
const_iterator boost::intrusive::sgtree_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cend()const
```

<a id="sym-1675697"></a>

## boost::intrusive::sgtree_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 366 · prototype

```
reverse_iterator boost::intrusive::sgtree_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()
```

<a id="sym-1675698"></a>

## boost::intrusive::sgtree_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 369 · prototype

```
const_reverse_iterator boost::intrusive::sgtree_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()const
```

<a id="sym-1675699"></a>

## boost::intrusive::sgtree_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 372 · prototype

```
const_reverse_iterator boost::intrusive::sgtree_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crbegin()const
```

<a id="sym-1675700"></a>

## boost::intrusive::sgtree_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 375 · prototype

```
reverse_iterator boost::intrusive::sgtree_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()
```

<a id="sym-1675701"></a>

## boost::intrusive::sgtree_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 378 · prototype

```
const_reverse_iterator boost::intrusive::sgtree_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()const
```

<a id="sym-1675702"></a>

## boost::intrusive::sgtree_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 381 · prototype

```
const_reverse_iterator boost::intrusive::sgtree_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crend()const
```

<a id="sym-1675703"></a>

## boost::intrusive::sgtree_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 384 · prototype

```
iterator boost::intrusive::sgtree_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()
```

<a id="sym-1675704"></a>

## boost::intrusive::sgtree_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 387 · prototype

```
const_iterator boost::intrusive::sgtree_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()const
```

<a id="sym-1675705"></a>

## boost::intrusive::sgtree_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 390 · prototype

```
const_iterator boost::intrusive::sgtree_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::croot()const
```

<a id="sym-1675706"></a>

## boost::intrusive::sgtree_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 393 · prototype

```
sgtree_impl & boost::intrusive::sgtree_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(iterator)
```

<a id="sym-1675707"></a>

## boost::intrusive::sgtree_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 396 · prototype

```
const sgtree_impl & boost::intrusive::sgtree_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(const_iterator)
```

<a id="sym-1675708"></a>

## boost::intrusive::sgtree_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 399 · prototype

```
sgtree_impl & boost::intrusive::sgtree_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(iterator)
```

<a id="sym-1675709"></a>

## boost::intrusive::sgtree_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 402 · prototype

```
const sgtree_impl & boost::intrusive::sgtree_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(const_iterator)
```

<a id="sym-1675710"></a>

## boost::intrusive::sgtree_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 405 · prototype

```
key_compare boost::intrusive::sgtree_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::key_comp()const
```

<a id="sym-1675711"></a>

## boost::intrusive::sgtree_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 408 · prototype

```
value_compare boost::intrusive::sgtree_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::value_comp()const
```

<a id="sym-1675712"></a>

## boost::intrusive::sgtree_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 411 · prototype

```
bool boost::intrusive::sgtree_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::empty()const
```

<a id="sym-1675713"></a>

## boost::intrusive::sgtree_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 414 · prototype

```
size_type boost::intrusive::sgtree_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::size()const
```

<a id="sym-1675714"></a>

## boost::intrusive::sgtree_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 419 · function

```
void boost::intrusive::sgtree_impl::swap(sgtree_impl & other)
```

AST · строки 419–424

```
422 Вызывает this->tree_type::swap(static_cast<tree_type&>(other))
423 Вызывает ::boost::adl_move_swap(this->get_alpha_traits(), other.get_alpha_traits())
```

<a id="sym-1675715"></a>

## boost::intrusive::sgtree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 429 · function

```
void boost::intrusive::sgtree_impl::clone_from(const sgtree_impl & src,Cloner cloner,Disposer disposer)
```

AST · строки 429–433

```
431 Вызывает tree_type::clone_from(src, cloner, disposer)
432 Записывает в this->get_alpha_traits() значение src.get_alpha_traits()
```

<a id="sym-1675716"></a>

## boost::intrusive::sgtree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 438 · function

```
void boost::intrusive::sgtree_impl::clone_from(BOOST_RV_REF (sgtree_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 438–442

```
440 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
441 Записывает в this->get_alpha_traits() значение ::boost::move(src.get_alpha_traits())
```

<a id="sym-1675717"></a>

## boost::intrusive::sgtree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 445 · function

```
iterator boost::intrusive::sgtree_impl::insert_equal(reference value)
```

AST · строки 445–456

```
447 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
448 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
449 Объявляет — std::size_t max_tree_size = (std::size_t)this->max_tree_size_;
450 Объявляет — node_ptr p = node_algorithms::insert_equal_upper_bound (this->tree_type::header_ptr(), to_insert, this->key_node_comp(this->key_comp()) , (size_type)this->size(), this->get_h_alpha_func(), max_tree_size);
453 Вызывает this->tree_type::sz_traits().increment()
454 Записывает в this->max_tree_size_ значение (size_type)max_tree_size
455 Возвращает iterator(p, this->priv_value_traits_ptr())
```

<a id="sym-1675718"></a>

## boost::intrusive::sgtree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 459 · function

```
iterator boost::intrusive::sgtree_impl::insert_equal(const_iterator hint,reference value)
```

AST · строки 459–470

```
461 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
462 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
463 Объявляет — std::size_t max_tree_size = (std::size_t)this->max_tree_size_;
464 Объявляет — node_ptr p = node_algorithms::insert_equal ( this->tree_type::header_ptr(), hint.pointed_node(), to_insert, this->key_node_comp(this->key_comp()) , (std::size_t)this->size(), this->get_h_alpha_func(), max_tree_size);
467 Вызывает this->tree_type::sz_traits().increment()
468 Записывает в this->max_tree_size_ значение (size_type)max_tree_size
469 Возвращает iterator(p, this->priv_value_traits_ptr())
```

<a id="sym-1675719"></a>

## boost::intrusive::sgtree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 474 · function

```
void boost::intrusive::sgtree_impl::insert_equal(Iterator b,Iterator e)
```

AST · строки 474–479

```
476 Объявляет — iterator iend(this->end());
477 Цикл — for (; b != e; ++b)
478   Вызывает this->insert_equal(iend, *b)
```

<a id="sym-1675720"></a>

## boost::intrusive::sgtree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 482 · function

```
std::pair<iterator,bool> boost::intrusive::sgtree_impl::insert_unique(reference value)
```

AST · строки 482–490

```
484 Объявляет — insert_commit_data commit_data;
485 Объявляет — std::pair<iterator, bool> ret = this->insert_unique_check (key_of_value()(value), this->key_comp(), commit_data);
487 Если (!ret.second)
488   Возвращает ret
489 Возвращает std::pair<iterator, bool> (this->insert_unique_commit(value, commit_data), true)
```

<a id="sym-1675721"></a>

## boost::intrusive::sgtree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 493 · function

```
iterator boost::intrusive::sgtree_impl::insert_unique(const_iterator hint,reference value)
```

AST · строки 493–501

```
495 Объявляет — insert_commit_data commit_data;
496 Объявляет — std::pair<iterator, bool> ret = this->insert_unique_check (hint, key_of_value()(value), this->key_comp(), commit_data);
498 Если (!ret.second)
499   Возвращает ret.first
500 Возвращает this->insert_unique_commit(value, commit_data)
```

<a id="sym-1675722"></a>

## boost::intrusive::sgtree_impl::BOOST_INTRUSIVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 505 · function

```
boost::intrusive::sgtree_impl::BOOST_INTRUSIVE_DOC1ST(std::pair<iterator BOOST_INTRUSIVE_I bool>,typename detail::disable_if_convertible<KeyType BOOST_INTRUSIVE_I const_iterator BOOST_INTRUSIVE_I std::pair<iterator BOOST_INTRUSIVE_I bool>>::type)
```

AST · строки 505–516

```
512 Объявляет — std::pair<node_ptr, bool> ret = node_algorithms::insert_unique_check (this->tree_type::header_ptr(), key, this->key_node_comp(comp), commit_data);
515 Возвращает std::pair<iterator, bool>(iterator(ret.first, this->priv_value_traits_ptr()), ret.second)
```

<a id="sym-1675723"></a>

## boost::intrusive::sgtree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 520 · function

```
std::pair<iterator,bool> boost::intrusive::sgtree_impl::insert_unique_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

AST · строки 520–528

```
524 Объявляет — std::pair<node_ptr, bool> ret = node_algorithms::insert_unique_check (this->tree_type::header_ptr(), hint.pointed_node(), key, this->key_node_comp(comp), commit_data);
527 Возвращает std::pair<iterator, bool>(iterator(ret.first, this->priv_value_traits_ptr()), ret.second)
```

<a id="sym-1675724"></a>

## boost::intrusive::sgtree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 531 · function

```
std::pair<iterator,bool> boost::intrusive::sgtree_impl::insert_unique_check(const key_type & key,insert_commit_data & commit_data)
```

AST · строки 531–533

```
533 Возвращает this->insert_unique_check(key, this->key_comp(), commit_data)
```

<a id="sym-1675725"></a>

## boost::intrusive::sgtree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 536 · function

```
std::pair<iterator,bool> boost::intrusive::sgtree_impl::insert_unique_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

AST · строки 536–538

```
538 Возвращает this->insert_unique_check(hint, key, this->key_comp(), commit_data)
```

<a id="sym-1675726"></a>

## boost::intrusive::sgtree_impl::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 541 · function

```
iterator boost::intrusive::sgtree_impl::insert_unique_commit(reference value,const insert_commit_data & commit_data)
```

AST · строки 541–552

```
543 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
544 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
545 Объявляет — std::size_t max_tree_size = (std::size_t)this->max_tree_size_;
546 Вызывает node_algorithms::insert_unique_commit ( this->tree_type::header_ptr(), to_insert, commit_data , (std::size_t)this->size(), this->get_h_alpha_func(), max_tree_size)
549 Вызывает this->tree_type::sz_traits().increment()
550 Записывает в this->max_tree_size_ значение (size_type)max_tree_size
551 Возвращает iterator(to_insert, this->priv_value_traits_ptr())
```

<a id="sym-1675727"></a>

## boost::intrusive::sgtree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 556 · function

```
void boost::intrusive::sgtree_impl::insert_unique(Iterator b,Iterator e)
```

AST · строки 556–567

```
558 Если (this->empty())
559   Объявляет — iterator iend(this->end());
560   Цикл — for (; b != e; ++b)
561     Вызывает this->insert_unique(iend, *b)
563 Иначе
564   Цикл — for (; b != e; ++b)
565     Вызывает this->insert_unique(*b)
```

<a id="sym-1675728"></a>

## boost::intrusive::sgtree_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 570 · function

```
iterator boost::intrusive::sgtree_impl::insert_before(const_iterator pos,reference value)
```

AST · строки 570–581

```
572 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
573 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
574 Объявляет — std::size_t max_tree_size = (std::size_t)this->max_tree_size_;
575 Объявляет — node_ptr p = node_algorithms::insert_before ( this->tree_type::header_ptr(), pos.pointed_node(), to_insert , (size_type)this->size(), this->get_h_alpha_func(), max_tree_size);
578 Вызывает this->tree_type::sz_traits().increment()
579 Записывает в this->max_tree_size_ значение (size_type)max_tree_size
580 Возвращает iterator(p, this->priv_value_traits_ptr())
```

<a id="sym-1675729"></a>

## boost::intrusive::sgtree_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 584 · function

```
void boost::intrusive::sgtree_impl::push_back(reference value)
```

AST · строки 584–594

```
586 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
587 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
588 Объявляет — std::size_t max_tree_size = (std::size_t)this->max_tree_size_;
589 Вызывает node_algorithms::push_back ( this->tree_type::header_ptr(), to_insert , (size_type)this->size(), this->get_h_alpha_func(), max_tree_size)
592 Вызывает this->tree_type::sz_traits().increment()
593 Записывает в this->max_tree_size_ значение (size_type)max_tree_size
```

<a id="sym-1675730"></a>

## boost::intrusive::sgtree_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 597 · function

```
void boost::intrusive::sgtree_impl::push_front(reference value)
```

AST · строки 597–607

```
599 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
600 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
601 Объявляет — std::size_t max_tree_size = (std::size_t)this->max_tree_size_;
602 Вызывает node_algorithms::push_front ( this->tree_type::header_ptr(), to_insert , (size_type)this->size(), this->get_h_alpha_func(), max_tree_size)
605 Вызывает this->tree_type::sz_traits().increment()
606 Записывает в this->max_tree_size_ значение (size_type)max_tree_size
```

<a id="sym-1675731"></a>

## boost::intrusive::sgtree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 611 · function

```
iterator boost::intrusive::sgtree_impl::erase(const_iterator i)
```

AST с фрагментами · строки 611–626

```
613 Объявляет — const_iterator ret(i);
614 Операция — ++ret
615 Объявляет — node_ptr to_erase(i.pointed_node());
616 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || !node_algorithms::unique(to_erase))
617 Объявляет — std::size_t max_tree_size = this->max_tree_size_;
618 Вызывает node_algorithms::erase ( this->tree_type::header_ptr(), to_erase, (std::size_t)this->size() , max_tree_size, this->get_alpha_by_max_size_func())
621 Записывает в this->max_tree_size_ значение (size_type)max_tree_size
622 Вызывает this->tree_type::sz_traits().decrement()
623 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
624 Вызывает node_algorithms::init(to_erase)
625 Возвращает ret.unconst()
```

<a id="sym-1675732"></a>

## boost::intrusive::sgtree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 629 · function

```
iterator boost::intrusive::sgtree_impl::erase(const_iterator b,const_iterator e)
```

AST · строки 629–630

```
630 Объявляет — size_type n;
630 Возвращает private_erase(b, e, n)
```

<a id="sym-1675733"></a>

## boost::intrusive::sgtree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 633 · function

```
size_type boost::intrusive::sgtree_impl::erase(const key_type & key)
```

AST · строки 633–634

```
634 Возвращает this->erase(key, this->key_comp())
```

<a id="sym-1675734"></a>

## boost::intrusive::sgtree_impl::BOOST_INTRUSIVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 638 · function

```
boost::intrusive::sgtree_impl::BOOST_INTRUSIVE_DOC1ST(size_type,typename detail::disable_if_convertible<KeyTypeKeyCompare BOOST_INTRUSIVE_I const_iterator BOOST_INTRUSIVE_I size_type>::type)
```

Границы Ctags · строки 638–646

```
642 Объявляет — std::pair<iterator,iterator> p = this->equal_range(key, comp);
643 Объявляет — size_type n;
644 Вызывает private_erase(p.first, p.second, n)
645 Возвращает n
```

<a id="sym-1675735"></a>

## boost::intrusive::sgtree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 650 · function

```
iterator boost::intrusive::sgtree_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

AST · строки 650–656

```
652 Объявляет — node_ptr to_erase(i.pointed_node());
653 Объявляет — iterator ret(this->erase(i));
654 Вызывает disposer(this->get_value_traits().to_value_ptr(to_erase))
655 Возвращает ret
```

<a id="sym-1675736"></a>

## boost::intrusive::sgtree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 660 · function

```
iterator boost::intrusive::sgtree_impl::erase_and_dispose(iterator i,Disposer disposer)
```

AST · строки 660–661

```
661 Возвращает this->erase_and_dispose(const_iterator(i), disposer)
```

<a id="sym-1675737"></a>

## boost::intrusive::sgtree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 666 · function

```
iterator boost::intrusive::sgtree_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

AST · строки 666–667

```
667 Объявляет — size_type n;
667 Возвращает private_erase(b, e, n, disposer)
```

<a id="sym-1675738"></a>

## boost::intrusive::sgtree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 671 · function

```
size_type boost::intrusive::sgtree_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

AST · строки 671–677

```
673 Объявляет — std::pair<iterator,iterator> p = this->equal_range(key);
674 Объявляет — size_type n;
675 Вызывает private_erase(p.first, p.second, n, disposer)
676 Возвращает n
```

<a id="sym-1675739"></a>

## boost::intrusive::sgtree_impl::BOOST_INTRUSIVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 681 · function

```
boost::intrusive::sgtree_impl::BOOST_INTRUSIVE_DOC1ST(size_type,typename detail::disable_if_convertible<KeyTypeKeyCompare BOOST_INTRUSIVE_I const_iterator BOOST_INTRUSIVE_I size_type>::type)
```

Границы Ctags · строки 681–689

```
685 Объявляет — std::pair<iterator,iterator> p = this->equal_range(key, comp);
686 Объявляет — size_type n;
687 Вызывает private_erase(p.first, p.second, n, disposer)
688 Возвращает n
```

<a id="sym-1675740"></a>

## boost::intrusive::sgtree_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 692 · function

```
void boost::intrusive::sgtree_impl::clear()
```

Границы Ctags · строки 692–696

```
694 Вызывает tree_type::clear()
695 Записывает в this->max_tree_size_ значение 0
```

<a id="sym-1675741"></a>

## boost::intrusive::sgtree_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 700 · function

```
void boost::intrusive::sgtree_impl::clear_and_dispose(Disposer disposer)
```

AST · строки 700–704

```
702 Вызывает tree_type::clear_and_dispose(disposer)
703 Записывает в this->max_tree_size_ значение 0
```

<a id="sym-1675742"></a>

## boost::intrusive::sgtree_impl::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 708 · prototype

```
void boost::intrusive::sgtree_impl::merge_unique(sgtree<T,Options2...> &)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_unique
```

<a id="sym-1675743"></a>

## boost::intrusive::sgtree_impl::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 711 · function

```
void boost::intrusive::sgtree_impl::merge_unique(sgtree_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,FloatingPoint,HeaderHolder> & source)
```

AST · строки 711–735

```
715 Объявляет — node_ptr it (node_algorithms::begin_node(source.header_ptr())) , itend(node_algorithms::end_node (source.header_ptr()));
718 Цикл с условием — while(it != itend)
719   Объявляет — node_ptr const p(it);
720   Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || !node_algorithms::unique(p))
721   Записывает в it значение node_algorithms::next_node(it)
723   Объявляет — std::size_t max_tree1_size = this->max_tree_size_;
724   Объявляет — std::size_t max_tree2_size = source.get_max_tree_size();
725   Если ( node_algorithms::transfer_unique ( this->header_ptr(), this->key_node_comp(this->key_comp()), this->size(), max_tree1_size , source.header_ptr(), p, source.size(), max_tree2_size , this->get_h_alpha_func(), this->get_alpha_by_max_size_func()) )
729     Записывает в this->max_tree_size_ значение (size_type)max_tree1_size
730     Вызывает this->sz_traits().increment()
731     Записывает в source.get_max_tree_size() значение (size_type)max_tree2_size
732     Вызывает source.sz_traits().decrement()
```

<a id="sym-1675744"></a>

## boost::intrusive::sgtree_impl::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 739 · prototype

```
void boost::intrusive::sgtree_impl::merge_equal(sgtree<T,Options2...> &)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_equal
```

<a id="sym-1675745"></a>

## boost::intrusive::sgtree_impl::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 742 · function

```
void boost::intrusive::sgtree_impl::merge_equal(sgtree_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,FloatingPoint,HeaderHolder> & source)
```

AST · строки 742–764

```
746 Объявляет — node_ptr it (node_algorithms::begin_node(source.header_ptr())) , itend(node_algorithms::end_node (source.header_ptr()));
749 Цикл с условием — while(it != itend)
750   Объявляет — node_ptr const p(it);
751   Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || !node_algorithms::unique(p))
752   Записывает в it значение node_algorithms::next_node(it)
753   Объявляет — std::size_t max_tree1_size = this->max_tree_size_;
754   Объявляет — std::size_t max_tree2_size = source.get_max_tree_size();
755   Вызывает node_algorithms::transfer_equal ( this->header_ptr(), this->key_node_comp(this->key_comp()), this->size(), max_tree1_size , source.header_ptr(), p, source.size(), max_tree2_size , this->get_h_alpha_func(), this->get_alpha_by_max_size_func())
759   Записывает в this->max_tree_size_ значение (size_type)max_tree1_size
760   Вызывает this->sz_traits().increment()
761   Записывает в source.get_max_tree_size() значение (size_type)max_tree2_size
762   Вызывает source.sz_traits().decrement()
```

<a id="sym-1675746"></a>

## boost::intrusive::sgtree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 768 · prototype

```
size_type boost::intrusive::sgtree_impl::count(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::count(const key_type &)const
```

<a id="sym-1675747"></a>

## boost::intrusive::sgtree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 772 · prototype

```
size_type boost::intrusive::sgtree_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::count(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675748"></a>

## boost::intrusive::sgtree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 775 · prototype

```
iterator boost::intrusive::sgtree_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)
```

<a id="sym-1675749"></a>

## boost::intrusive::sgtree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 779 · prototype

```
iterator boost::intrusive::sgtree_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675750"></a>

## boost::intrusive::sgtree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 782 · prototype

```
const_iterator boost::intrusive::sgtree_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)const
```

<a id="sym-1675751"></a>

## boost::intrusive::sgtree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 786 · prototype

```
const_iterator boost::intrusive::sgtree_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675752"></a>

## boost::intrusive::sgtree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 789 · prototype

```
iterator boost::intrusive::sgtree_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)
```

<a id="sym-1675753"></a>

## boost::intrusive::sgtree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 793 · prototype

```
iterator boost::intrusive::sgtree_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675754"></a>

## boost::intrusive::sgtree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 796 · prototype

```
const_iterator boost::intrusive::sgtree_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)const
```

<a id="sym-1675755"></a>

## boost::intrusive::sgtree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 800 · prototype

```
const_iterator boost::intrusive::sgtree_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675756"></a>

## boost::intrusive::sgtree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 803 · prototype

```
iterator boost::intrusive::sgtree_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)
```

<a id="sym-1675757"></a>

## boost::intrusive::sgtree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 807 · prototype

```
iterator boost::intrusive::sgtree_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675758"></a>

## boost::intrusive::sgtree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 810 · prototype

```
const_iterator boost::intrusive::sgtree_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)const
```

<a id="sym-1675759"></a>

## boost::intrusive::sgtree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 814 · prototype

```
const_iterator boost::intrusive::sgtree_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1675760"></a>

## boost::intrusive::sgtree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 817 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sgtree_impl::equal_range(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const key_type &)
```

<a id="sym-1675761"></a>

## boost::intrusive::sgtree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 821 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sgtree_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1675762"></a>

## boost::intrusive::sgtree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 825 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sgtree_impl::equal_range(const key_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675763"></a>

## boost::intrusive::sgtree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 830 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sgtree_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675764"></a>

## boost::intrusive::sgtree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 833 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sgtree_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1675765"></a>

## boost::intrusive::sgtree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 838 · prototype

```
std::pair<iterator,iterator> boost::intrusive::sgtree_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1675766"></a>

## boost::intrusive::sgtree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 843 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sgtree_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1675767"></a>

## boost::intrusive::sgtree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 847 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::sgtree_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1675768"></a>

## boost::intrusive::sgtree_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 851 · prototype

```
iterator boost::intrusive::sgtree_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(reference)
```

<a id="sym-1675769"></a>

## boost::intrusive::sgtree_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 854 · prototype

```
const_iterator boost::intrusive::sgtree_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(const_reference)
```

<a id="sym-1675770"></a>

## boost::intrusive::sgtree_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 857 · prototype

```
iterator boost::intrusive::sgtree_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(reference)
```

<a id="sym-1675771"></a>

## boost::intrusive::sgtree_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 860 · prototype

```
const_iterator boost::intrusive::sgtree_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(const_reference)const
```

<a id="sym-1675772"></a>

## boost::intrusive::sgtree_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 863 · prototype

```
void boost::intrusive::sgtree_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::init_node(reference)
```

<a id="sym-1675773"></a>

## boost::intrusive::sgtree_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 866 · prototype

```
pointer boost::intrusive::sgtree_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::unlink_leftmost_without_rebalance
```

<a id="sym-1675774"></a>

## boost::intrusive::sgtree_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 869 · prototype

```
void boost::intrusive::sgtree_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::replace_node
```

<a id="sym-1675775"></a>

## boost::intrusive::sgtree_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 872 · prototype

```
void boost::intrusive::sgtree_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::remove_node
```

<a id="sym-1675776"></a>

## boost::intrusive::sgtree_impl::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 875 · prototype

```
void boost::intrusive::sgtree_impl::rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rebalance
```

<a id="sym-1675777"></a>

## boost::intrusive::sgtree_impl::rebalance_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 878 · prototype

```
iterator boost::intrusive::sgtree_impl::rebalance_subtree(iterator root)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rebalance_subtree
```

<a id="sym-1675778"></a>

## boost::intrusive::sgtree_impl::balance_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 901 · function

```
float boost::intrusive::sgtree_impl::balance_factor() const
```

AST · строки 901–902

```
902 Возвращает this->get_alpha_traits().get_alpha()
```

<a id="sym-1675779"></a>

## boost::intrusive::sgtree_impl::balance_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 912 · function

```
void boost::intrusive::sgtree_impl::balance_factor(float new_alpha)
```

AST · строки 912–926

```
916 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((floating_point))
917 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT((new_alpha > 0.5f && new_alpha < 1.0f))
918 Если (new_alpha >= 0.5f && new_alpha < 1.0f)
919   Объявляет — float old_alpha = this->get_alpha_traits().get_alpha();
920   Вызывает this->get_alpha_traits().set_alpha(new_alpha)
921   Если (new_alpha < old_alpha)
922     Записывает в this->max_tree_size_ значение this->size()
923     Вызывает this->rebalance()
```

<a id="sym-1675780"></a>

## boost::intrusive::sgtree_impl::private_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 931 · function

```
iterator boost::intrusive::sgtree_impl::private_erase(const_iterator b,const_iterator e,size_type & n,Disposer disposer)
```

AST · строки 931–936

```
933 Цикл — for(n = 0; b != e; ++n)
934   Вызывает this->erase_and_dispose(b++, disposer)
935 Возвращает b.unconst()
```

<a id="sym-1675781"></a>

## boost::intrusive::sgtree_impl::private_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 938 · function

```
iterator boost::intrusive::sgtree_impl::private_erase(const_iterator b,const_iterator e,size_type & n)
```

AST · строки 938–943

```
940 Цикл — for(n = 0; b != e; ++n)
941   Вызывает this->erase(b++)
942 Возвращает b.unconst()
```

<a id="sym-1675782"></a>

## boost::intrusive::sgtree::sgtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1022 · function

```
boost::intrusive::sgtree::sgtree()
```

AST · строки 1022–1024

```
1023 Инициализирует — : Base()
1024 Пустое тело функции.
```

<a id="sym-1675783"></a>

## boost::intrusive::sgtree::sgtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1026 · function

```
boost::intrusive::sgtree::sgtree(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 1026–1028

```
1027 Инициализирует — : Base(cmp, v_traits)
1028 Пустое тело функции.
```

<a id="sym-1675784"></a>

## boost::intrusive::sgtree::sgtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1031 · function

```
boost::intrusive::sgtree::sgtree(bool unique,Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 1031–1035

```
1034 Инициализирует — : Base(unique, b, e, cmp, v_traits)
1035 Пустое тело функции.
```

<a id="sym-1675785"></a>

## boost::intrusive::sgtree::sgtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1037 · function

```
boost::intrusive::sgtree::sgtree(BOOST_RV_REF (sgtree)x)
```

AST · строки 1037–1039

```
1038 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
1039 Пустое тело функции.
```

<a id="sym-1675786"></a>

## boost::intrusive::sgtree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1041 · function

```
sgtree & boost::intrusive::sgtree::operator =(BOOST_RV_REF (sgtree)x)
```

Границы Ctags с фрагментами · строки 1041–1042

```
1042 Возвращает static_cast<sgtree &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1675787"></a>

## boost::intrusive::sgtree::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1045 · function

```
void boost::intrusive::sgtree::clone_from(const sgtree & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 1045–1046

```
1046 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1675788"></a>

## boost::intrusive::sgtree::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1049 · function

```
void boost::intrusive::sgtree::clone_from(BOOST_RV_REF (sgtree)src,Cloner cloner,Disposer disposer)
```

AST · строки 1049–1050

```
1050 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1675789"></a>

## boost::intrusive::sgtree::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1053 · function

```
BOOST_INTRUSIVE_NO_DANGLING sgtree & boost::intrusive::sgtree::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 1053–1054

```
1054 Возвращает static_cast<sgtree &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675790"></a>

## boost::intrusive::sgtree::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1057 · function

```
BOOST_INTRUSIVE_NO_DANGLING const sgtree & boost::intrusive::sgtree::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 1057–1058

```
1058 Возвращает static_cast<const sgtree &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675791"></a>

## boost::intrusive::sgtree::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1061 · function

```
BOOST_INTRUSIVE_NO_DANGLING sgtree & boost::intrusive::sgtree::container_from_iterator(iterator it)
```

Границы Ctags · строки 1061–1062

```
1062 Возвращает static_cast<sgtree &>(Base::container_from_iterator(it))
```

<a id="sym-1675792"></a>

## boost::intrusive::sgtree::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree.hpp, строка 1065 · function

```
BOOST_INTRUSIVE_NO_DANGLING const sgtree & boost::intrusive::sgtree::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 1065–1066

```
1066 Возвращает static_cast<const sgtree &>(Base::container_from_iterator(it))
```

<a id="sym-1675793"></a>

## boost::intrusive::sgtree_algorithms::get_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 89 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::get_header(const_node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::get_header(const_node_ptr)
```

<a id="sym-1675794"></a>

## boost::intrusive::sgtree_algorithms::begin_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 92 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::begin_node(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::begin_node
```

<a id="sym-1675795"></a>

## boost::intrusive::sgtree_algorithms::end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 95 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::end_node(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::end_node
```

<a id="sym-1675796"></a>

## boost::intrusive::sgtree_algorithms::swap_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 98 · prototype

```
void boost::intrusive::sgtree_algorithms::swap_tree(node_ptr header1,node_ptr header2)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::swap_tree
```

<a id="sym-1675797"></a>

## boost::intrusive::sgtree_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 101 · prototype

```
void boost::intrusive::sgtree_algorithms::swap_nodes(node_ptr node1,node_ptr node2)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::swap_nodes(node_ptr,node_ptr)
```

<a id="sym-1675798"></a>

## boost::intrusive::sgtree_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 104 · prototype

```
void boost::intrusive::sgtree_algorithms::swap_nodes(node_ptr node1,node_ptr header1,node_ptr node2,node_ptr header2)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::swap_nodes(node_ptr,node_ptr,node_ptr,node_ptr)
```

<a id="sym-1675799"></a>

## boost::intrusive::sgtree_algorithms::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 107 · prototype

```
void boost::intrusive::sgtree_algorithms::replace_node(node_ptr node_to_be_replaced,node_ptr new_node)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::replace_node(node_ptr,node_ptr)
```

<a id="sym-1675800"></a>

## boost::intrusive::sgtree_algorithms::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 110 · prototype

```
void boost::intrusive::sgtree_algorithms::replace_node(node_ptr node_to_be_replaced,node_ptr header,node_ptr new_node)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::replace_node(node_ptr,node_ptr,node_ptr)
```

<a id="sym-1675801"></a>

## boost::intrusive::sgtree_algorithms::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 116 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::unlink_leftmost_without_rebalance(node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::unlink_leftmost_without_rebalance
```

<a id="sym-1675802"></a>

## boost::intrusive::sgtree_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 119 · prototype

```
bool boost::intrusive::sgtree_algorithms::unique(const_node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::unique(const_node_ptr)
```

<a id="sym-1675803"></a>

## boost::intrusive::sgtree_algorithms::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 122 · prototype

```
std::size_t boost::intrusive::sgtree_algorithms::size(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::size(const_node_ptr)
```

<a id="sym-1675804"></a>

## boost::intrusive::sgtree_algorithms::next_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 125 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::next_node(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::next_node(node_ptr)
```

<a id="sym-1675805"></a>

## boost::intrusive::sgtree_algorithms::prev_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 128 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::prev_node(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::prev_node(node_ptr)
```

<a id="sym-1675806"></a>

## boost::intrusive::sgtree_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 131 · prototype

```
void boost::intrusive::sgtree_algorithms::init(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::init(node_ptr)
```

<a id="sym-1675807"></a>

## boost::intrusive::sgtree_algorithms::init_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 134 · prototype

```
void boost::intrusive::sgtree_algorithms::init_header(node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::init_header(node_ptr)
```

<a id="sym-1675808"></a>

## boost::intrusive::sgtree_algorithms::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 139 · function

```
node_ptr boost::intrusive::sgtree_algorithms::erase(node_ptr header,node_ptr z,std::size_t tree_size,std::size_t & max_tree_size,AlphaByMaxSize alpha_by_maxsize)
```

AST · строки 139–149

```
141 Вызывает bstree_algo::erase(header, z)
142 Операция — --tree_size
143 Если (tree_size > 0 && tree_size < static_cast<std::size_t>(alpha_by_maxsize(max_tree_size)))
145   Вызывает bstree_algo::rebalance(header)
146   Записывает в max_tree_size значение tree_size
148 Возвращает z
```

<a id="sym-1675809"></a>

## boost::intrusive::sgtree_algorithms::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 154 · prototype

```
void boost::intrusive::sgtree_algorithms::clone(const_node_ptr source_header,node_ptr target_header,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::clone(const_node_ptr,node_ptr,Cloner,Disposer)
```

<a id="sym-1675810"></a>

## boost::intrusive::sgtree_algorithms::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 159 · prototype

```
void boost::intrusive::sgtree_algorithms::clear_and_dispose(node_ptr header,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::clear_and_dispose(node_ptr,Disposer)
```

<a id="sym-1675811"></a>

## boost::intrusive::sgtree_algorithms::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 163 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::lower_bound(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::lower_bound(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675812"></a>

## boost::intrusive::sgtree_algorithms::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 168 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::upper_bound(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::upper_bound(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675813"></a>

## boost::intrusive::sgtree_algorithms::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 173 · prototype

```
node_ptr boost::intrusive::sgtree_algorithms::find(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::find(const_node_ptr, const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675814"></a>

## boost::intrusive::sgtree_algorithms::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 178 · prototype

```
std::pair<node_ptr,node_ptr> boost::intrusive::sgtree_algorithms::equal_range(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::equal_range(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675815"></a>

## boost::intrusive::sgtree_algorithms::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 183 · prototype

```
std::pair<node_ptr,node_ptr> boost::intrusive::sgtree_algorithms::bounded_range(const_node_ptr header,const KeyType & lower_key,const KeyType & upper_key,KeyNodePtrCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::bounded_range(const_node_ptr,const KeyType&,const KeyType&,KeyNodePtrCompare,bool,bool)
```

<a id="sym-1675816"></a>

## boost::intrusive::sgtree_algorithms::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 189 · prototype

```
std::size_t boost::intrusive::sgtree_algorithms::count(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::count(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1675817"></a>

## boost::intrusive::sgtree_algorithms::insert_equal_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 195 · function

```
node_ptr boost::intrusive::sgtree_algorithms::insert_equal_upper_bound(node_ptr h,node_ptr new_node,NodePtrCompare comp,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

AST · строки 195–203

```
199 Объявляет — std::size_t depth;
200 Вызывает bstree_algo::insert_equal_upper_bound(h, new_node, comp, &depth)
201 Вызывает rebalance_after_insertion(new_node, depth, tree_size+1, h_alpha, max_tree_size)
202 Возвращает new_node
```

<a id="sym-1675818"></a>

## boost::intrusive::sgtree_algorithms::insert_equal_lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 207 · function

```
node_ptr boost::intrusive::sgtree_algorithms::insert_equal_lower_bound(node_ptr h,node_ptr new_node,NodePtrCompare comp,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

AST · строки 207–215

```
211 Объявляет — std::size_t depth;
212 Вызывает bstree_algo::insert_equal_lower_bound(h, new_node, comp, &depth)
213 Вызывает rebalance_after_insertion(new_node, depth, tree_size+1, h_alpha, max_tree_size)
214 Возвращает new_node
```

<a id="sym-1675819"></a>

## boost::intrusive::sgtree_algorithms::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 219 · function

```
node_ptr boost::intrusive::sgtree_algorithms::insert_equal(node_ptr header,node_ptr hint,node_ptr new_node,NodePtrCompare comp,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

AST · строки 219–227

```
223 Объявляет — std::size_t depth;
224 Вызывает bstree_algo::insert_equal(header, hint, new_node, comp, &depth)
225 Вызывает rebalance_after_insertion(new_node, depth, tree_size+1, h_alpha, max_tree_size)
226 Возвращает new_node
```

<a id="sym-1675820"></a>

## boost::intrusive::sgtree_algorithms::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 231 · function

```
node_ptr boost::intrusive::sgtree_algorithms::insert_before(node_ptr header,node_ptr pos,node_ptr new_node,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

AST · строки 231–239

```
235 Объявляет — std::size_t depth;
236 Вызывает bstree_algo::insert_before(header, pos, new_node, &depth)
237 Вызывает rebalance_after_insertion(new_node, depth, tree_size+1, h_alpha, max_tree_size)
238 Возвращает new_node
```

<a id="sym-1675821"></a>

## boost::intrusive::sgtree_algorithms::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 243 · function

```
void boost::intrusive::sgtree_algorithms::push_back(node_ptr header,node_ptr new_node,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

AST · строки 243–249

```
246 Объявляет — std::size_t depth;
247 Вызывает bstree_algo::push_back(header, new_node, &depth)
248 Вызывает rebalance_after_insertion(new_node, depth, tree_size+1, h_alpha, max_tree_size)
```

<a id="sym-1675822"></a>

## boost::intrusive::sgtree_algorithms::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 253 · function

```
void boost::intrusive::sgtree_algorithms::push_front(node_ptr header,node_ptr new_node,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

AST · строки 253–259

```
256 Объявляет — std::size_t depth;
257 Вызывает bstree_algo::push_front(header, new_node, &depth)
258 Вызывает rebalance_after_insertion(new_node, depth, tree_size+1, h_alpha, max_tree_size)
```

<a id="sym-1675823"></a>

## boost::intrusive::sgtree_algorithms::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 263 · function

```
std::pair<node_ptr,bool> boost::intrusive::sgtree_algorithms::insert_unique_check(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data)
```

AST · строки 263–272

```
267 Объявляет — std::size_t depth;
268 Объявляет — std::pair<node_ptr, bool> ret = bstree_algo::insert_unique_check(header, key, comp, commit_data, &depth);
270 Записывает в commit_data.depth значение depth
271 Возвращает ret
```

<a id="sym-1675824"></a>

## boost::intrusive::sgtree_algorithms::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 276 · function

```
std::pair<node_ptr,bool> boost::intrusive::sgtree_algorithms::insert_unique_check(const_node_ptr header,node_ptr hint,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data)
```

AST · строки 276–286

```
280 Объявляет — std::size_t depth;
281 Объявляет — std::pair<node_ptr, bool> ret = bstree_algo::insert_unique_check (header, hint, key, comp, commit_data, &depth);
284 Записывает в commit_data.depth значение depth
285 Возвращает ret
```

<a id="sym-1675825"></a>

## boost::intrusive::sgtree_algorithms::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 290 · function

```
void boost::intrusive::sgtree_algorithms::insert_unique_commit(node_ptr header,node_ptr new_value,const insert_commit_data & commit_data,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

Возвращает результат insert_commit с аргументами header, new_value, commit_data, tree_size, h_alpha, max_tree_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
293 Возвращает insert_commit(header, new_value, commit_data, tree_size, h_alpha, max_tree_size)
```

<a id="sym-1675826"></a>

## boost::intrusive::sgtree_algorithms::transfer_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 297 · function

```
bool boost::intrusive::sgtree_algorithms::transfer_unique(node_ptr header1,NodePtrCompare comp,std::size_t tree1_size,std::size_t & max_tree1_size,node_ptr header2,node_ptr z,std::size_t tree2_size,std::size_t & max_tree2_size,H_Alpha h_alpha,AlphaByMaxSize alpha_by_maxsize)
```

AST · строки 297–309

```
302 Объявляет — insert_commit_data commit_data;
303 Объявляет — bool const transferable = insert_unique_check(header1, z, comp, commit_data).second;
304 Если (transferable)
305   Вызывает erase(header2, z, tree2_size, max_tree2_size, alpha_by_maxsize)
306   Вызывает insert_commit(header1, z, commit_data, tree1_size, h_alpha, max_tree1_size)
308 Возвращает transferable
```

<a id="sym-1675827"></a>

## boost::intrusive::sgtree_algorithms::transfer_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 313 · function

```
void boost::intrusive::sgtree_algorithms::transfer_equal(node_ptr header1,NodePtrCompare comp,std::size_t tree1_size,std::size_t & max_tree1_size,node_ptr header2,node_ptr z,std::size_t tree2_size,std::size_t & max_tree2_size,H_Alpha h_alpha,AlphaByMaxSize alpha_by_maxsize)
```

AST · строки 313–322

```
318 Объявляет — insert_commit_data commit_data;
319 Вызывает insert_equal_upper_bound_check(header1, z, comp, commit_data)
320 Вызывает erase(header2, z, tree2_size, max_tree2_size, alpha_by_maxsize)
321 Вызывает insert_commit(header1, z, commit_data, tree1_size, h_alpha, max_tree1_size)
```

<a id="sym-1675828"></a>

## boost::intrusive::sgtree_algorithms::is_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 326 · prototype

```
bool boost::intrusive::sgtree_algorithms::is_header(const_node_ptr p)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::is_header
```

<a id="sym-1675829"></a>

## boost::intrusive::sgtree_algorithms::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 329 · prototype

```
void boost::intrusive::sgtree_algorithms::rebalance(node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::is_header
```

<a id="sym-1675830"></a>

## boost::intrusive::sgtree_algorithms::insert_equal_upper_bound_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 339 · function

```
void boost::intrusive::sgtree_algorithms::insert_equal_upper_bound_check(node_ptr header,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data)
```

AST · строки 339–346

```
343 Объявляет — std::size_t depth;
344 Вызывает bstree_algo::insert_equal_upper_bound_check(header, key, comp, commit_data, &depth)
345 Записывает в commit_data.depth значение depth
```

<a id="sym-1675831"></a>

## boost::intrusive::sgtree_algorithms::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 349 · function

```
void boost::intrusive::sgtree_algorithms::insert_commit(node_ptr header,node_ptr new_value,const insert_commit_data & commit_data,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

AST · строки 349–355

```
353 Вызывает bstree_algo::insert_unique_commit(header, new_value, commit_data)
354 Вызывает rebalance_after_insertion(new_value, commit_data.depth, tree_size+1, h_alpha, max_tree_size)
```

<a id="sym-1675832"></a>

## boost::intrusive::sgtree_algorithms::rebalance_after_insertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/sgtree_algorithms.hpp, строка 358 · function

```
void boost::intrusive::sgtree_algorithms::rebalance_after_insertion(node_ptr x,std::size_t depth,std::size_t tree_size,H_Alpha h_alpha,std::size_t & max_tree_size)
```

AST · строки 358–395

```
362 Если (tree_size > max_tree_size)
363   Записывает в max_tree_size значение tree_size
365 Если (tree_size > 2 && //Nothing to do with only the root //Check if the root node is unbalanced //Scapegoat paper depth counts root depth as zero and "depth" counts root as 1, //but since "depth" is the depth of the ancestor of x, i == depth depth > h_alpha(tree_size))
377   Объявляет — node_ptr s = x;
378   Объявляет — std::size_t size = 1;
379   Цикл — for(std::size_t ancestor = 1; ancestor != depth; ++ancestor)
380     Объявляет — const node_ptr s_parent = NodeTraits::get_parent(s);
381     Объявляет — const node_ptr s_parent_left = NodeTraits::get_left(s_parent);
383     Объявляет — const node_ptr s_sibling = s_parent_left == s ? NodeTraits::get_right(s_parent) : s_parent_left;
384     Обновляет size операцией += с 1 + bstree_algo::subtree_size(s_sibling)
385     Записывает в s значение s_parent
386     Если (ancestor > h_alpha(size))
387       Вызывает bstree_algo::rebalance_subtree(s)
388       Завершает вызов без значения
392   Записывает в max_tree_size значение tree_size
393   Вызывает bstree_algo::rebalance_subtree(NodeTraits::get_parent(s))
```

<a id="sym-1675833"></a>

## boost::intrusive::slist_impl::BOOST_MOVABLE_BUT_NOT_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 163 · prototype

```
boost::intrusive::slist_impl::BOOST_MOVABLE_BUT_NOT_COPYABLE(slist_impl) const
```

[Одноимённые определения макроса](macros.md#macro-105)

Комментарий исходника

```
noncopyable
```

<a id="sym-1675834"></a>

## boost::intrusive::slist_impl::get_end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 174 · function

```
node_ptr boost::intrusive::slist_impl::get_end_node()
```

AST · строки 174–175

```
175 Возвращает node_algorithms::end_node(this->get_root_node())
```

<a id="sym-1675835"></a>

## boost::intrusive::slist_impl::get_end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 177 · function

```
const_node_ptr boost::intrusive::slist_impl::get_end_node() const
```

AST · строки 177–178

```
178 Возвращает node_algorithms::end_node(this->get_root_node())
```

<a id="sym-1675836"></a>

## boost::intrusive::slist_impl::get_root_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 180 · function

```
node_ptr boost::intrusive::slist_impl::get_root_node()
```

Возвращает результат data_.root_plus_size_.header_holder_.get_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–181

```
181 Возвращает data_.root_plus_size_.header_holder_.get_node()
```

<a id="sym-1675837"></a>

## boost::intrusive::slist_impl::get_root_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 183 · function

```
const_node_ptr boost::intrusive::slist_impl::get_root_node() const
```

Возвращает результат data_.root_plus_size_.header_holder_.get_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–184

```
184 Возвращает data_.root_plus_size_.header_holder_.get_node()
```

<a id="sym-1675838"></a>

## boost::intrusive::slist_impl::get_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 186 · function

```
node_ptr boost::intrusive::slist_impl::get_last_node()
```

AST · строки 186–187

```
187 Возвращает this->get_last_node(detail::bool_<cache_last>())
```

<a id="sym-1675839"></a>

## boost::intrusive::slist_impl::get_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 189 · function

```
const_node_ptr boost::intrusive::slist_impl::get_last_node() const
```

AST · строки 189–190

```
190 Возвращает this->get_last_node(detail::bool_<cache_last>())
```

<a id="sym-1675840"></a>

## boost::intrusive::slist_impl::set_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 192 · function

```
void boost::intrusive::slist_impl::set_last_node(node_ptr n)
```

AST · строки 192–193

```
193 Возвращает this->set_last_node(n, detail::bool_<cache_last>())
```

<a id="sym-1675841"></a>

## boost::intrusive::slist_impl::get_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 195 · function

```
node_ptr boost::intrusive::slist_impl::get_last_node(detail::bool_<false>)
```

AST · строки 195–200

```
198 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(cache_last)
199 Возвращает node_ptr()
```

<a id="sym-1675842"></a>

## boost::intrusive::slist_impl::set_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 202 · function

```
void boost::intrusive::slist_impl::set_last_node(node_ptr,detail::bool_<false>)
```

Передаёт управление BOOST_INTRUSIVE_INVARIANT_ASSERT с аргументами cache_last. Сам вызов записан как отдельная инструкция.

AST · строки 202–206

```
205 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(cache_last)
```

<a id="sym-1675843"></a>

## boost::intrusive::slist_impl::get_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 208 · function

```
node_ptr boost::intrusive::slist_impl::get_last_node(detail::bool_<true>)
```

Возвращает результат node_ptr с аргументами data_.root_plus_size_.last_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–209

```
209 Возвращает node_ptr(data_.root_plus_size_.last_)
```

<a id="sym-1675844"></a>

## boost::intrusive::slist_impl::get_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 211 · function

```
const_node_ptr boost::intrusive::slist_impl::get_last_node(detail::bool_<true>) const
```

Возвращает результат const_node_ptr с аргументами data_.root_plus_size_.last_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–212

```
212 Возвращает const_node_ptr(data_.root_plus_size_.last_)
```

<a id="sym-1675845"></a>

## boost::intrusive::slist_impl::set_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 214 · function

```
void boost::intrusive::slist_impl::set_last_node(node_ptr n,detail::bool_<true>)
```

Выполняет присваивание data_.root_plus_size_.last_ из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–215

```
215 Записывает в data_.root_plus_size_.last_ значение n
```

<a id="sym-1675846"></a>

## boost::intrusive::slist_impl::set_default_constructed_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 217 · function

```
void boost::intrusive::slist_impl::set_default_constructed_state()
```

AST · строки 217–224

```
219 Вызывает node_algorithms::init_header(this->get_root_node())
220 Вызывает this->priv_size_traits().set_size(size_type(0))
221 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
```

<a id="sym-1675847"></a>

## boost::intrusive::slist_impl::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 236 · function

```
boost::intrusive::slist_impl::data_t::data_t(const value_traits & val_traits)
```

AST · строки 236–238

```
237 Инициализирует — : value_traits(val_traits)
238 Пустое тело функции.
```

<a id="sym-1675848"></a>

## boost::intrusive::slist_impl::priv_size_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 243 · function

```
size_traits & boost::intrusive::slist_impl::priv_size_traits()
```

Границы Ctags · строки 243–244

```
244 Возвращает data_.root_plus_size_
```

<a id="sym-1675849"></a>

## boost::intrusive::slist_impl::priv_size_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 246 · function

```
const size_traits & boost::intrusive::slist_impl::priv_size_traits() const
```

Границы Ctags · строки 246–247

```
247 Возвращает data_.root_plus_size_
```

<a id="sym-1675850"></a>

## boost::intrusive::slist_impl::priv_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 249 · function

```
const value_traits & boost::intrusive::slist_impl::priv_value_traits() const
```

Границы Ctags · строки 249–250

```
250 Возвращает data_
```

<a id="sym-1675851"></a>

## boost::intrusive::slist_impl::priv_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 252 · function

```
value_traits & boost::intrusive::slist_impl::priv_value_traits()
```

Границы Ctags · строки 252–253

```
253 Возвращает data_
```

<a id="sym-1675852"></a>

## boost::intrusive::slist_impl::priv_value_traits_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 258 · function

```
const_value_traits_ptr boost::intrusive::slist_impl::priv_value_traits_ptr() const
```

AST · строки 258–259

```
259 Возвращает pointer_traits<const_value_traits_ptr>::pointer_to(this->priv_value_traits())
```

<a id="sym-1675853"></a>

## boost::intrusive::slist_impl::slist_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 282 · function

```
boost::intrusive::slist_impl::slist_impl(node_ptr f,node_ptr before_l,size_type n,const value_traits & v_traits=value_traits ())
```

AST · строки 282–297

```
284 Инициализирует — : data_(v_traits)
286 Если (n)
287   Вызывает this->priv_size_traits().set_size(n)
288   Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
291   Вызывает node_traits::set_next(this->get_root_node(), f)
292   Вызывает node_traits::set_next(before_l, this->get_end_node())
294 Иначе
295   Вызывает this->set_default_constructed_state()
```

<a id="sym-1675854"></a>

## boost::intrusive::slist_impl::slist_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 307 · function

```
boost::intrusive::slist_impl::slist_impl()
```

AST · строки 307–309

```
308 Инициализирует — : data_(value_traits())
309 Вызывает this->set_default_constructed_state()
```

<a id="sym-1675855"></a>

## boost::intrusive::slist_impl::slist_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 317 · function

```
boost::intrusive::slist_impl::slist_impl(const value_traits & v_traits)
```

AST · строки 317–319

```
318 Инициализирует — : data_(v_traits)
319 Вызывает this->set_default_constructed_state()
```

<a id="sym-1675856"></a>

## boost::intrusive::slist_impl::slist_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 330 · function

```
boost::intrusive::slist_impl::slist_impl(Iterator b,Iterator e,const value_traits & v_traits=value_traits ())
```

AST · строки 330–336

```
331 Инициализирует — : data_(v_traits)
333 Вызывает this->set_default_constructed_state()
335 Вызывает this->insert_after(this->cbefore_begin(), b, e)
```

<a id="sym-1675857"></a>

## boost::intrusive::slist_impl::slist_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 347 · function

```
boost::intrusive::slist_impl::slist_impl(BOOST_RV_REF (slist_impl)x)
```

Границы Ctags · строки 347–353

```
350 Вызывает this->set_default_constructed_state()
352 Вызывает this->swap(x)
```

<a id="sym-1675858"></a>

## boost::intrusive::slist_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 357 · function

```
slist_impl & boost::intrusive::slist_impl::operator =(BOOST_RV_REF (slist_impl)x)
```

Границы Ctags · строки 357–358

```
358 Вызывает this->swap(x)
358 Возвращает *this
```

<a id="sym-1675859"></a>

## boost::intrusive::slist_impl::~slist_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 369 · function

```
boost::intrusive::slist_impl::~slist_impl()
```

AST · строки 369–375

```
371 Вложенное определение — BOOST_IF_CONSTEXPR(is_safe_autounlink<ValueTraits::link_mode>::value){
```

<a id="sym-1675860"></a>

## boost::intrusive::slist_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 385 · function

```
void boost::intrusive::slist_impl::clear()
```

Границы Ctags с фрагментами · строки 385–393

```
387 Вложенное определение — BOOST_IF_CONSTEXPR(safemode_or_autounlink){
390 Операция — else{ this->set_default_constructed_state(); }
```

<a id="sym-1675861"></a>

## boost::intrusive::slist_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 406 · function

```
void boost::intrusive::slist_impl::clear_and_dispose(Disposer disposer)
```

AST · строки 406–413

```
408 Вызывает node_algorithms::detach_and_dispose ( this->get_root_node() , detail::node_disposer<Disposer, value_traits, CommonSListAlgorithms> (disposer, &this->priv_value_traits()) )
412 Вызывает this->set_default_constructed_state()
```

<a id="sym-1675862"></a>

## boost::intrusive::slist_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 425 · function

```
void boost::intrusive::slist_impl::push_front(reference value)
```

AST · строки 425–436

```
427 Объявляет — node_ptr to_insert = priv_value_traits().to_node_ptr(value);
428 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::inited(to_insert))
429 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
434 Вызывает node_algorithms::link_after(this->get_root_node(), to_insert)
435 Вызывает this->priv_size_traits().increment()
```

<a id="sym-1675863"></a>

## boost::intrusive::slist_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 449 · function

```
void boost::intrusive::slist_impl::push_back(reference value)
```

AST · строки 449–459

```
451 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((cache_last))
452 Объявляет — node_ptr n = priv_value_traits().to_node_ptr(value);
453 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::inited(n))
454 Вызывает node_algorithms::link_after(this->get_last_node(), n)
455 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
458 Вызывает this->priv_size_traits().increment()
```

<a id="sym-1675864"></a>

## boost::intrusive::slist_impl::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 469 · function

```
void boost::intrusive::slist_impl::pop_front()
```

Границы Ctags · строки 469–470

```
470 Возвращает this->pop_front_and_dispose(detail::null_disposer())
```

<a id="sym-1675865"></a>

## boost::intrusive::slist_impl::pop_front_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 483 · function

```
void boost::intrusive::slist_impl::pop_front_and_dispose(Disposer disposer)
```

AST с фрагментами · строки 483–496

```
485 Объявляет — node_ptr to_erase = node_traits::get_next(this->get_root_node());
486 Вызывает node_algorithms::unlink_after(this->get_root_node())
487 Вызывает this->priv_size_traits().decrement()
488 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
489 Вызывает node_algorithms::init(to_erase)
490 Вызывает disposer(priv_value_traits().to_value_ptr(to_erase))
491 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
```

<a id="sym-1675866"></a>

## boost::intrusive::slist_impl::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 503 · function

```
reference boost::intrusive::slist_impl::front()
```

Границы Ctags · строки 503–504

```
504 Возвращает *this->priv_value_traits().to_value_ptr(node_traits::get_next(this->get_root_node()))
```

<a id="sym-1675867"></a>

## boost::intrusive::slist_impl::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 511 · function

```
const_reference boost::intrusive::slist_impl::front() const
```

Границы Ctags · строки 511–512

```
512 Возвращает *this->priv_value_traits().to_value_ptr(detail::uncast(node_traits::get_next(this->get_root_node())))
```

<a id="sym-1675868"></a>

## boost::intrusive::slist_impl::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 522 · function

```
reference boost::intrusive::slist_impl::back()
```

Границы Ctags · строки 522–526

```
524 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((cache_last))
525 Возвращает *this->priv_value_traits().to_value_ptr(this->get_last_node())
```

<a id="sym-1675869"></a>

## boost::intrusive::slist_impl::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 536 · function

```
const_reference boost::intrusive::slist_impl::back() const
```

Границы Ctags · строки 536–540

```
538 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((cache_last))
539 Возвращает *this->priv_value_traits().to_value_ptr(this->get_last_node())
```

<a id="sym-1675870"></a>

## boost::intrusive::slist_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 547 · function

```
iterator boost::intrusive::slist_impl::begin()
```

Границы Ctags · строки 547–548

```
548 Возвращает iterator (node_traits::get_next(this->get_root_node()), this->priv_value_traits_ptr())
```

<a id="sym-1675871"></a>

## boost::intrusive::slist_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 555 · function

```
const_iterator boost::intrusive::slist_impl::begin() const
```

Границы Ctags · строки 555–556

```
556 Возвращает const_iterator (node_traits::get_next(this->get_root_node()), this->priv_value_traits_ptr())
```

<a id="sym-1675872"></a>

## boost::intrusive::slist_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 563 · function

```
const_iterator boost::intrusive::slist_impl::cbegin() const
```

AST · строки 563–564

```
564 Возвращает const_iterator(node_traits::get_next(this->get_root_node()), this->priv_value_traits_ptr())
```

<a id="sym-1675873"></a>

## boost::intrusive::slist_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 571 · function

```
iterator boost::intrusive::slist_impl::end()
```

Границы Ctags · строки 571–572

```
572 Возвращает iterator(this->get_end_node(), this->priv_value_traits_ptr())
```

<a id="sym-1675874"></a>

## boost::intrusive::slist_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 579 · function

```
const_iterator boost::intrusive::slist_impl::end() const
```

Границы Ctags · строки 579–580

```
580 Возвращает const_iterator(detail::uncast(this->get_end_node()), this->priv_value_traits_ptr())
```

<a id="sym-1675875"></a>

## boost::intrusive::slist_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 587 · function

```
const_iterator boost::intrusive::slist_impl::cend() const
```

Возвращает результат this->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 587–588

```
588 Возвращает this->end()
```

<a id="sym-1675876"></a>

## boost::intrusive::slist_impl::before_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 596 · function

```
iterator boost::intrusive::slist_impl::before_begin()
```

AST · строки 596–597

```
597 Возвращает iterator(this->get_root_node(), this->priv_value_traits_ptr())
```

<a id="sym-1675877"></a>

## boost::intrusive::slist_impl::before_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 605 · function

```
const_iterator boost::intrusive::slist_impl::before_begin() const
```

AST · строки 605–606

```
606 Возвращает const_iterator(detail::uncast(this->get_root_node()), this->priv_value_traits_ptr())
```

<a id="sym-1675878"></a>

## boost::intrusive::slist_impl::cbefore_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 614 · function

```
const_iterator boost::intrusive::slist_impl::cbefore_begin() const
```

Возвращает результат this->before_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–615

```
615 Возвращает this->before_begin()
```

<a id="sym-1675879"></a>

## boost::intrusive::slist_impl::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 624 · function

```
iterator boost::intrusive::slist_impl::last()
```

Границы Ctags · строки 624–629

```
627 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(cache_last)
628 Возвращает iterator (this->get_last_node(), this->priv_value_traits_ptr())
```

<a id="sym-1675880"></a>

## boost::intrusive::slist_impl::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 638 · function

```
const_iterator boost::intrusive::slist_impl::last() const
```

Границы Ctags · строки 638–643

```
641 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(cache_last)
642 Возвращает const_iterator (this->get_last_node(), this->priv_value_traits_ptr())
```

<a id="sym-1675881"></a>

## boost::intrusive::slist_impl::clast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 652 · function

```
const_iterator boost::intrusive::slist_impl::clast() const
```

Границы Ctags · строки 652–653

```
653 Возвращает const_iterator(this->get_last_node(), this->priv_value_traits_ptr())
```

<a id="sym-1675882"></a>

## boost::intrusive::slist_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 664 · function

```
BOOST_INTRUSIVE_NO_DANGLING slist_impl & boost::intrusive::slist_impl::container_from_end_iterator(iterator end_iterator)
```

Возвращает результат slist_impl::priv_container_from_end_iterator с аргументами end_iterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 664–665

```
665 Возвращает slist_impl::priv_container_from_end_iterator(end_iterator)
```

<a id="sym-1675883"></a>

## boost::intrusive::slist_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 676 · function

```
BOOST_INTRUSIVE_NO_DANGLING const slist_impl & boost::intrusive::slist_impl::container_from_end_iterator(const_iterator end_iterator)
```

Возвращает результат slist_impl::priv_container_from_end_iterator с аргументами end_iterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 676–677

```
677 Возвращает slist_impl::priv_container_from_end_iterator(end_iterator)
```

<a id="sym-1675884"></a>

## boost::intrusive::slist_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 687 · function

```
size_type boost::intrusive::slist_impl::size() const
```

Границы Ctags с фрагментами · строки 687–693

```
689 Вызывает BOOST_IF_CONSTEXPR(constant_time_size)
690 Возвращает this->priv_size_traits().get_size()
691 Объявляет — else return node_algorithms::count(this->get_root_node())
692 Операция — - 1
```

<a id="sym-1675885"></a>

## boost::intrusive::slist_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 702 · function

```
bool boost::intrusive::slist_impl::empty() const
```

Границы Ctags · строки 702–703

```
703 Возвращает node_algorithms::is_empty(this->get_root_node())
```

<a id="sym-1675886"></a>

## boost::intrusive::slist_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 713 · function

```
void boost::intrusive::slist_impl::swap(slist_impl & other)
```

AST с фрагментами · строки 713–722

```
715 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
718 Операция — else{ this->priv_swap_lists(this->get_root_node(), other.get_root_node(), detail::bool_<linear>())
```

<a id="sym-1675887"></a>

## boost::intrusive::slist_impl::shift_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 733 · function

```
void boost::intrusive::slist_impl::shift_backwards(size_type n=1)
```

AST · строки 733–734

```
734 Вызывает this->priv_shift_backwards(n, detail::bool_<linear>())
```

<a id="sym-1675888"></a>

## boost::intrusive::slist_impl::shift_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 745 · function

```
void boost::intrusive::slist_impl::shift_forward(size_type n=1)
```

AST · строки 745–746

```
746 Вызывает this->priv_shift_forward(n, detail::bool_<linear>())
```

<a id="sym-1675889"></a>

## boost::intrusive::slist_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 763 · function

```
void boost::intrusive::slist_impl::clone_from(const slist_impl & src,Cloner cloner,Disposer disposer)
```

AST · строки 763–774

```
765 Вызывает this->clear_and_dispose(disposer)
766 Объявляет — detail::exception_disposer<slist_impl, Disposer> rollback(*this, disposer);
768 Объявляет — const_iterator prev(this->cbefore_begin());
769 Объявляет — const_iterator b(src.begin()), e(src.end());
770 Цикл — for(; b != e; ++b)
771   Записывает в prev значение this->insert_after(prev, *cloner(*b))
773 Вызывает rollback.release()
```

<a id="sym-1675890"></a>

## boost::intrusive::slist_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 791 · function

```
void boost::intrusive::slist_impl::clone_from(BOOST_RV_REF (slist_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 791–802

```
793 Вызывает this->clear_and_dispose(disposer)
794 Объявляет — detail::exception_disposer<slist_impl, Disposer> rollback(*this, disposer);
796 Объявляет — iterator prev(this->cbefore_begin());
797 Объявляет — iterator b(src.begin()), e(src.end());
798 Цикл — for(; b != e; ++b)
799   Записывает в prev значение this->insert_after(prev, *cloner(*b))
801 Вызывает rollback.release()
```

<a id="sym-1675891"></a>

## boost::intrusive::slist_impl::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 817 · function

```
iterator boost::intrusive::slist_impl::insert_after(const_iterator prev_p,reference value)
```

AST · строки 817–828

```
819 Объявляет — node_ptr n = priv_value_traits().to_node_ptr(value);
820 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::inited(n))
821 Объявляет — node_ptr prev_n(prev_p.pointed_node());
822 Вызывает node_algorithms::link_after(prev_n, n)
823 Если (cache_last && (this->get_last_node() == prev_n))
824   Вызывает this->set_last_node(n)
826 Вызывает this->priv_size_traits().increment()
827 Возвращает iterator (n, this->priv_value_traits_ptr())
```

<a id="sym-1675892"></a>

## boost::intrusive::slist_impl::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 843 · function

```
void boost::intrusive::slist_impl::insert_after(const_iterator prev_p,Iterator f,Iterator l)
```

AST · строки 843–861

```
846 Объявляет — size_type count = 0;
847 Объявляет — node_ptr prev_n(prev_p.pointed_node());
848 Цикл — for (; f != l; ++f, ++count)
849   Объявляет — const node_ptr n = priv_value_traits().to_node_ptr(*f);
850   Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::inited(n))
851   Вызывает node_algorithms::link_after(prev_n, n)
852   Записывает в prev_n значение n
855 Если (cache_last && (this->get_last_node() == prev_p.pointed_node()))
856   Вызывает this->set_last_node(prev_n)
858 Вложенное определение — BOOST_IF_CONSTEXPR(constant_time_size){
```

<a id="sym-1675893"></a>

## boost::intrusive::slist_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 875 · function

```
iterator boost::intrusive::slist_impl::insert(const_iterator p,reference value)
```

AST · строки 875–876

```
876 Возвращает this->insert_after(this->previous(p), value)
```

<a id="sym-1675894"></a>

## boost::intrusive::slist_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 893 · function

```
void boost::intrusive::slist_impl::insert(const_iterator p,Iterator b,Iterator e)
```

AST · строки 893–894

```
894 Возвращает this->insert_after(this->previous(p), b, e)
```

<a id="sym-1675895"></a>

## boost::intrusive::slist_impl::erase_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 908 · function

```
iterator boost::intrusive::slist_impl::erase_after(const_iterator prev)
```

AST · строки 908–909

```
909 Возвращает this->erase_after_and_dispose(prev, detail::null_disposer())
```

<a id="sym-1675896"></a>

## boost::intrusive::slist_impl::erase_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 924 · function

```
iterator boost::intrusive::slist_impl::erase_after(const_iterator before_f,const_iterator l)
```

Границы Ctags с фрагментами · строки 924–940

```
926 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink || constant_time_size)
927 Возвращает this->erase_after_and_dispose(before_f, l, detail::null_disposer())
929 Операция — else{ const node_ptr bfp = before_f.pointed_node()
931 Объявляет — const node_ptr lp = l.pointed_node();
932 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
937 Вызывает node_algorithms::unlink_after(bfp, lp)
938 Возвращает l.unconst()
```

<a id="sym-1675897"></a>

## boost::intrusive::slist_impl::erase_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 956 · function

```
iterator boost::intrusive::slist_impl::erase_after(const_iterator before_f,const_iterator l,size_type n)
```

AST с фрагментами · строки 956–977

```
958 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(node_algorithms::distance((++const_iterator(before_f)).pointed_node(), l.pointed_node()) == n)
959 Операция — (void)n
960 Вложенное определение — BOOST_IF_CONSTEXPR(safemode_or_autounlink){
963 Операция — else{ const node_ptr bfp = before_f.pointed_node()
965 Объявляет — const node_ptr lp = l.pointed_node();
966 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
971 Вызывает node_algorithms::unlink_after(bfp, lp)
972 Вложенное определение — BOOST_IF_CONSTEXPR(constant_time_size){
975 Возвращает l.unconst()
```

<a id="sym-1675898"></a>

## boost::intrusive::slist_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 991 · function

```
iterator boost::intrusive::slist_impl::erase(const_iterator i)
```

AST · строки 991–992

```
992 Возвращает this->erase_after(this->previous(i))
```

<a id="sym-1675899"></a>

## boost::intrusive::slist_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1008 · function

```
iterator boost::intrusive::slist_impl::erase(const_iterator f,const_iterator l)
```

AST · строки 1008–1009

```
1009 Возвращает this->erase_after(this->previous(f), l)
```

<a id="sym-1675900"></a>

## boost::intrusive::slist_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1025 · function

```
iterator boost::intrusive::slist_impl::erase(const_iterator f,const_iterator l,size_type n)
```

AST · строки 1025–1026

```
1026 Возвращает this->erase_after(this->previous(f), l, n)
```

<a id="sym-1675901"></a>

## boost::intrusive::slist_impl::erase_after_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1043 · function

```
iterator boost::intrusive::slist_impl::erase_after_and_dispose(const_iterator prev,Disposer disposer)
```

AST с фрагментами · строки 1043–1059

```
1045 Объявляет — const_iterator it(prev);
1046 Операция — ++it
1047 Объявляет — node_ptr to_erase(it.pointed_node());
1048 Операция — ++it
1049 Объявляет — node_ptr prev_n(prev.pointed_node());
1050 Вызывает node_algorithms::unlink_after(prev_n)
1051 Если (cache_last && (to_erase == this->get_last_node()))
1052   Вызывает this->set_last_node(prev_n)
1054 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
1055 Вызывает node_algorithms::init(to_erase)
1056 Вызывает disposer(priv_value_traits().to_value_ptr(to_erase))
1057 Вызывает this->priv_size_traits().decrement()
1058 Возвращает it.unconst()
```

<a id="sym-1675902"></a>

## boost::intrusive::slist_impl::s_insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1063 · function

```
iterator boost::intrusive::slist_impl::s_insert_after(const_iterator const prev_p,reference value)
```

AST · строки 1063–1070

```
1065 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(((!cache_last)&&(!constant_time_size)&&(!stateful_value_traits)))
1066 Объявляет — node_ptr const n = value_traits::to_node_ptr(value);
1067 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::inited(n))
1068 Вызывает node_algorithms::link_after(prev_p.pointed_node(), n)
1069 Возвращает iterator (n, const_value_traits_ptr())
```

<a id="sym-1675903"></a>

## boost::intrusive::slist_impl::s_erase_after_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1073 · function

```
iterator boost::intrusive::slist_impl::s_erase_after_and_dispose(const_iterator prev,Disposer disposer)
```

AST с фрагментами · строки 1073–1086

```
1075 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(((!cache_last)&&(!constant_time_size)&&(!stateful_value_traits)))
1076 Объявляет — const_iterator it(prev);
1077 Операция — ++it
1078 Объявляет — node_ptr to_erase(it.pointed_node());
1079 Операция — ++it
1080 Объявляет — node_ptr prev_n(prev.pointed_node());
1081 Вызывает node_algorithms::unlink_after(prev_n)
1082 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
1083 Вызывает node_algorithms::init(to_erase)
1084 Вызывает disposer(value_traits::to_value_ptr(to_erase))
1085 Возвращает it.unconst()
```

<a id="sym-1675904"></a>

## boost::intrusive::slist_impl::s_erase_after_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1089 · function

```
iterator boost::intrusive::slist_impl::s_erase_after_and_dispose(const_iterator before_f,const_iterator l,Disposer disposer)
```

AST с фрагментами · строки 1089–1103

```
1091 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(((!cache_last)&&(!constant_time_size)&&(!stateful_value_traits)))
1092 Объявляет — node_ptr bfp(before_f.pointed_node()), lp(l.pointed_node());
1093 Объявляет — node_ptr fp(node_traits::get_next(bfp));
1094 Вызывает node_algorithms::unlink_after(bfp, lp)
1095 Цикл с условием — while(fp != lp)
1096   Объявляет — node_ptr to_erase(fp);
1097   Записывает в fp значение node_traits::get_next(fp)
1098   Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
1099   Вызывает node_algorithms::init(to_erase)
1100   Вызывает disposer(value_traits::to_value_ptr(to_erase))
1102 Возвращает l.unconst()
```

<a id="sym-1675905"></a>

## boost::intrusive::slist_impl::s_erase_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1105 · function

```
iterator boost::intrusive::slist_impl::s_erase_after(const_iterator prev)
```

AST · строки 1105–1106

```
1106 Возвращает s_erase_after_and_dispose(prev, detail::null_disposer())
```

<a id="sym-1675906"></a>

## boost::intrusive::slist_impl::erase_after_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1125 · function

```
iterator boost::intrusive::slist_impl::erase_after_and_dispose(const_iterator before_f,const_iterator l,Disposer disposer)
```

AST с фрагментами · строки 1125–1142

```
1127 Объявляет — node_ptr bfp(before_f.pointed_node()), lp(l.pointed_node());
1128 Объявляет — node_ptr fp(node_traits::get_next(bfp));
1129 Вызывает node_algorithms::unlink_after(bfp, lp)
1130 Цикл с условием — while(fp != lp)
1131   Объявляет — node_ptr to_erase(fp);
1132   Записывает в fp значение node_traits::get_next(fp)
1133   Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
1134   Вызывает node_algorithms::init(to_erase)
1135   Вызывает disposer(priv_value_traits().to_value_ptr(to_erase))
1136   Вызывает this->priv_size_traits().decrement()
1138 Если (cache_last && (node_traits::get_next(bfp) == this->get_end_node()))
1139   Вызывает this->set_last_node(bfp)
1141 Возвращает l.unconst()
```

<a id="sym-1675907"></a>

## boost::intrusive::slist_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1160 · function

```
iterator boost::intrusive::slist_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

AST · строки 1160–1161

```
1161 Возвращает this->erase_after_and_dispose(this->previous(i), disposer)
```

<a id="sym-1675908"></a>

## boost::intrusive::slist_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1165 · function

```
iterator boost::intrusive::slist_impl::erase_and_dispose(iterator i,Disposer disposer)
```

AST · строки 1165–1166

```
1166 Возвращает this->erase_and_dispose(const_iterator(i), disposer)
```

<a id="sym-1675909"></a>

## boost::intrusive::slist_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1187 · function

```
iterator boost::intrusive::slist_impl::erase_and_dispose(const_iterator f,const_iterator l,Disposer disposer)
```

AST · строки 1187–1188

```
1188 Возвращает this->erase_after_and_dispose(this->previous(f), l, disposer)
```

<a id="sym-1675910"></a>

## boost::intrusive::slist_impl::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1206 · function

```
void boost::intrusive::slist_impl::assign(Iterator b,Iterator e)
```

AST · строки 1206–1210

```
1208 Вызывает this->clear()
1209 Вызывает this->insert_after(this->cbefore_begin(), b, e)
```

<a id="sym-1675911"></a>

## boost::intrusive::slist_impl::dispose_and_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1229 · function

```
void boost::intrusive::slist_impl::dispose_and_assign(Disposer disposer,Iterator b,Iterator e)
```

AST · строки 1229–1233

```
1231 Вызывает this->clear_and_dispose(disposer)
1232 Вызывает this->insert_after(this->cbefore_begin(), b, e, disposer)
```

<a id="sym-1675912"></a>

## boost::intrusive::slist_impl::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1256 · function

```
void boost::intrusive::slist_impl::splice_after(const_iterator prev,slist_impl & x,const_iterator * l=0)
```

AST · строки 1256–1280

```
1258 Если (x.empty())
1259   Если (l)
1259     Записывает в *l значение prev
1261 Иначе
1261   Если (linear && this->empty())
1262     Вызывает this->swap(x)
1263     Если (l)
1263       Записывает в *l значение this->previous(this->cend())
1265   Иначе
1266     Объявляет — const_iterator last_x(x.previous(x.end()));
1267     Объявляет — node_ptr prev_n(prev.pointed_node());
1268     Объявляет — node_ptr last_x_n(last_x.pointed_node());
1269     Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
1275     Вызывает node_algorithms::transfer_after( prev_n, x.before_begin().pointed_node(), last_x_n)
1276     Вызывает this->priv_size_traits().increase(x.priv_size_traits().get_size())
1277     Вызывает x.priv_size_traits().set_size(size_type(0))
1278     Если (l)
1278       Записывает в *l значение last_x
```

<a id="sym-1675913"></a>

## boost::intrusive::slist_impl::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1295 · function

```
void boost::intrusive::slist_impl::splice_after(const_iterator prev_pos,slist_impl & x,const_iterator prev_ele)
```

AST · строки 1295–1299

```
1297 Объявляет — const_iterator elem = prev_ele;
1298 Вызывает this->splice_after(prev_pos, x, prev_ele, ++elem, 1)
```

<a id="sym-1675914"></a>

## boost::intrusive::slist_impl::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1316 · function

```
void boost::intrusive::slist_impl::splice_after(const_iterator prev_pos,slist_impl & x,const_iterator before_f,const_iterator before_l)
```

Границы Ctags с фрагментами · строки 1316–1323

```
1318 Вызывает BOOST_IF_CONSTEXPR(constant_time_size) this->splice_after(prev_pos, x, before_f, before_l, node_algorithms::distance(before_f.pointed_node(), before_l.pointed_node()))
1320 Объявляет — else this->priv_splice_after (prev_pos.pointed_node(), x, before_f.pointed_node(), before_l.pointed_node());
```

<a id="sym-1675915"></a>

## boost::intrusive::slist_impl::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1339 · function

```
void boost::intrusive::slist_impl::splice_after(const_iterator prev_pos,slist_impl & x,const_iterator before_f,const_iterator before_l,size_type n)
```

AST · строки 1339–1349

```
1341 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(node_algorithms::distance(before_f.pointed_node(), before_l.pointed_node()) == n)
1342 Операция — (void)n
1343 Вызывает this->priv_splice_after (prev_pos.pointed_node(), x, before_f.pointed_node(), before_l.pointed_node())
1345 Вложенное определение — BOOST_IF_CONSTEXPR(constant_time_size){
```

<a id="sym-1675916"></a>

## boost::intrusive::slist_impl::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1372 · function

```
void boost::intrusive::slist_impl::splice(const_iterator it,slist_impl & x,const_iterator * l=0)
```

AST · строки 1372–1373

```
1373 Вызывает this->splice_after(this->previous(it), x, l)
```

<a id="sym-1675917"></a>

## boost::intrusive::slist_impl::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1389 · function

```
void boost::intrusive::slist_impl::splice(const_iterator pos,slist_impl & x,const_iterator elem)
```

AST · строки 1389–1390

```
1390 Возвращает this->splice_after(this->previous(pos), x, x.previous(elem))
```

<a id="sym-1675918"></a>

## boost::intrusive::slist_impl::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1409 · function

```
void boost::intrusive::slist_impl::splice(const_iterator pos,slist_impl & x,const_iterator f,const_iterator l)
```

AST · строки 1409–1410

```
1410 Возвращает this->splice_after(this->previous(pos), x, x.previous(f), x.previous(l))
```

<a id="sym-1675919"></a>

## boost::intrusive::slist_impl::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1428 · function

```
void boost::intrusive::slist_impl::splice(const_iterator pos,slist_impl & x,const_iterator f,const_iterator l,size_type n)
```

AST · строки 1428–1429

```
1429 Возвращает this->splice_after(this->previous(pos), x, x.previous(f), x.previous(l), n)
```

<a id="sym-1675920"></a>

## boost::intrusive::slist_impl::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1443 · function

```
void boost::intrusive::slist_impl::sort(Predicate p)
```

AST с фрагментами · строки 1443–1489

```
1445 Если (node_traits::get_next(node_traits::get_next(this->get_root_node())) != this->get_root_node())
1448   Объявляет — slist_impl carry(this->priv_value_traits());
1449   Объявляет — detail::array_initializer<slist_impl, 64> counter(this->priv_value_traits());
1450   Объявляет — int fill = 0;
1451   Объявляет — const_iterator last_inserted;
1452   Цикл с условием — while(!this->empty())
1453     Записывает в last_inserted значение this->cbegin()
1454     Вызывает carry.splice_after(carry.cbefore_begin(), *this, this->cbefore_begin())
1455     Объявляет — int i = 0;
1456     Цикл с условием — while(i < fill && !counter[i].empty())
1457       Вызывает carry.swap(counter[i])
1458       Вызывает carry.merge(counter[i++], p, &last_inserted)
1460     Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(counter[i].empty())
1461     Объявляет — const_iterator last_element(carry.previous(last_inserted, carry.end()));
1463     Вложенное определение — BOOST_IF_CONSTEXPR(constant_time_size){
1468     Операция — else{ counter[i].splice_after( counter[i].cbefore_begin(), carry , carry.cbefore_begin(), last_element)
1472   Если (i == fill)
1473     Операция — ++fill
1476 Цикл — for (int i = 1; i < fill; ++i)
1477   Вызывает counter[i].merge(counter[i-1], p, &last_inserted)
1478 Операция — --fill
1479 Объявляет — const_iterator last_element(counter[fill].previous(last_inserted, counter[fill].end()));
1480 Вложенное определение — BOOST_IF_CONSTEXPR(constant_time_size){
1484 Фрагмент с неоднозначным синтаксисом — else{ this->splice_after( cbefore_begin(), counter[fill], counter[fill].cbefore_begin() , last_element); } }
```

<a id="sym-1675921"></a>

## boost::intrusive::slist_impl::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1507 · function

```
void boost::intrusive::slist_impl::sort()
```

AST · строки 1507–1508

```
1508 Вызывает this->sort(value_less<value_type>())
```

<a id="sym-1675922"></a>

## boost::intrusive::slist_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1530 · function

```
void boost::intrusive::slist_impl::merge(slist_impl & x,Predicate p,const_iterator * l=0)
```

AST · строки 1530–1554

```
1532 Объявляет — const_iterator e(this->cend()), ex(x.cend()), bb(this->cbefore_begin()), bb_next;
1534 Если (l)
1534   Записывает в *l значение e.unconst()
1535 Цикл с условием — while(!x.empty())
1536   Объявляет — const_iterator ibx_next(x.cbefore_begin()), ibx(ibx_next++);
1537   Цикл с условием — while (++(bb_next = bb) != e && !p(*ibx_next, *bb_next))
1538     Записывает в bb значение bb_next
1540   Если (bb_next == e)
1542     Вызывает this->splice_after(bb, x, l)
1543     Выходит из ближайшего цикла или switch — break;
1545   Иначе
1546     Объявляет — size_type n(0);
1547     Тело цикла — do
1548       Записывает в ibx значение ibx_next
1548       Операция — ++n
1547     Условие продолжения — (++(ibx_next = ibx) != ex && p(*ibx_next, *bb_next))
1550     Вызывает this->splice_after(bb, x, x.before_begin(), ibx, n)
1551     Если (l)
1551       Записывает в *l значение ibx
```

<a id="sym-1675923"></a>

## boost::intrusive::slist_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1567 · function

```
void boost::intrusive::slist_impl::merge(slist_impl & x)
```

AST · строки 1567–1568

```
1568 Вызывает this->merge(x, value_less<value_type>())
```

<a id="sym-1675924"></a>

## boost::intrusive::slist_impl::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1577 · function

```
void boost::intrusive::slist_impl::reverse()
```

Границы Ctags · строки 1577–1583

```
1579 Если (cache_last && !this->empty())
1580   Вызывает this->set_last_node(node_traits::get_next(this->get_root_node()))
1582 Вызывает this->priv_reverse(detail::bool_<linear>())
```

<a id="sym-1675925"></a>

## boost::intrusive::slist_impl::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1595 · function

```
void boost::intrusive::slist_impl::remove(const_reference value)
```

AST · строки 1595–1596

```
1596 Вызывает this->remove_if(detail::equal_to_value<const_reference>(value))
```

<a id="sym-1675926"></a>

## boost::intrusive::slist_impl::remove_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1610 · function

```
void boost::intrusive::slist_impl::remove_and_dispose(const_reference value,Disposer disposer)
```

AST · строки 1610–1611

```
1611 Вызывает this->remove_and_dispose_if(detail::equal_to_value<const_reference>(value), disposer)
```

<a id="sym-1675927"></a>

## boost::intrusive::slist_impl::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1623 · function

```
void boost::intrusive::slist_impl::remove_if(Pred pred)
```

AST · строки 1623–1637

```
1625 Объявляет — const node_ptr bbeg = this->get_root_node();
1626 Объявляет — typename node_algorithms::stable_partition_info info;
1627 Вызывает node_algorithms::stable_partition (bbeg, this->get_end_node(), detail::key_nodeptr_comp<Pred, value_traits>(pred, &this->priv_value_traits()), info)
1630 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
1634 Вызывает this->erase_after( const_iterator(bbeg, this->priv_value_traits_ptr()) , const_iterator(info.beg_2st_partition, this->priv_value_traits_ptr()) , info.num_1st_partition)
```

<a id="sym-1675928"></a>

## boost::intrusive::slist_impl::remove_and_dispose_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1652 · function

```
void boost::intrusive::slist_impl::remove_and_dispose_if(Pred pred,Disposer disposer)
```

AST · строки 1652–1666

```
1654 Объявляет — const node_ptr bbeg = this->get_root_node();
1655 Объявляет — typename node_algorithms::stable_partition_info info;
1656 Вызывает node_algorithms::stable_partition (bbeg, this->get_end_node(), detail::key_nodeptr_comp<Pred, value_traits>(pred, &this->priv_value_traits()), info)
1659 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
1663 Вызывает this->erase_after_and_dispose( const_iterator(bbeg, this->priv_value_traits_ptr()) , const_iterator(info.beg_2st_partition, this->priv_value_traits_ptr()) , disposer)
```

<a id="sym-1675929"></a>

## boost::intrusive::slist_impl::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1677 · function

```
void boost::intrusive::slist_impl::unique()
```

AST · строки 1677–1678

```
1678 Вызывает this->unique_and_dispose(value_equal<value_type>(), detail::null_disposer())
```

<a id="sym-1675930"></a>

## boost::intrusive::slist_impl::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1691 · function

```
void boost::intrusive::slist_impl::unique(BinaryPredicate pred)
```

AST · строки 1691–1692

```
1692 Вызывает this->unique_and_dispose(pred, detail::null_disposer())
```

<a id="sym-1675931"></a>

## boost::intrusive::slist_impl::unique_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1707 · function

```
void boost::intrusive::slist_impl::unique_and_dispose(Disposer disposer)
```

AST · строки 1707–1708

```
1708 Вызывает this->unique(value_equal<value_type>(), disposer)
```

<a id="sym-1675932"></a>

## boost::intrusive::slist_impl::unique_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1723 · function

```
void boost::intrusive::slist_impl::unique_and_dispose(BinaryPredicate pred,Disposer disposer)
```

AST · строки 1723–1743

```
1725 Объявляет — const_iterator end_n(this->cend());
1726 Объявляет — const_iterator bcur(this->cbegin());
1727 Если (bcur != end_n)
1728   Объявляет — const_iterator cur(bcur);
1729   Операция — ++cur
1730   Цикл с условием — while(cur != end_n)
1731     Если (pred(*bcur, *cur))
1732       Записывает в cur значение this->erase_after_and_dispose(bcur, disposer)
1734     Иначе
1735       Записывает в bcur значение cur
1736       Операция — ++cur
1739   Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
```

<a id="sym-1675933"></a>

## boost::intrusive::slist_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1756 · function

```
iterator boost::intrusive::slist_impl::s_iterator_to(reference value)
```

AST · строки 1756–1760

```
1758 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!stateful_value_traits))
1759 Возвращает iterator (value_traits::to_node_ptr(value), const_value_traits_ptr())
```

<a id="sym-1675934"></a>

## boost::intrusive::slist_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1773 · function

```
const_iterator boost::intrusive::slist_impl::s_iterator_to(const_reference value)
```

AST · строки 1773–1778

```
1775 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!stateful_value_traits))
1776 Объявляет — reference r =*detail::uncast(pointer_traits<const_pointer>::pointer_to(value));
1777 Возвращает const_iterator(value_traits::to_node_ptr(r), const_value_traits_ptr())
```

<a id="sym-1675935"></a>

## boost::intrusive::slist_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1789 · function

```
iterator boost::intrusive::slist_impl::iterator_to(reference value)
```

AST · строки 1789–1793

```
1791 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(linear || !node_algorithms::inited(this->priv_value_traits().to_node_ptr(value)))
1792 Возвращает iterator (this->priv_value_traits().to_node_ptr(value), this->priv_value_traits_ptr())
```

<a id="sym-1675936"></a>

## boost::intrusive::slist_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1804 · function

```
const_iterator boost::intrusive::slist_impl::iterator_to(const_reference value) const
```

AST · строки 1804–1809

```
1806 Объявляет — reference r =*detail::uncast(pointer_traits<const_pointer>::pointer_to(value));
1807 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT (linear || !node_algorithms::inited(this->priv_value_traits().to_node_ptr(r)))
1808 Возвращает const_iterator(this->priv_value_traits().to_node_ptr(r), this->priv_value_traits_ptr())
```

<a id="sym-1675937"></a>

## boost::intrusive::slist_impl::previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1819 · function

```
iterator boost::intrusive::slist_impl::previous(iterator i)
```

AST · строки 1819–1820

```
1820 Возвращает this->previous(this->cbefore_begin(), i)
```

<a id="sym-1675938"></a>

## boost::intrusive::slist_impl::previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1830 · function

```
const_iterator boost::intrusive::slist_impl::previous(const_iterator i) const
```

AST · строки 1830–1831

```
1831 Возвращает this->previous(this->cbefore_begin(), i)
```

<a id="sym-1675939"></a>

## boost::intrusive::slist_impl::previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1842 · function

```
iterator boost::intrusive::slist_impl::previous(const_iterator prev_from,iterator i)
```

AST · строки 1842–1843

```
1843 Возвращает this->previous(prev_from, const_iterator(i)).unconst()
```

<a id="sym-1675940"></a>

## boost::intrusive::slist_impl::previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1854 · function

```
const_iterator boost::intrusive::slist_impl::previous(const_iterator prev_from,const_iterator i) const
```

AST · строки 1854–1862

```
1856 Если (cache_last && (i.pointed_node() == this->get_end_node()))
1857   Возвращает const_iterator(detail::uncast(this->get_last_node()), this->priv_value_traits_ptr())
1859 Возвращает const_iterator (node_algorithms::get_previous_node (prev_from.pointed_node(), i.pointed_node()), this->priv_value_traits_ptr())
```

<a id="sym-1675941"></a>

## boost::intrusive::slist_impl::incorporate_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1882 · function

```
void boost::intrusive::slist_impl::incorporate_after(const_iterator prev_pos,node_ptr f,node_ptr before_l)
```

Границы Ctags с фрагментами · строки 1882–1888

```
1884 Вызывает BOOST_IF_CONSTEXPR(constant_time_size) this->incorporate_after(prev_pos, f, before_l, node_algorithms::distance(f.pointed_node(), before_l.pointed_node())+1)
1886 Объявляет — else this->priv_incorporate_after(prev_pos.pointed_node(), f, before_l);
```

<a id="sym-1675942"></a>

## boost::intrusive::slist_impl::incorporate_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1906 · function

```
void boost::intrusive::slist_impl::incorporate_after(const_iterator prev_pos,node_ptr f,node_ptr before_l,size_type n)
```

AST · строки 1906–1920

```
1908 Если (n)
1909   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(n > 0)
1910   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT (size_type(boost::intrusive::iterator_distance ( iterator(f, this->priv_value_traits_ptr()) , iterator(before_l, this->priv_value_traits_ptr()))) +1 == n)
1915   Вызывает this->priv_incorporate_after(prev_pos.pointed_node(), f, before_l)
1916   Вложенное определение — BOOST_IF_CONSTEXPR(constant_time_size){
```

<a id="sym-1675943"></a>

## boost::intrusive::slist_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1930 · function

```
void boost::intrusive::slist_impl::check() const
```

AST с фрагментами · строки 1930–1962

```
1932 Объявляет — const_node_ptr header_ptr = get_root_node();
1934 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(node_traits::get_next(header_ptr))
1935 Если (node_traits::get_next(header_ptr) == header_ptr)
1937   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!constant_time_size || this->priv_size_traits().get_size() == 0)
1938   Завершает вызов без значения
1940 Объявляет — size_t node_count = 0;
1940 Операция — (void)node_count
1941 Объявляет — const_node_ptr p = header_ptr;
1942 Цикл с условием — while (true)
1944   Объявляет — const_node_ptr next_p = node_traits::get_next(p);
1945   Вызывает BOOST_IF_CONSTEXPR(!linear)
1947   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(next_p)
1949   Операция — else { BOOST_INTRUSIVE_INVARIANT_ASSERT(next_p != header_ptr)
1953 Если ((!linear && next_p == header_ptr) || (linear && !next_p))
1955   Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!cache_last || get_last_node() == p)
1956   Выходит из ближайшего цикла или switch — break;
1958 Записывает в p значение next_p
1959 Операция — ++node_count
```

<a id="sym-1675944"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1965 · function

```
bool boost::intrusive::operator ==(const slist_impl & x,const slist_impl & y)
```

AST · строки 1965–1971

```
1967 Если (constant_time_size && x.size() != y.size())
1968   Возвращает false
1970 Возвращает ::boost::intrusive::algo_equal(x.cbegin(), x.cend(), y.cbegin(), y.cend())
```

<a id="sym-1675945"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1973 · function

```
bool boost::intrusive::operator !=(const slist_impl & x,const slist_impl & y)
```

AST · строки 1973–1974

```
1974 Возвращает !(x == y)
```

<a id="sym-1675946"></a>

## boost::intrusive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1976 · function

```
bool boost::intrusive::operator <(const slist_impl & x,const slist_impl & y)
```

AST · строки 1976–1977

```
1977 Возвращает ::boost::intrusive::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1675947"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1979 · function

```
bool boost::intrusive::operator >(const slist_impl & x,const slist_impl & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1979–1980

```
1980 Возвращает y < x
```

<a id="sym-1675948"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1982 · function

```
bool boost::intrusive::operator <=(const slist_impl & x,const slist_impl & y)
```

AST · строки 1982–1983

```
1983 Возвращает !(y < x)
```

<a id="sym-1675949"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1985 · function

```
bool boost::intrusive::operator >=(const slist_impl & x,const slist_impl & y)
```

AST · строки 1985–1986

```
1986 Возвращает !(x < y)
```

<a id="sym-1675950"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1988 · function

```
void boost::intrusive::swap(slist_impl & x,slist_impl & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1988–1989

```
1989 Вызывает x.swap(y)
```

<a id="sym-1675951"></a>

## boost::intrusive::slist_impl::priv_splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 1992 · function

```
void boost::intrusive::slist_impl::priv_splice_after(node_ptr prev_pos_n,slist_impl & x,node_ptr before_f_n,node_ptr before_l_n)
```

AST · строки 1992–2003

```
1994 Если (cache_last && (before_f_n != before_l_n))
1995   Если (prev_pos_n == this->get_last_node())
1996     Вызывает this->set_last_node(before_l_n)
1998   Если (&x != this && node_traits::get_next(before_l_n) == x.get_end_node())
1999     Вызывает x.set_last_node(before_f_n)
2002 Вызывает node_algorithms::transfer_after(prev_pos_n, before_f_n, before_l_n)
```

<a id="sym-1675952"></a>

## boost::intrusive::slist_impl::priv_incorporate_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2005 · function

```
void boost::intrusive::slist_impl::priv_incorporate_after(node_ptr prev_pos_n,node_ptr first_n,node_ptr before_l_n)
```

AST · строки 2005–2013

```
2007 Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
2012 Вызывает node_algorithms::incorporate_after(prev_pos_n, first_n, before_l_n)
```

<a id="sym-1675953"></a>

## boost::intrusive::slist_impl::priv_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2015 · function

```
void boost::intrusive::slist_impl::priv_reverse(detail::bool_<false>)
```

AST · строки 2015–2016

```
2016 Вызывает node_algorithms::reverse(this->get_root_node())
```

<a id="sym-1675954"></a>

## boost::intrusive::slist_impl::priv_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2018 · function

```
void boost::intrusive::slist_impl::priv_reverse(detail::bool_<true>)
```

AST · строки 2018–2023

```
2020 Объявляет — node_ptr new_first = node_algorithms::reverse (node_traits::get_next(this->get_root_node()));
2022 Вызывает node_traits::set_next(this->get_root_node(), new_first)
```

<a id="sym-1675955"></a>

## boost::intrusive::slist_impl::priv_shift_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2025 · function

```
void boost::intrusive::slist_impl::priv_shift_backwards(size_type n,detail::bool_<false>)
```

AST · строки 2025–2031

```
2027 Объявляет — node_ptr l = node_algorithms::move_forward(this->get_root_node(), (std::size_t)n);
2028 Если (cache_last && l)
2029   Вызывает this->set_last_node(l)
```

<a id="sym-1675956"></a>

## boost::intrusive::slist_impl::priv_shift_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2033 · function

```
void boost::intrusive::slist_impl::priv_shift_backwards(size_type n,detail::bool_<true>)
```

AST · строки 2033–2044

```
2035 Объявляет — typename node_algorithms::node_pair ret( node_algorithms::move_first_n_forward (node_traits::get_next(this->get_root_node()), (std::size_t)n));
2038 Если (ret.first)
2039   Вызывает node_traits::set_next(this->get_root_node(), ret.first)
2040   Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
```

<a id="sym-1675957"></a>

## boost::intrusive::slist_impl::priv_shift_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2046 · function

```
void boost::intrusive::slist_impl::priv_shift_forward(size_type n,detail::bool_<false>)
```

AST · строки 2046–2052

```
2048 Объявляет — node_ptr l = node_algorithms::move_backwards(this->get_root_node(), (std::size_t)n);
2049 Если (cache_last && l)
2050   Вызывает this->set_last_node(l)
```

<a id="sym-1675958"></a>

## boost::intrusive::slist_impl::priv_shift_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2054 · function

```
void boost::intrusive::slist_impl::priv_shift_forward(size_type n,detail::bool_<true>)
```

AST · строки 2054–2065

```
2056 Объявляет — typename node_algorithms::node_pair ret( node_algorithms::move_first_n_backwards (node_traits::get_next(this->get_root_node()), (std::size_t)n));
2059 Если (ret.first)
2060   Вызывает node_traits::set_next(this->get_root_node(), ret.first)
2061   Вложенное определение — BOOST_IF_CONSTEXPR(cache_last){
```

<a id="sym-1675959"></a>

## boost::intrusive::slist_impl::priv_swap_cache_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2067 · function

```
void boost::intrusive::slist_impl::priv_swap_cache_last(slist_impl * this_impl,slist_impl * other_impl)
```

AST · строки 2067–2102

```
2069 Объявляет — bool other_was_empty = false;
2070 Если (this_impl->empty())
2072   Если (other_impl->empty())
2073     Завершает вызов без значения
2075   Объявляет — slist_impl *tmp = this_impl;
2076   Записывает в this_impl значение other_impl
2077   Записывает в other_impl значение tmp
2078   Записывает в other_was_empty значение true
2080 Иначе
2081   Записывает в other_was_empty значение other_impl->empty()
2085 Объявляет — node_ptr other_old_last(other_impl->get_last_node());
2086 Объявляет — node_ptr other_bfirst(other_impl->get_root_node());
2087 Объявляет — node_ptr this_bfirst(this_impl->get_root_node());
2088 Объявляет — node_ptr this_old_last(this_impl->get_last_node());
2091 Вызывает node_algorithms::transfer_after(other_bfirst, this_bfirst, this_old_last)
2092 Вызывает other_impl->set_last_node(this_old_last)
2094 Если (other_was_empty)
2095   Вызывает this_impl->set_last_node(this_bfirst)
2097 Иначе
2099   Вызывает node_algorithms::transfer_after(this_bfirst, this_old_last, other_old_last)
2100   Вызывает this_impl->set_last_node(other_old_last)
```

<a id="sym-1675960"></a>

## boost::intrusive::slist_impl::priv_swap_lists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2105 · function

```
void boost::intrusive::slist_impl::priv_swap_lists(node_ptr this_node,node_ptr other_node,detail::bool_<false>)
```

Передаёт управление node_algorithms::swap_nodes с аргументами this_node, other_node. Сам вызов записан как отдельная инструкция.

AST · строки 2105–2106

```
2106 Вызывает node_algorithms::swap_nodes(this_node, other_node)
```

<a id="sym-1675961"></a>

## boost::intrusive::slist_impl::priv_swap_lists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2109 · function

```
void boost::intrusive::slist_impl::priv_swap_lists(node_ptr this_node,node_ptr other_node,detail::bool_<true>)
```

Передаёт управление node_algorithms::swap_trailing_nodes с аргументами this_node, other_node. Сам вызов записан как отдельная инструкция.

AST · строки 2109–2110

```
2110 Вызывает node_algorithms::swap_trailing_nodes(this_node, other_node)
```

<a id="sym-1675962"></a>

## boost::intrusive::slist_impl::priv_container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2113 · function

```
BOOST_INTRUSIVE_NO_DANGLING slist_impl & boost::intrusive::slist_impl::priv_container_from_end_iterator(const const_iterator & end_iterator)
```

Границы Ctags · строки 2113–2128

```
2117 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(!linear)
2118 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((has_container_from_iterator))
2119 Объявляет — node_ptr p = end_iterator.pointed_node();
2120 Объявляет — header_holder_type* h = header_holder_type::get_holder(p);
2121 Объявляет — header_holder_plus_last_t* hpl = detail::parent_from_member< header_holder_plus_last_t, header_holder_type> (h, &header_holder_plus_last_t::header_holder_);
2123 Объявляет — root_plus_size* r = static_cast< root_plus_size* >(hpl);
2124 Объявляет — data_t *d = detail::parent_from_member<data_t, root_plus_size> ( r, &data_t::root_plus_size_);
2126 Объявляет — slist_impl *s = detail::parent_from_member<slist_impl, data_t>(d, &slist_impl::data_);
2127 Возвращает *s
```

<a id="sym-1675963"></a>

## boost::intrusive::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2200 · function

```
boost::intrusive::slist::slist()
```

AST · строки 2200–2202

```
2201 Инициализирует — : Base()
2202 Пустое тело функции.
```

<a id="sym-1675964"></a>

## boost::intrusive::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2204 · function

```
boost::intrusive::slist::slist(const value_traits & v_traits)
```

AST · строки 2204–2206

```
2205 Инициализирует — : Base(v_traits)
2206 Пустое тело функции.
```

<a id="sym-1675965"></a>

## boost::intrusive::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2210 · function

```
boost::intrusive::slist::slist(node_ptr f,node_ptr before_l,size_type n,const value_traits & v_traits=value_traits ())
```

AST · строки 2210–2213

```
2212 Инициализирует — : Base(f, before_l, n, v_traits)
2213 Пустое тело функции.
```

<a id="sym-1675966"></a>

## boost::intrusive::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2216 · function

```
boost::intrusive::slist::slist(Iterator b,Iterator e,const value_traits & v_traits=value_traits ())
```

AST · строки 2216–2218

```
2217 Инициализирует — : Base(b, e, v_traits)
2218 Пустое тело функции.
```

<a id="sym-1675967"></a>

## boost::intrusive::slist::slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2220 · function

```
boost::intrusive::slist::slist(BOOST_RV_REF (slist)x)
```

AST · строки 2220–2222

```
2221 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
2222 Пустое тело функции.
```

<a id="sym-1675968"></a>

## boost::intrusive::slist::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2224 · function

```
slist & boost::intrusive::slist::operator =(BOOST_RV_REF (slist)x)
```

Границы Ctags с фрагментами · строки 2224–2225

```
2225 Возвращает static_cast<slist &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1675969"></a>

## boost::intrusive::slist::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2228 · function

```
void boost::intrusive::slist::clone_from(const slist & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 2228–2229

```
2229 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1675970"></a>

## boost::intrusive::slist::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2232 · function

```
void boost::intrusive::slist::clone_from(BOOST_RV_REF (slist)src,Cloner cloner,Disposer disposer)
```

AST · строки 2232–2233

```
2233 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1675971"></a>

## boost::intrusive::slist::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2236 · function

```
BOOST_INTRUSIVE_NO_DANGLING slist & boost::intrusive::slist::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 2236–2237

```
2237 Возвращает static_cast<slist &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675972"></a>

## boost::intrusive::slist::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist.hpp, строка 2240 · function

```
BOOST_INTRUSIVE_NO_DANGLING const slist & boost::intrusive::slist::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 2240–2241

```
2241 Возвращает static_cast<const slist &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1675973"></a>

## boost::intrusive::slist_base_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 121 · prototype

```
slist_base_hook & boost::intrusive::slist_base_hook::operator =(const slist_base_hook &)
```

Комментарий исходника

```
! <b>Effects</b>: Empty function. The argument is ignored.
!
! <b>Throws</b>: Nothing.
!
! <b>Rationale</b>: Providing an assignment operator
!   makes classes using the hook STL-compliant without forcing the
!   user to do some additional work. \c swap can be used to emulate
!   move-semantics.
```

<a id="sym-1675974"></a>

## boost::intrusive::slist_base_hook::~slist_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 129 · prototype

```
boost::intrusive::slist_base_hook::~slist_base_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c normal_link, the destructor does
!   nothing (ie. no code is generated). If link_mode is \c safe_link and the
!   object is stored in an slist an assertion is raised. If link_mode is
!   \c auto_unlink and \c is_linked() is true, the node is unlinked.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675975"></a>

## boost::intrusive::slist_base_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 143 · prototype

```
void boost::intrusive::slist_base_hook::swap_nodes(slist_base_hook & other)
```

Комментарий исходника

```
! <b>Effects</b>: Swapping two nodes swaps the position of the elements
!   related to those nodes in one or two containers. That is, if the node
!   this is part of the element e1, the node x is part of the element e2
!   and both elements are included in the containers s1 and s2, then after
!   the swap-operation e1 is in s2 at the position of e2 and e2 is in s1
!   at the position of e1. If one element is not in a container, then
!   after the swap-operation the other element is not in a container.
!   Iterators to e1 and e2 related to those nodes are invalidated.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675976"></a>

## boost::intrusive::slist_base_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 154 · prototype

```
bool boost::intrusive::slist_base_hook::is_linked() const
```

Комментарий исходника

```
! <b>Precondition</b>: link_mode must be \c safe_link or \c auto_unlink.
!
! <b>Returns</b>: true, if the node belongs to a container, false
!   otherwise. This function can be used to test whether \c slist::iterator_to
!   will return a valid iterator.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1675977"></a>

## boost::intrusive::slist_base_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 160 · prototype

```
void boost::intrusive::slist_base_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675978"></a>

## boost::intrusive::slist_member_hook::slist_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 226 · prototype

```
boost::intrusive::slist_member_hook::slist_member_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c auto_unlink or \c safe_link
!   initializes the node to an unlinked state.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675979"></a>

## boost::intrusive::slist_member_hook::slist_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 237 · prototype

```
boost::intrusive::slist_member_hook::slist_member_hook(const slist_member_hook &)
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c auto_unlink or \c safe_link
!   initializes the node to an unlinked state. The argument is ignored.
!
! <b>Throws</b>: Nothing.
!
! <b>Rationale</b>: Providing a copy-constructor
!   makes classes using the hook STL-compliant without forcing the
!   user to do some additional work. \c swap can be used to emulate
!   move-semantics.
```

<a id="sym-1675980"></a>

## boost::intrusive::slist_member_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 247 · prototype

```
slist_member_hook & boost::intrusive::slist_member_hook::operator =(const slist_member_hook &)
```

Комментарий исходника

```
! <b>Effects</b>: Empty function. The argument is ignored.
!
! <b>Throws</b>: Nothing.
!
! <b>Rationale</b>: Providing an assignment operator
!   makes classes using the hook STL-compliant without forcing the
!   user to do some additional work. \c swap can be used to emulate
!   move-semantics.
```

<a id="sym-1675981"></a>

## boost::intrusive::slist_member_hook::~slist_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 255 · prototype

```
boost::intrusive::slist_member_hook::~slist_member_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c normal_link, the destructor does
!   nothing (ie. no code is generated). If link_mode is \c safe_link and the
!   object is stored in an slist an assertion is raised. If link_mode is
!   \c auto_unlink and \c is_linked() is true, the node is unlinked.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675982"></a>

## boost::intrusive::slist_member_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 269 · prototype

```
void boost::intrusive::slist_member_hook::swap_nodes(slist_member_hook & other)
```

Комментарий исходника

```
! <b>Effects</b>: Swapping two nodes swaps the position of the elements
!   related to those nodes in one or two containers. That is, if the node
!   this is part of the element e1, the node x is part of the element e2
!   and both elements are included in the containers s1 and s2, then after
!   the swap-operation e1 is in s2 at the position of e2 and e2 is in s1
!   at the position of e1. If one element is not in a container, then
!   after the swap-operation the other element is not in a container.
!   Iterators to e1 and e2 related to those nodes are invalidated.
!
! <b>Complexity</b>: Constant
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675983"></a>

## boost::intrusive::slist_member_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 283 · prototype

```
bool boost::intrusive::slist_member_hook::is_linked() const
```

Комментарий исходника

```
! <b>Precondition</b>: link_mode must be \c safe_link or \c auto_unlink.
!
! <b>Returns</b>: true, if the node belongs to a container, false
!   otherwise. This function can be used to test whether \c slist::iterator_to
!   will return a valid iterator.
!
! <b>Note</b>: If this member is called when the value is inserted in a
!   slist with the option linear<true>, this function will return "false"
!   for the last element, as it is not linked to anything (the next element is null),
!   so use with care.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1675984"></a>

## boost::intrusive::slist_member_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/slist_hook.hpp, строка 289 · prototype

```
void boost::intrusive::slist_member_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1675985"></a>

## boost::intrusive::splay_set_impl::splay_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 89 · function

```
boost::intrusive::splay_set_impl::splay_set_impl()
```

AST · строки 89–91

```
90 Инициализирует — : tree_type()
91 Пустое тело функции.
```

<a id="sym-1675986"></a>

## boost::intrusive::splay_set_impl::splay_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 94 · function

```
boost::intrusive::splay_set_impl::splay_set_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 94–96

```
95 Инициализирует — : tree_type(cmp, v_traits)
96 Пустое тело функции.
```

<a id="sym-1675987"></a>

## boost::intrusive::splay_set_impl::splay_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 100 · function

```
boost::intrusive::splay_set_impl::splay_set_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 100–104

```
103 Инициализирует — : tree_type(true, b, e, cmp, v_traits)
104 Пустое тело функции.
```

<a id="sym-1675988"></a>

## boost::intrusive::splay_set_impl::splay_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 107 · function

```
boost::intrusive::splay_set_impl::splay_set_impl(BOOST_RV_REF (splay_set_impl)x)
```

Границы Ctags · строки 107–109

```
109 Пустое тело функции.
```

<a id="sym-1675989"></a>

## boost::intrusive::splay_set_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 112 · function

```
splay_set_impl & boost::intrusive::splay_set_impl::operator =(BOOST_RV_REF (splay_set_impl)x)
```

Границы Ctags · строки 112–113

```
113 Возвращает static_cast<splay_set_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1675990"></a>

## boost::intrusive::splay_set_impl::~splay_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 117 · prototype

```
boost::intrusive::splay_set_impl::~splay_set_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::~splaytree()
```

<a id="sym-1675991"></a>

## boost::intrusive::splay_set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 120 · prototype

```
iterator boost::intrusive::splay_set_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::begin()
```

<a id="sym-1675992"></a>

## boost::intrusive::splay_set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 123 · prototype

```
const_iterator boost::intrusive::splay_set_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::begin()const
```

<a id="sym-1675993"></a>

## boost::intrusive::splay_set_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 126 · prototype

```
const_iterator boost::intrusive::splay_set_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::cbegin()const
```

<a id="sym-1675994"></a>

## boost::intrusive::splay_set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 129 · prototype

```
iterator boost::intrusive::splay_set_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::end()
```

<a id="sym-1675995"></a>

## boost::intrusive::splay_set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 132 · prototype

```
const_iterator boost::intrusive::splay_set_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::end()const
```

<a id="sym-1675996"></a>

## boost::intrusive::splay_set_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 135 · prototype

```
const_iterator boost::intrusive::splay_set_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::cend()const
```

<a id="sym-1675997"></a>

## boost::intrusive::splay_set_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 138 · prototype

```
reverse_iterator boost::intrusive::splay_set_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::rbegin()
```

<a id="sym-1675998"></a>

## boost::intrusive::splay_set_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 141 · prototype

```
const_reverse_iterator boost::intrusive::splay_set_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::rbegin()const
```

<a id="sym-1675999"></a>

## boost::intrusive::splay_set_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 144 · prototype

```
const_reverse_iterator boost::intrusive::splay_set_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::crbegin()const
```

<a id="sym-1676000"></a>

## boost::intrusive::splay_set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/splay_set.hpp, строка 147 · prototype

```
reverse_iterator boost::intrusive::splay_set_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::splaytree::rend()
```

