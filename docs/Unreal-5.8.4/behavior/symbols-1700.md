# Записи 1699001–1700000

[По модулям](README.md) · [Предыдущий том](symbols-1699.md) · [Следующий том](symbols-1701.md)

<a id="sym-1699001"></a>

## boost::multi_index::detail::ordered_index_lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 115 · function

```
Node * boost::multi_index::detail::ordered_index_lower_bound(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp)
```

AST · строки 115–124

```
119 Операция — typedef typename KeyFromValue::result_type key_type;
121 Возвращает ordered_index_lower_bound( top,y,key,x,comp, promotes_2nd_arg<CompatibleCompare,key_type,CompatibleKey>())
```

<a id="sym-1699002"></a>

## boost::multi_index::detail::ordered_index_lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 130 · function

```
Node * boost::multi_index::detail::ordered_index_lower_bound(Node * top,Node * y,const KeyFromValue & key,const BOOST_DEDUCED_TYPENAME KeyFromValue::result_type & x,const CompatibleCompare & comp,mpl::true_)
```

AST · строки 130–136

```
135 Возвращает ordered_index_lower_bound(top,y,key,x,comp,mpl::false_())
```

<a id="sym-1699003"></a>

## boost::multi_index::detail::ordered_index_lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 142 · function

```
Node * boost::multi_index::detail::ordered_index_lower_bound(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp,mpl::false_)
```

AST · строки 142–155

```
146 Цикл с условием — while(top)
147   Если (!comp(key(top->value()),x))
148     Записывает в y значение top
149     Записывает в top значение Node::from_impl(top->left())
151   Иначе
151     Записывает в top значение Node::from_impl(top->right())
154 Возвращает y
```

<a id="sym-1699004"></a>

## boost::multi_index::detail::ordered_index_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 161 · function

```
Node * boost::multi_index::detail::ordered_index_upper_bound(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp)
```

AST · строки 161–170

```
165 Операция — typedef typename KeyFromValue::result_type key_type;
167 Возвращает ordered_index_upper_bound( top,y,key,x,comp, promotes_1st_arg<CompatibleCompare,CompatibleKey,key_type>())
```

<a id="sym-1699005"></a>

## boost::multi_index::detail::ordered_index_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 176 · function

```
Node * boost::multi_index::detail::ordered_index_upper_bound(Node * top,Node * y,const KeyFromValue & key,const BOOST_DEDUCED_TYPENAME KeyFromValue::result_type & x,const CompatibleCompare & comp,mpl::true_)
```

AST · строки 176–182

```
181 Возвращает ordered_index_upper_bound(top,y,key,x,comp,mpl::false_())
```

<a id="sym-1699006"></a>

## boost::multi_index::detail::ordered_index_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 188 · function

```
Node * boost::multi_index::detail::ordered_index_upper_bound(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp,mpl::false_)
```

AST · строки 188–201

```
192 Цикл с условием — while(top)
193   Если (comp(x,key(top->value())))
194     Записывает в y значение top
195     Записывает в top значение Node::from_impl(top->left())
197   Иначе
197     Записывает в top значение Node::from_impl(top->right())
200 Возвращает y
```

<a id="sym-1699007"></a>

## boost::multi_index::detail::ordered_index_equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 207 · function

```
std::pair<Node *,Node * > boost::multi_index::detail::ordered_index_equal_range(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp)
```

AST · строки 207–218

```
211 Операция — typedef typename KeyFromValue::result_type key_type;
213 Возвращает ordered_index_equal_range( top,y,key,x,comp, mpl::and_< promotes_1st_arg<CompatibleCompare,CompatibleKey,key_type>, promotes_2nd_arg<CompatibleCompare,key_type,CompatibleKey> >())
```

<a id="sym-1699008"></a>

## boost::multi_index::detail::ordered_index_equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 224 · function

```
std::pair<Node *,Node * > boost::multi_index::detail::ordered_index_equal_range(Node * top,Node * y,const KeyFromValue & key,const BOOST_DEDUCED_TYPENAME KeyFromValue::result_type & x,const CompatibleCompare & comp,mpl::true_)
```

AST · строки 224–230

```
229 Возвращает ordered_index_equal_range(top,y,key,x,comp,mpl::false_())
```

<a id="sym-1699009"></a>

## boost::multi_index::detail::ordered_index_equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/ord_index_ops.hpp, строка 236 · function

```
std::pair<Node *,Node * > boost::multi_index::detail::ordered_index_equal_range(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp,mpl::false_)
```

AST · строки 236–258

```
240 Цикл с условием — while(top)
241   Если (comp(key(top->value()),x))
242     Записывает в top значение Node::from_impl(top->right())
244   Иначе
244     Если (comp(x,key(top->value())))
245       Записывает в y значение top
246       Записывает в top значение Node::from_impl(top->left())
248     Иначе
249       Возвращает std::pair<Node*,Node*>( ordered_index_lower_bound( Node::from_impl(top->left()),top,key,x,comp,mpl::false_()), ordered_index_upper_bound( Node::from_impl(top->right()),y,key,x,comp,mpl::false_()))
257 Возвращает std::pair<Node*,Node*>(y,y)
```

<a id="sym-1699010"></a>

## boost::multi_index::detail::raw_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/raw_ptr.hpp, строка 29 · function

```
RawPointer boost::multi_index::detail::raw_ptr(RawPointer const & p,mpl::true_)
```

AST · строки 29–32

```
31 Возвращает p
```

<a id="sym-1699011"></a>

## boost::multi_index::detail::raw_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/raw_ptr.hpp, строка 35 · function

```
RawPointer boost::multi_index::detail::raw_ptr(Pointer const & p,mpl::false_)
```

AST · строки 35–38

```
37 Возвращает p==Pointer(0)?0:&*p
```

<a id="sym-1699012"></a>

## boost::multi_index::detail::raw_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/raw_ptr.hpp, строка 41 · function

```
RawPointer boost::multi_index::detail::raw_ptr(Pointer const & p)
```

AST · строки 41–44

```
43 Возвращает raw_ptr<RawPointer>(p,is_same<RawPointer,Pointer>())
```

<a id="sym-1699013"></a>

## boost::multi_index::detail::random_access_index_loader_base::random_access_index_loader_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 55 · function

```
boost::multi_index::detail::random_access_index_loader_base::random_access_index_loader_base(const Allocator & al_,ptr_array & ptrs_)
```

AST · строки 55–61

```
55 Инициализирует — : al(al_), ptrs(ptrs_), header(*ptrs.end()), prev_spc(al,0), preprocessed(false)
61 Пустое тело функции.
```

<a id="sym-1699014"></a>

## boost::multi_index::detail::random_access_index_loader_base::~random_access_index_loader_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 63 · function

```
boost::multi_index::detail::random_access_index_loader_base::~random_access_index_loader_base()
```

AST · строки 63–82

```
65 Если (preprocessed)
67   Объявляет — node_impl_pointer n=header;
68   Записывает в next(n) значение n
70   Цикл — for(size_type i=ptrs.size();i--;)
71     Записывает в n значение prev(n)
72     Объявляет — size_type d=position(n);
73     Если (d!=i)
74       Объявляет — node_impl_pointer m=prev(next_at(i));
75       Вызывает std::swap(m->up(),n->up())
76       Записывает в next_at(d) значение next_at(i)
77       Вызывает std::swap(prev_at(d),prev_at(i))
79     Записывает в next(n) значение n
```

<a id="sym-1699015"></a>

## boost::multi_index::detail::random_access_index_loader_base::rearrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 84 · function

```
void boost::multi_index::detail::random_access_index_loader_base::rearrange(node_impl_pointer position_,node_impl_pointer x)
```

AST · строки 84–93

```
86 Вызывает preprocess()
87 Если (position_==node_impl_pointer(0))
87   Записывает в position_ значение header
88 Записывает в next(prev(x)) значение next(x)
89 Записывает в prev(next(x)) значение prev(x)
90 Записывает в prev(x) значение position_
91 Записывает в next(x) значение next(position_)
92 Записывает в next(prev(x)) значение prev(next(x))=x
```

<a id="sym-1699016"></a>

## boost::multi_index::detail::random_access_index_loader_base::preprocess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 99 · function

```
void boost::multi_index::detail::random_access_index_loader_base::preprocess()
```

AST · строки 99–115

```
101 Если (!preprocessed)
103   Объявляет — auto_space<node_impl_pointer,Allocator> tmp(al,ptrs.size()+1);
104   Вызывает prev_spc.swap(tmp)
107   Вызывает std::rotate_copy( &*ptrs.begin(),&*ptrs.end(),&*ptrs.end()+1,&*prev_spc.data())
111   Вызывает std::rotate(&*ptrs.begin(),&*ptrs.begin()+1,&*ptrs.end()+1)
113   Записывает в preprocessed значение true
```

<a id="sym-1699017"></a>

## boost::multi_index::detail::random_access_index_loader_base::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 117 · function

```
size_type boost::multi_index::detail::random_access_index_loader_base::position(node_impl_pointer x) const
```

AST · строки 117–120

```
119 Возвращает (size_type)(x->up()-ptrs.begin())
```

<a id="sym-1699018"></a>

## boost::multi_index::detail::random_access_index_loader_base::next_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 122 · function

```
node_impl_pointer & boost::multi_index::detail::random_access_index_loader_base::next_at(size_type n) const
```

Границы Ctags · строки 122–125

```
124 Возвращает *ptrs.at(n)
```

<a id="sym-1699019"></a>

## boost::multi_index::detail::random_access_index_loader_base::prev_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 127 · function

```
node_impl_pointer & boost::multi_index::detail::random_access_index_loader_base::prev_at(size_type n) const
```

Границы Ctags · строки 127–130

```
129 Возвращает *(prev_spc.data()+n)
```

<a id="sym-1699020"></a>

## boost::multi_index::detail::random_access_index_loader_base::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 132 · function

```
node_impl_pointer & boost::multi_index::detail::random_access_index_loader_base::next(node_impl_pointer x) const
```

Границы Ctags · строки 132–135

```
134 Возвращает *(x->up())
```

<a id="sym-1699021"></a>

## boost::multi_index::detail::random_access_index_loader_base::prev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 137 · function

```
node_impl_pointer & boost::multi_index::detail::random_access_index_loader_base::prev(node_impl_pointer x) const
```

Границы Ctags · строки 137–140

```
139 Возвращает prev_at(position(x))
```

<a id="sym-1699022"></a>

## boost::multi_index::detail::random_access_index_loader::random_access_index_loader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 158 · function

```
boost::multi_index::detail::random_access_index_loader::random_access_index_loader(const Allocator & al_,ptr_array & ptrs_)
```

AST · строки 158–160

```
158 Инициализирует — : super(al_,ptrs_)
160 Пустое тело функции.
```

<a id="sym-1699023"></a>

## boost::multi_index::detail::random_access_index_loader::rearrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_loader.hpp, строка 162 · function

```
void boost::multi_index::detail::random_access_index_loader::rearrange(Node * position_,Node * x)
```

AST · строки 162–166

```
164 Вызывает super::rearrange( position_?position_->impl():node_impl_pointer(0),x->impl())
```

<a id="sym-1699024"></a>

## boost::multi_index::detail::random_access_index_node_impl::up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 46 · function

```
ptr_pointer & boost::multi_index::detail::random_access_index_node_impl::up()
```

Границы Ctags · строки 46–46

```
46 Возвращает up_
```

<a id="sym-1699025"></a>

## boost::multi_index::detail::random_access_index_node_impl::up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 47 · function

```
ptr_pointer boost::multi_index::detail::random_access_index_node_impl::up() const
```

AST · строки 47–47

```
47 Возвращает up_
```

<a id="sym-1699026"></a>

## boost::multi_index::detail::random_access_index_node_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 51 · function

```
void boost::multi_index::detail::random_access_index_node_impl::increment(pointer & x)
```

AST · строки 51–54

```
53 Записывает в x значение *(x->up()+1)
```

<a id="sym-1699027"></a>

## boost::multi_index::detail::random_access_index_node_impl::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 56 · function

```
void boost::multi_index::detail::random_access_index_node_impl::decrement(pointer & x)
```

AST · строки 56–59

```
58 Записывает в x значение *(x->up()-1)
```

<a id="sym-1699028"></a>

## boost::multi_index::detail::random_access_index_node_impl::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 61 · function

```
void boost::multi_index::detail::random_access_index_node_impl::advance(pointer & x,difference_type n)
```

AST · строки 61–64

```
63 Записывает в x значение *(x->up()+n)
```

<a id="sym-1699029"></a>

## boost::multi_index::detail::random_access_index_node_impl::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 66 · function

```
difference_type boost::multi_index::detail::random_access_index_node_impl::distance(pointer x,pointer y)
```

AST · строки 66–69

```
68 Возвращает static_cast<difference_type>(y->up()-x->up())
```

<a id="sym-1699030"></a>

## boost::multi_index::detail::random_access_index_node_impl::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 73 · function

```
void boost::multi_index::detail::random_access_index_node_impl::relocate(ptr_pointer pos,ptr_pointer x)
```

AST · строки 73–90

```
75 Объявляет — pointer n=*x;
76 Если (x<pos)
77   Вызывает extract(x,pos)
78   Записывает в *(pos-1) значение n
79   Записывает в n->up() значение pos-1
81 Иначе
82   Цикл с условием — while(x!=pos)
83     Записывает в *x значение *(x-1)
84     Записывает в (*x)->up() значение x
85     Операция — --x
87   Записывает в *pos значение n
88   Записывает в n->up() значение pos
```

<a id="sym-1699031"></a>

## boost::multi_index::detail::random_access_index_node_impl::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 92 · function

```
void boost::multi_index::detail::random_access_index_node_impl::relocate(ptr_pointer pos,ptr_pointer first,ptr_pointer last)
```

AST · строки 92–139

```
94 Объявляет — ptr_pointer begin,middle,end;
95 Если (pos<first)
96   Записывает в begin значение pos
97   Записывает в middle значение first
98   Записывает в end значение last
100 Иначе
101   Записывает в begin значение first
102   Записывает в middle значение last
103   Записывает в end значение pos
106 Объявляет — std::ptrdiff_t n=end-begin;
107 Объявляет — std::ptrdiff_t m=middle-begin;
108 Объявляет — std::ptrdiff_t n_m=n-m;
109 Объявляет — std::ptrdiff_t p=integer::gcd(n,m);
111 Цикл — for(std::ptrdiff_t i=0;i<p;++i)
112   Объявляет — pointer tmp=begin[i];
113   Цикл — for(std::ptrdiff_t j=i,k;;)
114     Если (j<n_m)
114       Записывает в k значение j+m
115     Иначе
115       Записывает в k значение j-n_m
116     Если (k==i)
117       Записывает в *(begin+j) значение tmp
118       Записывает в (*(begin+j))->up() значение begin+j
119       Выходит из ближайшего цикла или switch — break;
121     Иначе
122       Записывает в *(begin+j) значение *(begin+k)
123       Записывает в (*(begin+j))->up() значение begin+j
126     Если (k<n_m)
126       Записывает в j значение k+m
127     Иначе
127       Записывает в j значение k-n_m
128     Если (j==i)
129       Записывает в *(begin+k) значение tmp
130       Записывает в (*(begin+k))->up() значение begin+k
131       Выходит из ближайшего цикла или switch — break;
133     Иначе
134       Записывает в *(begin+k) значение *(begin+j)
135       Записывает в (*(begin+k))->up() значение begin+k
```

<a id="sym-1699032"></a>

## boost::multi_index::detail::random_access_index_node_impl::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 141 · function

```
void boost::multi_index::detail::random_access_index_node_impl::extract(ptr_pointer x,ptr_pointer pend)
```

AST · строки 141–149

```
143 Операция — --pend
144 Цикл с условием — while(x!=pend)
145   Записывает в *x значение *(x+1)
146   Записывает в (*x)->up() значение x
147   Операция — ++x
```

<a id="sym-1699033"></a>

## boost::multi_index::detail::random_access_index_node_impl::transfer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 151 · function

```
void boost::multi_index::detail::random_access_index_node_impl::transfer(ptr_pointer pbegin0,ptr_pointer pend0,ptr_pointer pbegin1)
```

AST · строки 151–159

```
154 Цикл с условием — while(pbegin0!=pend0)
155   Записывает в *pbegin1 значение *pbegin0++
156   Записывает в (*pbegin1)->up() значение pbegin1
157   Операция — ++pbegin1
```

<a id="sym-1699034"></a>

## boost::multi_index::detail::random_access_index_node_impl::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 161 · function

```
void boost::multi_index::detail::random_access_index_node_impl::reverse(ptr_pointer pbegin,ptr_pointer pend)
```

AST · строки 161–170

```
163 Объявляет — std::ptrdiff_t d=(pend-pbegin)/2;
164 Цикл — for(std::ptrdiff_t i=0;i<d;++i)
165   Вызывает std::swap(*pbegin,*--pend)
166   Записывает в (*pbegin)->up() значение pbegin
167   Записывает в (*pend)->up() значение pend
168   Операция — ++pbegin
```

<a id="sym-1699035"></a>

## boost::multi_index::detail::random_access_index_node_impl::gather_nulls

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 172 · function

```
ptr_pointer boost::multi_index::detail::random_access_index_node_impl::gather_nulls(ptr_pointer pbegin,ptr_pointer pend,ptr_pointer x)
```

AST · строки 172–189

```
175 Цикл — for(ptr_pointer p=pbegin;p!=x;++p)
176   Если (*p)
177     Записывает в *pbegin значение *p
178     Записывает в (*pbegin)->up() значение pbegin
179     Операция — ++pbegin
182 Цикл — for(ptr_pointer p=pend;p!=x;)
183   Если (*--p)
184     Записывает в *--pend значение *p
185     Записывает в (*pend)->up() значение pend
188 Возвращает pbegin
```

<a id="sym-1699036"></a>

## boost::multi_index::detail::random_access_index_node::up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 226 · function

```
impl_ptr_pointer & boost::multi_index::detail::random_access_index_node::up()
```

Возвращает результат trampoline::up без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 226–226

```
226 Возвращает trampoline::up()
```

<a id="sym-1699037"></a>

## boost::multi_index::detail::random_access_index_node::up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 227 · function

```
impl_ptr_pointer boost::multi_index::detail::random_access_index_node::up() const
```

Возвращает результат trampoline::up без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает trampoline::up()
```

<a id="sym-1699038"></a>

## boost::multi_index::detail::random_access_index_node::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 229 · function

```
impl_pointer boost::multi_index::detail::random_access_index_node::impl()
```

AST · строки 229–233

```
231 Возвращает static_cast<impl_pointer>( static_cast<impl_type*>(static_cast<trampoline*>(this)))
```

<a id="sym-1699039"></a>

## boost::multi_index::detail::random_access_index_node::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 235 · function

```
const_impl_pointer boost::multi_index::detail::random_access_index_node::impl() const
```

AST · строки 235–239

```
237 Возвращает static_cast<const_impl_pointer>( static_cast<const impl_type*>(static_cast<const trampoline*>(this)))
```

<a id="sym-1699040"></a>

## boost::multi_index::detail::random_access_index_node::from_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 241 · function

```
random_access_index_node * boost::multi_index::detail::random_access_index_node::from_impl(impl_pointer x)
```

AST · строки 241–247

```
243 Возвращает static_cast<random_access_index_node*>( static_cast<trampoline*>( raw_ptr<impl_type*>(x)))
```

<a id="sym-1699041"></a>

## boost::multi_index::detail::random_access_index_node::from_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 249 · function

```
const random_access_index_node * boost::multi_index::detail::random_access_index_node::from_impl(const_impl_pointer x)
```

AST · строки 249–255

```
251 Возвращает static_cast<const random_access_index_node*>( static_cast<const trampoline*>( raw_ptr<const impl_type*>(x)))
```

<a id="sym-1699042"></a>

## boost::multi_index::detail::random_access_index_node::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 259 · function

```
void boost::multi_index::detail::random_access_index_node::increment(random_access_index_node * & x)
```

AST · строки 259–264

```
261 Объявляет — impl_pointer xi=x->impl();
262 Вызывает trampoline::increment(xi)
263 Записывает в x значение from_impl(xi)
```

<a id="sym-1699043"></a>

## boost::multi_index::detail::random_access_index_node::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 266 · function

```
void boost::multi_index::detail::random_access_index_node::decrement(random_access_index_node * & x)
```

AST · строки 266–271

```
268 Объявляет — impl_pointer xi=x->impl();
269 Вызывает trampoline::decrement(xi)
270 Записывает в x значение from_impl(xi)
```

<a id="sym-1699044"></a>

## boost::multi_index::detail::random_access_index_node::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 273 · function

```
void boost::multi_index::detail::random_access_index_node::advance(random_access_index_node * & x,difference_type n)
```

AST · строки 273–278

```
275 Объявляет — impl_pointer xi=x->impl();
276 Вызывает trampoline::advance(xi,n)
277 Записывает в x значение from_impl(xi)
```

<a id="sym-1699045"></a>

## boost::multi_index::detail::random_access_index_node::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_node.hpp, строка 280 · function

```
difference_type boost::multi_index::detail::random_access_index_node::distance(random_access_index_node * x,random_access_index_node * y)
```

AST · строки 280–284

```
283 Возвращает trampoline::distance(x->impl(),y->impl())
```

<a id="sym-1699046"></a>

## boost::multi_index::detail::random_access_index_remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ops.hpp, строка 31 · function

```
Node * boost::multi_index::detail::random_access_index_remove(random_access_index_ptr_array<Allocator> & ptrs,Predicate pred)
```

AST · строки 31–52

```
34 Операция — typedef typename Node::value_type value_type;
35 Операция — typedef typename Node::impl_ptr_pointer impl_ptr_pointer;
37 Объявляет — impl_ptr_pointer first=ptrs.begin(), res=first, last=ptrs.end();
40 Цикл — for(;first!=last;++first)
41   Если (!pred( const_cast<const value_type&>(Node::from_impl(*first)->value())))
43     Если (first!=res)
44       Вызывает std::swap(*first,*res)
45       Записывает в (*first)->up() значение first
46       Записывает в (*res)->up() значение res
48     Операция — ++res
51 Возвращает Node::from_impl(*res)
```

<a id="sym-1699047"></a>

## boost::multi_index::detail::random_access_index_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ops.hpp, строка 55 · function

```
Node * boost::multi_index::detail::random_access_index_unique(random_access_index_ptr_array<Allocator> & ptrs,BinaryPredicate binary_pred)
```

AST · строки 55–80

```
58 Операция — typedef typename Node::value_type value_type;
59 Операция — typedef typename Node::impl_ptr_pointer impl_ptr_pointer;
61 Объявляет — impl_ptr_pointer first=ptrs.begin(), res=first, last=ptrs.end();
64 Если (first!=last)
65   Цикл — for(;++first!=last;)
66     Если (!binary_pred( const_cast<const value_type&>(Node::from_impl(*res)->value()), const_cast<const value_type&>(Node::from_impl(*first)->value())))
69       Операция — ++res
70       Если (first!=res)
71         Вызывает std::swap(*first,*res)
72         Записывает в (*first)->up() значение first
73         Записывает в (*res)->up() значение res
77   Операция — ++res
79 Возвращает Node::from_impl(*res)
```

<a id="sym-1699048"></a>

## boost::multi_index::detail::random_access_index_inplace_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ops.hpp, строка 83 · function

```
void boost::multi_index::detail::random_access_index_inplace_merge(const Allocator & al,random_access_index_ptr_array<Allocator> & ptrs,BOOST_DEDUCED_TYPENAME Node::impl_ptr_pointer first1,Compare comp)
```

AST · строки 83–118

```
88 Операция — typedef typename Node::value_type value_type;
89 Операция — typedef typename Node::impl_pointer impl_pointer;
90 Операция — typedef typename Node::impl_ptr_pointer impl_ptr_pointer;
92 Объявляет — auto_space<impl_pointer,Allocator> spc(al,ptrs.size());
94 Объявляет — impl_ptr_pointer first0=ptrs.begin(), last0=first1, last1=ptrs.end(), out=spc.data();
98 Цикл с условием — while(first0!=last0&&first1!=last1)
99   Если (comp( const_cast<const value_type&>(Node::from_impl(*first1)->value()), const_cast<const value_type&>(Node::from_impl(*first0)->value())))
102     Записывает в *out++ значение *first1++
104   Иначе
105     Записывает в *out++ значение *first0++
108 Вызывает std::copy(&*first0,&*last0,&*out)
109 Вызывает std::copy(&*first1,&*last1,&*out)
111 Записывает в first1 значение ptrs.begin()
112 Записывает в out значение spc.data()
113 Цикл с условием — while(first1!=last1)
114   Записывает в *first1 значение *out++
115   Записывает в (*first1)->up() значение first1
116   Операция — ++first1
```

<a id="sym-1699049"></a>

## boost::multi_index::detail::random_access_index_sort_compare::random_access_index_sort_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ops.hpp, строка 131 · function

```
boost::multi_index::detail::random_access_index_sort_compare::random_access_index_sort_compare(Compare comp_=Compare ())
```

AST · строки 131–131

```
131 Инициализирует — :comp(comp_)
131 Пустое тело функции.
```

<a id="sym-1699050"></a>

## boost::multi_index::detail::random_access_index_sort_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ops.hpp, строка 133 · function

```
bool boost::multi_index::detail::random_access_index_sort_compare::operator ()(typename Node::impl_pointer x,typename Node::impl_pointer y) const
```

AST · строки 133–141

```
136 Операция — typedef typename Node::value_type value_type;
138 Возвращает comp( const_cast<const value_type&>(Node::from_impl(x)->value()), const_cast<const value_type&>(Node::from_impl(y)->value()))
```

<a id="sym-1699051"></a>

## boost::multi_index::detail::random_access_index_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ops.hpp, строка 148 · function

```
void boost::multi_index::detail::random_access_index_sort(const Allocator & al,random_access_index_ptr_array<Allocator> & ptrs,Compare comp)
```

AST · строки 148–195

```
173 Если (ptrs.size()<=1)
173   Завершает вызов без значения
175 Операция — typedef typename Node::impl_pointer impl_pointer;
176 Операция — typedef typename Node::impl_ptr_pointer impl_ptr_pointer;
177 Операция — typedef random_access_index_sort_compare< Node,Compare> ptr_compare;
180 Объявляет — impl_ptr_pointer first=ptrs.begin();
181 Объявляет — impl_ptr_pointer last=ptrs.end();
182 Объявляет — auto_space< impl_pointer, Allocator> spc(al,ptrs.size());
185 Объявляет — impl_ptr_pointer buf=spc.data();
187 Вызывает std::copy(&*first,&*last,&*buf)
188 Вызывает std::stable_sort(&*buf,&*buf+ptrs.size(),ptr_compare(comp))
190 Цикл с условием — while(first!=last)
191   Записывает в *first значение *buf++
192   Записывает в (*first)->up() значение first
193   Операция — ++first
```

<a id="sym-1699052"></a>

## boost::multi_index::detail::random_access_index_ptr_array::random_access_index_ptr_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 50 · function

```
boost::multi_index::detail::random_access_index_ptr_array::random_access_index_ptr_array(const Allocator & al,value_type end_,size_type sz)
```

AST · строки 50–58

```
51 Инициализирует — : size_(sz), capacity_(sz), spc(al,capacity_+1)
56 Записывает в *end() значение end_
57 Записывает в end_->up() значение end()
```

<a id="sym-1699053"></a>

## boost::multi_index::detail::random_access_index_ptr_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 60 · function

```
size_type boost::multi_index::detail::random_access_index_ptr_array::size() const
```

AST · строки 60–60

```
60 Возвращает size_
```

<a id="sym-1699054"></a>

## boost::multi_index::detail::random_access_index_ptr_array::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 61 · function

```
size_type boost::multi_index::detail::random_access_index_ptr_array::capacity() const
```

AST · строки 61–61

```
61 Возвращает capacity_
```

<a id="sym-1699055"></a>

## boost::multi_index::detail::random_access_index_ptr_array::room_for_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 63 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::room_for_one()
```

AST · строки 63–68

```
65 Если (size_==capacity_)
66   Вызывает reserve(capacity_<=10?15:capacity_+capacity_/2)
```

<a id="sym-1699056"></a>

## boost::multi_index::detail::random_access_index_ptr_array::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 70 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::reserve(size_type c)
```

AST · строки 70–73

```
72 Если (c>capacity_)
72   Вызывает set_capacity(c)
```

<a id="sym-1699057"></a>

## boost::multi_index::detail::random_access_index_ptr_array::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 75 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::shrink_to_fit()
```

AST · строки 75–78

```
77 Если (capacity_>size_)
77   Вызывает set_capacity(size_)
```

<a id="sym-1699058"></a>

## boost::multi_index::detail::random_access_index_ptr_array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 80 · function

```
pointer boost::multi_index::detail::random_access_index_ptr_array::begin() const
```

Возвращает результат ptrs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает ptrs()
```

<a id="sym-1699059"></a>

## boost::multi_index::detail::random_access_index_ptr_array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 81 · function

```
pointer boost::multi_index::detail::random_access_index_ptr_array::end() const
```

AST · строки 81–81

```
81 Возвращает ptrs()+size_
```

<a id="sym-1699060"></a>

## boost::multi_index::detail::random_access_index_ptr_array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 82 · function

```
pointer boost::multi_index::detail::random_access_index_ptr_array::at(size_type n) const
```

AST · строки 82–82

```
82 Возвращает ptrs()+n
```

<a id="sym-1699061"></a>

## boost::multi_index::detail::random_access_index_ptr_array::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 84 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::push_back(value_type x)
```

AST · строки 84–91

```
86 Записывает в *(end()+1) значение *end()
87 Записывает в (*(end()+1))->up() значение end()+1
88 Записывает в *end() значение x
89 Записывает в (*end())->up() значение end()
90 Операция — ++size_
```

<a id="sym-1699062"></a>

## boost::multi_index::detail::random_access_index_ptr_array::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 93 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::erase(value_type x)
```

AST · строки 93–97

```
95 Вызывает node_impl_type::extract(x->up(),end()+1)
96 Операция — --size_
```

<a id="sym-1699063"></a>

## boost::multi_index::detail::random_access_index_ptr_array::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 99 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::clear()
```

AST · строки 99–104

```
101 Записывает в *begin() значение *end()
102 Записывает в (*begin())->up() значение begin()
103 Записывает в size_ значение 0
```

<a id="sym-1699064"></a>

## boost::multi_index::detail::random_access_index_ptr_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 106 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::swap(random_access_index_ptr_array & x)
```

AST · строки 106–111

```
108 Вызывает std::swap(size_,x.size_)
109 Вызывает std::swap(capacity_,x.capacity_)
110 Вызывает spc.swap(x.spc)
```

<a id="sym-1699065"></a>

## boost::multi_index::detail::random_access_index_ptr_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 114 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::swap(random_access_index_ptr_array & x,BoolConstant swap_allocators)
```

AST · строки 114–119

```
116 Вызывает std::swap(size_,x.size_)
117 Вызывает std::swap(capacity_,x.capacity_)
118 Вызывает spc.swap(x.spc,swap_allocators)
```

<a id="sym-1699066"></a>

## boost::multi_index::detail::random_access_index_ptr_array::ptrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 126 · function

```
pointer boost::multi_index::detail::random_access_index_ptr_array::ptrs() const
```

Возвращает результат spc.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает spc.data()
```

<a id="sym-1699067"></a>

## boost::multi_index::detail::random_access_index_ptr_array::set_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 131 · function

```
void boost::multi_index::detail::random_access_index_ptr_array::set_capacity(size_type c)
```

AST · строки 131–137

```
133 Объявляет — auto_space<value_type,Allocator> spc1(spc.get_allocator(),c+1);
134 Вызывает node_impl_type::transfer(begin(),end()+1,spc1.data())
135 Вызывает spc.swap(spc1)
136 Записывает в capacity_ значение c
```

<a id="sym-1699068"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_index_ptr_array.hpp, строка 141 · function

```
void boost::multi_index::detail::swap(random_access_index_ptr_array<Allocator> & x,random_access_index_ptr_array<Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 141–146

```
145 Вызывает x.swap(y)
```

<a id="sym-1699069"></a>

## boost::multi_index::detail::rnd_node_iterator::rnd_node_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 42 · function

```
boost::multi_index::detail::rnd_node_iterator::rnd_node_iterator()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1699070"></a>

## boost::multi_index::detail::rnd_node_iterator::rnd_node_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 43 · function

```
boost::multi_index::detail::rnd_node_iterator::rnd_node_iterator(Node * node_)
```

AST · строки 43–43

```
43 Инициализирует — :node(node_)
43 Пустое тело функции.
```

<a id="sym-1699071"></a>

## boost::multi_index::detail::rnd_node_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 45 · function

```
const typename Node::value_type & boost::multi_index::detail::rnd_node_iterator::operator *() const
```

Возвращает результат node->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–48

```
47 Возвращает node->value()
```

<a id="sym-1699072"></a>

## boost::multi_index::detail::rnd_node_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 50 · function

```
rnd_node_iterator & boost::multi_index::detail::rnd_node_iterator::operator ++()
```

Границы Ctags · строки 50–54

```
52 Вызывает Node::increment(node)
53 Возвращает *this
```

<a id="sym-1699073"></a>

## boost::multi_index::detail::rnd_node_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 56 · function

```
rnd_node_iterator & boost::multi_index::detail::rnd_node_iterator::operator --()
```

Границы Ctags · строки 56–60

```
58 Вызывает Node::decrement(node)
59 Возвращает *this
```

<a id="sym-1699074"></a>

## boost::multi_index::detail::rnd_node_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 62 · function

```
rnd_node_iterator & boost::multi_index::detail::rnd_node_iterator::operator +=(typename Node::difference_type n)
```

Границы Ctags · строки 62–66

```
64 Вызывает Node::advance(node,n)
65 Возвращает *this
```

<a id="sym-1699075"></a>

## boost::multi_index::detail::rnd_node_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 68 · function

```
rnd_node_iterator & boost::multi_index::detail::rnd_node_iterator::operator -=(typename Node::difference_type n)
```

Границы Ctags · строки 68–72

```
70 Вызывает Node::advance(node,-n)
71 Возвращает *this
```

<a id="sym-1699076"></a>

## boost::multi_index::detail::rnd_node_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 80 · function

```
void boost::multi_index::detail::rnd_node_iterator::serialize(Archive & ar,const unsigned int version)
```

Передаёт управление core::split_member с аргументами ar,*this,version. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает core::split_member(ar,*this,version)
```

<a id="sym-1699077"></a>

## boost::multi_index::detail::rnd_node_iterator::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 88 · function

```
void boost::multi_index::detail::rnd_node_iterator::save(Archive & ar,const unsigned int) const
```

AST · строки 88–92

```
90 Объявляет — node_base_type* bnode=node;
91 Операция — ar<<core::make_nvp("pointer",bnode)
```

<a id="sym-1699078"></a>

## boost::multi_index::detail::rnd_node_iterator::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 95 · function

```
void boost::multi_index::detail::rnd_node_iterator::load(Archive & ar,const unsigned int)
```

AST · строки 95–100

```
97 Объявляет — node_base_type* bnode;
98 Операция — ar>>core::make_nvp("pointer",bnode)
99 Записывает в node значение static_cast<Node*>(bnode)
```

<a id="sym-1699079"></a>

## boost::multi_index::detail::rnd_node_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 107 · function

```
Node * boost::multi_index::detail::rnd_node_iterator::get_node() const
```

AST · строки 107–107

```
107 Возвращает node
```

<a id="sym-1699080"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 114 · function

```
bool boost::multi_index::detail::operator ==(const rnd_node_iterator<Node> & x,const rnd_node_iterator<Node> & y)
```

AST · строки 114–119

```
118 Возвращает x.get_node()==y.get_node()
```

<a id="sym-1699081"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 122 · function

```
bool boost::multi_index::detail::operator <(const rnd_node_iterator<Node> & x,const rnd_node_iterator<Node> & y)
```

AST · строки 122–127

```
126 Возвращает Node::distance(x.get_node(),y.get_node())>0
```

<a id="sym-1699082"></a>

## boost::multi_index::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnd_node_iterator.hpp, строка 130 · function

```
Node::difference_type boost::multi_index::detail::operator -(const rnd_node_iterator<Node> & x,const rnd_node_iterator<Node> & y)
```

AST · строки 130–135

```
134 Возвращает Node::distance(y.get_node(),x.get_node())
```

<a id="sym-1699083"></a>

## boost::multi_index::detail::ranked_node_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 41 · function

```
ranked_node_size_type<Pointer>::type boost::multi_index::detail::ranked_node_size(Pointer x)
```

AST · строки 41–44

```
43 Возвращает x!=Pointer(0)?x->size:0
```

<a id="sym-1699084"></a>

## boost::multi_index::detail::ranked_index_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 47 · function

```
Pointer boost::multi_index::detail::ranked_index_nth(BOOST_DEDUCED_TYPENAME ranked_node_size_type<Pointer>::type n,Pointer end_)
```

AST · строки 47–64

```
50 Операция — typedef typename ranked_node_size_type<Pointer>::type size_type;
52 Объявляет — Pointer top=end_->parent();
53 Если (top==Pointer(0)||n>=top->size)
53   Возвращает end_
55 Цикл — for(;;)
56   Объявляет — size_type s=ranked_node_size(top->left());
57   Если (n==s)
57     Возвращает top
58   Если (n<s)
58     Записывает в top значение top->left()
59   Иначе
60     Записывает в top значение top->right()
61     Обновляет n операцией -= с s+1
```

<a id="sym-1699085"></a>

## boost::multi_index::detail::ranked_index_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 68 · function

```
ranked_node_size_type<Pointer>::type boost::multi_index::detail::ranked_index_rank(Pointer x,Pointer end_)
```

AST · строки 68–85

```
70 Операция — typedef typename ranked_node_size_type<Pointer>::type size_type;
72 Объявляет — Pointer top=end_->parent();
73 Если (top==Pointer(0))
73   Возвращает 0
74 Если (x==end_)
74   Возвращает top->size
76 Объявляет — size_type s=ranked_node_size(x->left());
77 Цикл с условием — while(x!=top)
78   Объявляет — Pointer z=x->parent();
79   Если (x==z->right())
80     Обновляет s операцией += с ranked_node_size(z->left())+1
82   Записывает в x значение z
84 Возвращает s
```

<a id="sym-1699086"></a>

## boost::multi_index::detail::ranked_index_find_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 91 · function

```
Node::size_type boost::multi_index::detail::ranked_index_find_rank(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp)
```

AST · строки 91–102

```
95 Операция — typedef typename KeyFromValue::result_type key_type;
97 Возвращает ranked_index_find_rank( top,y,key,x,comp, mpl::and_< promotes_1st_arg<CompatibleCompare,CompatibleKey,key_type>, promotes_2nd_arg<CompatibleCompare,key_type,CompatibleKey> >())
```

<a id="sym-1699087"></a>

## boost::multi_index::detail::ranked_index_find_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 108 · function

```
Node::size_type boost::multi_index::detail::ranked_index_find_rank(Node * top,Node * y,const KeyFromValue & key,const BOOST_DEDUCED_TYPENAME KeyFromValue::result_type & x,const CompatibleCompare & comp,mpl::true_)
```

AST · строки 108–114

```
113 Возвращает ranked_index_find_rank(top,y,key,x,comp,mpl::false_())
```

<a id="sym-1699088"></a>

## boost::multi_index::detail::ranked_index_find_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 120 · function

```
Node::size_type boost::multi_index::detail::ranked_index_find_rank(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp,mpl::false_)
```

AST · строки 120–142

```
124 Операция — typedef typename Node::size_type size_type;
126 Если (!top)
126   Возвращает 0
128 Объявляет — size_type s=top->impl()->size, s0=s;
130 Объявляет — Node* y0=y;
132 Тело цикла — do
133   Если (!comp(key(top->value()),x))
134     Записывает в y значение top
135     Обновляет s операцией -= с ranked_node_size(y->right())+1
136     Записывает в top значение Node::from_impl(top->left())
138   Иначе
138     Записывает в top значение Node::from_impl(top->right())
132 Условие продолжения — (top)
141 Возвращает (y==y0||comp(x,key(y->value())))?s0:s
```

<a id="sym-1699089"></a>

## boost::multi_index::detail::ranked_index_lower_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 148 · function

```
Node::size_type boost::multi_index::detail::ranked_index_lower_bound_rank(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp)
```

AST · строки 148–157

```
152 Операция — typedef typename KeyFromValue::result_type key_type;
154 Возвращает ranked_index_lower_bound_rank( top,y,key,x,comp, promotes_2nd_arg<CompatibleCompare,key_type,CompatibleKey>())
```

<a id="sym-1699090"></a>

## boost::multi_index::detail::ranked_index_lower_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 163 · function

```
Node::size_type boost::multi_index::detail::ranked_index_lower_bound_rank(Node * top,Node * y,const KeyFromValue & key,const BOOST_DEDUCED_TYPENAME KeyFromValue::result_type & x,const CompatibleCompare & comp,mpl::true_)
```

AST · строки 163–169

```
168 Возвращает ranked_index_lower_bound_rank(top,y,key,x,comp,mpl::false_())
```

<a id="sym-1699091"></a>

## boost::multi_index::detail::ranked_index_lower_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 175 · function

```
Node::size_type boost::multi_index::detail::ranked_index_lower_bound_rank(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp,mpl::false_)
```

AST · строки 175–195

```
179 Операция — typedef typename Node::size_type size_type;
181 Если (!top)
181   Возвращает 0
183 Объявляет — size_type s=top->impl()->size;
185 Тело цикла — do
186   Если (!comp(key(top->value()),x))
187     Записывает в y значение top
188     Обновляет s операцией -= с ranked_node_size(y->right())+1
189     Записывает в top значение Node::from_impl(top->left())
191   Иначе
191     Записывает в top значение Node::from_impl(top->right())
185 Условие продолжения — (top)
194 Возвращает s
```

<a id="sym-1699092"></a>

## boost::multi_index::detail::ranked_index_upper_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 201 · function

```
Node::size_type boost::multi_index::detail::ranked_index_upper_bound_rank(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp)
```

AST · строки 201–210

```
205 Операция — typedef typename KeyFromValue::result_type key_type;
207 Возвращает ranked_index_upper_bound_rank( top,y,key,x,comp, promotes_1st_arg<CompatibleCompare,CompatibleKey,key_type>())
```

<a id="sym-1699093"></a>

## boost::multi_index::detail::ranked_index_upper_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 216 · function

```
Node::size_type boost::multi_index::detail::ranked_index_upper_bound_rank(Node * top,Node * y,const KeyFromValue & key,const BOOST_DEDUCED_TYPENAME KeyFromValue::result_type & x,const CompatibleCompare & comp,mpl::true_)
```

AST · строки 216–222

```
221 Возвращает ranked_index_upper_bound_rank(top,y,key,x,comp,mpl::false_())
```

<a id="sym-1699094"></a>

## boost::multi_index::detail::ranked_index_upper_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 228 · function

```
Node::size_type boost::multi_index::detail::ranked_index_upper_bound_rank(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp,mpl::false_)
```

AST · строки 228–248

```
232 Операция — typedef typename Node::size_type size_type;
234 Если (!top)
234   Возвращает 0
236 Объявляет — size_type s=top->impl()->size;
238 Тело цикла — do
239   Если (comp(x,key(top->value())))
240     Записывает в y значение top
241     Обновляет s операцией -= с ranked_node_size(y->right())+1
242     Записывает в top значение Node::from_impl(top->left())
244   Иначе
244     Записывает в top значение Node::from_impl(top->right())
238 Условие продолжения — (top)
247 Возвращает s
```

<a id="sym-1699095"></a>

## boost::multi_index::detail::ranked_index_equal_range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 255 · function

```
std::pair<typename Node::size_type,typename Node::size_type> boost::multi_index::detail::ranked_index_equal_range_rank(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp)
```

AST · строки 255–266

```
259 Операция — typedef typename KeyFromValue::result_type key_type;
261 Возвращает ranked_index_equal_range_rank( top,y,key,x,comp, mpl::and_< promotes_1st_arg<CompatibleCompare,CompatibleKey,key_type>, promotes_2nd_arg<CompatibleCompare,key_type,CompatibleKey> >())
```

<a id="sym-1699096"></a>

## boost::multi_index::detail::ranked_index_equal_range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 273 · function

```
std::pair<typename Node::size_type,typename Node::size_type> boost::multi_index::detail::ranked_index_equal_range_rank(Node * top,Node * y,const KeyFromValue & key,const BOOST_DEDUCED_TYPENAME KeyFromValue::result_type & x,const CompatibleCompare & comp,mpl::true_)
```

AST · строки 273–279

```
278 Возвращает ranked_index_equal_range_rank(top,y,key,x,comp,mpl::false_())
```

<a id="sym-1699097"></a>

## boost::multi_index::detail::ranked_index_equal_range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/rnk_index_ops.hpp, строка 286 · function

```
std::pair<typename Node::size_type,typename Node::size_type> boost::multi_index::detail::ranked_index_equal_range_rank(Node * top,Node * y,const KeyFromValue & key,const CompatibleKey & x,const CompatibleCompare & comp,mpl::false_)
```

AST · строки 286–317

```
290 Операция — typedef typename Node::size_type size_type;
292 Если (!top)
292   Возвращает std::pair<size_type,size_type>(0,0)
294 Объявляет — size_type s=top->impl()->size;
296 Тело цикла — do
297   Если (comp(key(top->value()),x))
298     Записывает в top значение Node::from_impl(top->right())
300   Иначе
300     Если (comp(x,key(top->value())))
301       Записывает в y значение top
302       Обновляет s операцией -= с ranked_node_size(y->right())+1
303       Записывает в top значение Node::from_impl(top->left())
305     Иначе
306       Возвращает std::pair<size_type,size_type>( s-top->impl()->size+ ranked_index_lower_bound_rank( Node::from_impl(top->left()),top,key,x,comp,mpl::false_()), s-ranked_node_size(top->right())+ ranked_index_upper_bound_rank( Node::from_impl(top->right()),y,key,x,comp,mpl::false_()))
296 Условие продолжения — (top)
316 Возвращает std::pair<size_type,size_type>(s,s)
```

<a id="sym-1699098"></a>

## boost::multi_index::safe_mode::check_valid_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 150 · function

```
bool boost::multi_index::safe_mode::check_valid_iterator(const Iterator & it)
```

AST · строки 150–153

```
152 Возвращает it.valid()||it.unchecked()
```

<a id="sym-1699099"></a>

## boost::multi_index::safe_mode::check_dereferenceable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 156 · function

```
bool boost::multi_index::safe_mode::check_dereferenceable_iterator(const Iterator & it)
```

AST · строки 156–159

```
158 Возвращает (it.valid()&&it!=it.owner()->end())||it.unchecked()
```

<a id="sym-1699100"></a>

## boost::multi_index::safe_mode::check_incrementable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 162 · function

```
bool boost::multi_index::safe_mode::check_incrementable_iterator(const Iterator & it)
```

AST · строки 162–165

```
164 Возвращает (it.valid()&&it!=it.owner()->end())||it.unchecked()
```

<a id="sym-1699101"></a>

## boost::multi_index::safe_mode::check_decrementable_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 168 · function

```
bool boost::multi_index::safe_mode::check_decrementable_iterator(const Iterator & it)
```

AST · строки 168–171

```
170 Возвращает (it.valid()&&it!=it.owner()->begin())||it.unchecked()
```

<a id="sym-1699102"></a>

## boost::multi_index::safe_mode::check_is_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 174 · function

```
bool boost::multi_index::safe_mode::check_is_owner(const Iterator & it,const Container & cont)
```

AST · строки 174–180

```
177 Возвращает (it.valid()&& it.owner()->container()==cont.end().owner()->container()) ||it.unchecked()
```

<a id="sym-1699103"></a>

## boost::multi_index::safe_mode::check_belongs_in_some_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 183 · function

```
bool boost::multi_index::safe_mode::check_belongs_in_some_index(const Iterator & it,const MultiIndexContainer & cont)
```

AST · строки 183–188

```
186 Возвращает (it.valid()&&it.owner()->end().get_node()==cont.end().get_node()) ||it.unchecked()
```

<a id="sym-1699104"></a>

## boost::multi_index::safe_mode::check_same_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 191 · function

```
bool boost::multi_index::safe_mode::check_same_owner(const Iterator & it0,const Iterator & it1)
```

AST · строки 191–196

```
193 Возвращает (it0.valid()&&it1.valid()&& it0.owner()->container()==it1.owner()->container()) ||it0.unchecked()||it1.unchecked()
```

<a id="sym-1699105"></a>

## boost::multi_index::safe_mode::check_valid_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 199 · function

```
bool boost::multi_index::safe_mode::check_valid_range(const Iterator & it0,const Iterator & it1)
```

AST · строки 199–213

```
201 Если (!check_same_owner(it0,it1))
201   Возвращает false
203 Если (it0.valid())
204   Объявляет — Iterator last=it0.owner()->end();
205   Если (it1==last)
205     Возвращает true
207   Цикл — for(Iterator first=it0;first!=last;++first)
208     Если (first==it1)
208       Возвращает true
210   Возвращает false
212 Возвращает true
```

<a id="sym-1699106"></a>

## boost::multi_index::safe_mode::check_outside_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 216 · function

```
bool boost::multi_index::safe_mode::check_outside_range(const Iterator & it,const Iterator & it0,const Iterator & it1)
```

AST · строки 216–237

```
219 Если (!check_same_owner(it0,it1))
219   Возвращает false
221 Если (it0.valid())
222   Объявляет — Iterator last=it0.owner()->end();
223   Объявляет — bool found=false;
225   Объявляет — Iterator first=it0;
226   Цикл — for(;first!=last;++first)
227     Если (first==it1)
227       Выходит из ближайшего цикла или switch — break;
231     Если (first==it)
231       Записывает в found значение true
233   Если (first!=it1)
233     Возвращает false
234   Возвращает !found
236 Возвращает true
```

<a id="sym-1699107"></a>

## boost::multi_index::safe_mode::check_outside_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 240 · function

```
bool boost::multi_index::safe_mode::check_outside_range(const Iterator1 & it,const Iterator2 & it0,const Iterator2 & it1)
```

AST · строки 240–259

```
243 Если (it.valid()&&it!=it.owner()->end()&&it0.valid())
244   Объявляет — Iterator2 last=it0.owner()->end();
245   Объявляет — bool found=false;
247   Объявляет — Iterator2 first=it0;
248   Цикл — for(;first!=last;++first)
249     Если (first==it1)
249       Выходит из ближайшего цикла или switch — break;
253     Если (boost::addressof(*first)==boost::addressof(*it))
253       Записывает в found значение true
255   Если (first!=it1)
255     Возвращает false
256   Возвращает !found
258 Возвращает true
```

<a id="sym-1699108"></a>

## boost::multi_index::safe_mode::check_in_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 262 · function

```
bool boost::multi_index::safe_mode::check_in_bounds(const Iterator & it,Difference n)
```

AST · строки 262–268

```
264 Если (it.unchecked())
264   Возвращает true
265 Если (!it.valid())
265   Возвращает false
266 Если (n>0)
266   Возвращает it.owner()->end()-it>=n
267 Иначе
267   Возвращает it.owner()->begin()-it<=n
```

<a id="sym-1699109"></a>

## boost::multi_index::safe_mode::check_different_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 271 · function

```
bool boost::multi_index::safe_mode::check_different_container(const Container & cont0,const Container & cont1)
```

AST · строки 271–275

```
274 Возвращает &cont0!=&cont1
```

<a id="sym-1699110"></a>

## boost::multi_index::safe_mode::check_different_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 278 · function

```
bool boost::multi_index::safe_mode::check_different_container(const Container1 &,const Container2 &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 278–281

```
280 Возвращает true
```

<a id="sym-1699111"></a>

## boost::multi_index::safe_mode::check_equal_allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 284 · function

```
bool boost::multi_index::safe_mode::check_equal_allocators(const Container0 & cont0,const Container1 & cont1)
```

AST · строки 284–288

```
287 Возвращает cont0.get_allocator()==cont1.get_allocator()
```

<a id="sym-1699112"></a>

## boost::multi_index::safe_mode::detach_equivalent_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 293 · prototype

```
void boost::multi_index::safe_mode::detach_equivalent_iterators(Iterator &)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699154)

<a id="sym-1699113"></a>

## boost::multi_index::safe_mode::safe_mode_detail::transfer_equivalent_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 301 · prototype

```
void boost::multi_index::safe_mode::safe_mode_detail::transfer_equivalent_iterators(Dst &,Iterator,boost::true_type)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699156)

<a id="sym-1699114"></a>

## boost::multi_index::safe_mode::safe_mode_detail::transfer_equivalent_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 303 · prototype

```
void boost::multi_index::safe_mode::safe_mode_detail::transfer_equivalent_iterators(Dst &,Iterator &,boost::false_type)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699157)

<a id="sym-1699115"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 308 · function

```
bool boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::valid() const
```

Результат определяет оператор != для левого операнда cont и правого операнда 0.

AST · строки 308–308

```
308 Возвращает cont!=0
```

<a id="sym-1699116"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 309 · function

```
bool boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::unchecked() const
```

AST · строки 309–309

```
309 Возвращает unchecked_
```

<a id="sym-1699117"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 311 · prototype

```
void boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::detach()
```

[Разбор связанной реализации](symbols-1700.md#sym-1699130)

<a id="sym-1699118"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::uncheck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 313 · function

```
void boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::uncheck()
```

AST · строки 313–317

```
315 Вызывает detach()
316 Записывает в unchecked_ значение true
```

<a id="sym-1699119"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::safe_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 320 · function

```
boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::safe_iterator_base()
```

AST · строки 320–320

```
320 Инициализирует — :cont(0),next(0),unchecked_(false)
320 Пустое тело функции.
```

<a id="sym-1699120"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::safe_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 322 · function

```
boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::safe_iterator_base(safe_container_base * cont_)
```

AST · строки 322–326

```
322 Инициализирует — : unchecked_(false)
325 Вызывает attach(cont_)
```

<a id="sym-1699121"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::safe_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 328 · function

```
boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::safe_iterator_base(const safe_iterator_base & it)
```

AST · строки 328–332

```
328 Инициализирует — : unchecked_(it.unchecked_)
331 Вызывает attach(it.cont)
```

<a id="sym-1699122"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 334 · function

```
safe_iterator_base & boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::operator =(const safe_iterator_base & it)
```

Границы Ctags · строки 334–343

```
336 Записывает в unchecked_ значение it.unchecked_
337 Объявляет — safe_container_base* new_cont=it.cont;
338 Если (cont!=new_cont)
339   Вызывает detach()
340   Вызывает attach(new_cont)
342 Возвращает *this
```

<a id="sym-1699123"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::~safe_iterator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 345 · function

```
boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::~safe_iterator_base()
```

Передаёт управление detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает detach()
```

<a id="sym-1699124"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 350 · function

```
const safe_container_base * boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::owner() const
```

AST · строки 350–350

```
350 Возвращает cont
```

<a id="sym-1699125"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 365 · prototype

```
void boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::attach(safe_container_base * cont_)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699129)

<a id="sym-1699126"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_container_base::safe_container_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 375 · function

```
boost::multi_index::safe_mode::safe_mode_detail::safe_container_base::safe_container_base()
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1699127"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_container_base::~safe_container_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 388 · function

```
boost::multi_index::safe_mode::safe_mode_detail::safe_container_base::~safe_container_base()
```

AST · строки 388–396

```
394 Цикл — for(safe_iterator_base* it=header.next;it;it=it->next)
394   Записывает в it->cont значение 0
395 Записывает в header.next значение 0
```

<a id="sym-1699128"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_container_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 398 · function

```
void boost::multi_index::safe_mode::safe_mode_detail::safe_container_base::swap(safe_container_base & x)
```

AST · строки 398–404

```
400 Цикл — for(safe_iterator_base* it0=header.next;it0;it0=it0->next)
400   Записывает в it0->cont значение &x
401 Цикл — for(safe_iterator_base* it1=x.header.next;it1;it1=it1->next)
401   Записывает в it1->cont значение this
402 Вызывает std::swap(header.cont,x.header.cont)
403 Вызывает std::swap(header.next,x.header.next)
```

<a id="sym-1699129"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 413 · function

```
void boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::attach(safe_container_base * cont_)
```

AST · строки 413–424

```
415 Записывает в cont значение cont_
416 Если (cont)
417   Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
418     Объявляет — boost::detail::lightweight_mutex::scoped_lock lock(cont->mutex);
421   Записывает в next значение cont->header.next
422   Записывает в cont->header.next значение this
```

<a id="sym-1699130"></a>

## boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 426 · function

```
void boost::multi_index::safe_mode::safe_mode_detail::safe_iterator_base::detach()
```

AST · строки 426–438

```
428 Если (cont)
429   Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
430     Объявляет — boost::detail::lightweight_mutex::scoped_lock lock(cont->mutex);
433   Объявляет — safe_iterator_base *prev_,*next_;
434   Цикл — for(prev_=&cont->header;(next_=prev_->next)!=this;prev_=next_)
435   Записывает в prev_->next значение next
436   Записывает в cont значение 0
```

<a id="sym-1699131"></a>

## boost::multi_index::safe_mode::safe_iterator::safe_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 461 · function

```
boost::multi_index::safe_mode::safe_iterator::safe_iterator()
```

AST · строки 461–461

```
461 Пустое тело функции.
```

<a id="sym-1699132"></a>

## boost::multi_index::safe_mode::safe_iterator::safe_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 462 · function

```
boost::multi_index::safe_mode::safe_iterator::safe_iterator(safe_container<safe_iterator> * cont_)
```

AST · строки 462–463

```
462 Инициализирует — : safe_super(cont_)
463 Пустое тело функции.
```

<a id="sym-1699133"></a>

## boost::multi_index::safe_mode::safe_iterator::safe_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 465 · function

```
boost::multi_index::safe_mode::safe_iterator::safe_iterator(const T0 & t0,safe_container<safe_iterator> * cont_)
```

AST · строки 465–466

```
465 Инициализирует — : super(Iterator(t0)),safe_super(cont_)
466 Пустое тело функции.
```

<a id="sym-1699134"></a>

## boost::multi_index::safe_mode::safe_iterator::safe_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 468 · function

```
boost::multi_index::safe_mode::safe_iterator::safe_iterator(const T0 & t0,const T1 & t1,safe_container<safe_iterator> * cont_)
```

AST · строки 468–470

```
469 Инициализирует — : super(Iterator(t0,t1)),safe_super(cont_)
470 Пустое тело функции.
```

<a id="sym-1699135"></a>

## boost::multi_index::safe_mode::safe_iterator::safe_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 471 · function

```
boost::multi_index::safe_mode::safe_iterator::safe_iterator(const safe_iterator & x)
```

AST · строки 471–471

```
471 Инициализирует — :super(x),safe_super(x)
471 Пустое тело функции.
```

<a id="sym-1699136"></a>

## boost::multi_index::safe_mode::safe_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 473 · function

```
safe_iterator & boost::multi_index::safe_mode::safe_iterator::operator =(const safe_iterator & x)
```

Границы Ctags · строки 473–479

```
475 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(x)
476 Записывает в this->base_reference() значение x.base_reference()
477 Вызывает safe_super::operator=(x)
478 Возвращает *this
```

<a id="sym-1699137"></a>

## boost::multi_index::safe_mode::safe_iterator::owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 481 · function

```
const safe_container<safe_iterator> * boost::multi_index::safe_mode::safe_iterator::owner() const
```

AST · строки 481–486

```
483 Возвращает static_cast<const safe_container<safe_iterator>*>( this->safe_super::owner())
```

<a id="sym-1699138"></a>

## boost::multi_index::safe_mode::safe_iterator::get_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 492 · function

```
node_type * boost::multi_index::safe_mode::safe_iterator::get_node() const
```

AST · строки 492–492

```
492 Возвращает this->base_reference().get_node()
```

<a id="sym-1699139"></a>

## boost::multi_index::safe_mode::safe_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 497 · function

```
reference boost::multi_index::safe_mode::safe_iterator::dereference() const
```

AST · строки 497–502

```
499 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(*this)
500 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(*this)
501 Возвращает *(this->base_reference())
```

<a id="sym-1699140"></a>

## boost::multi_index::safe_mode::safe_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 504 · function

```
bool boost::multi_index::safe_mode::safe_iterator::equal(const safe_iterator & x) const
```

AST · строки 504–510

```
506 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(*this)
507 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(x)
508 Вызывает BOOST_MULTI_INDEX_CHECK_SAME_OWNER(*this,x)
509 Возвращает this->base_reference()==x.base_reference()
```

<a id="sym-1699141"></a>

## boost::multi_index::safe_mode::safe_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 512 · function

```
void boost::multi_index::safe_mode::safe_iterator::increment()
```

AST · строки 512–517

```
514 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(*this)
515 Вызывает BOOST_MULTI_INDEX_CHECK_INCREMENTABLE_ITERATOR(*this)
516 Операция — ++(this->base_reference())
```

<a id="sym-1699142"></a>

## boost::multi_index::safe_mode::safe_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 519 · function

```
void boost::multi_index::safe_mode::safe_iterator::decrement()
```

AST · строки 519–524

```
521 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(*this)
522 Вызывает BOOST_MULTI_INDEX_CHECK_DECREMENTABLE_ITERATOR(*this)
523 Операция — --(this->base_reference())
```

<a id="sym-1699143"></a>

## boost::multi_index::safe_mode::safe_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 526 · function

```
void boost::multi_index::safe_mode::safe_iterator::advance(difference_type n)
```

AST · строки 526–531

```
528 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(*this)
529 Вызывает BOOST_MULTI_INDEX_CHECK_IN_BOUNDS(*this,n)
530 Обновляет this->base_reference() операцией += с n
```

<a id="sym-1699144"></a>

## boost::multi_index::safe_mode::safe_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 533 · function

```
difference_type boost::multi_index::safe_mode::safe_iterator::distance_to(const safe_iterator & x) const
```

AST · строки 533–539

```
535 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(*this)
536 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(x)
537 Вызывает BOOST_MULTI_INDEX_CHECK_SAME_OWNER(*this,x)
538 Возвращает x.base_reference()-this->base_reference()
```

<a id="sym-1699145"></a>

## boost::multi_index::safe_mode::safe_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 559 · function

```
void boost::multi_index::safe_mode::safe_iterator::serialize(Archive & ar,const unsigned int version)
```

Передаёт управление core::split_member с аргументами ar,*this,version. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает core::split_member(ar,*this,version)
```

<a id="sym-1699146"></a>

## boost::multi_index::safe_mode::safe_iterator::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 565 · function

```
void boost::multi_index::safe_mode::safe_iterator::save(Archive & ar,const unsigned int version) const
```

AST · строки 565–569

```
567 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(*this)
568 Вызывает this->base_reference().save(ar,version)
```

<a id="sym-1699147"></a>

## boost::multi_index::safe_mode::safe_iterator::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 572 · function

```
void boost::multi_index::safe_mode::safe_iterator::load(Archive & ar,const unsigned int version)
```

AST · строки 572–576

```
574 Вызывает this->base_reference().load(ar,version)
575 Вызывает safe_super::uncheck()
```

<a id="sym-1699148"></a>

## boost::multi_index::safe_mode::safe_container::safe_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 589 · function

```
boost::multi_index::safe_mode::safe_container::safe_container(const Container & c)
```

AST · строки 589–589

```
589 Инициализирует — :view(c)
589 Пустое тело функции.
```

<a id="sym-1699149"></a>

## boost::multi_index::safe_mode::safe_container::container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 591 · function

```
const void * boost::multi_index::safe_mode::safe_container::container() const
```

Возвращает результат view.container без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–591

```
591 Возвращает view.container()
```

<a id="sym-1699150"></a>

## boost::multi_index::safe_mode::safe_container::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 592 · function

```
Iterator boost::multi_index::safe_mode::safe_container::begin() const
```

Возвращает результат view.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает view.begin()
```

<a id="sym-1699151"></a>

## boost::multi_index::safe_mode::safe_container::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 593 · function

```
Iterator boost::multi_index::safe_mode::safe_container::end() const
```

Возвращает результат view.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–593

```
593 Возвращает view.end()
```

<a id="sym-1699152"></a>

## boost::multi_index::safe_mode::safe_container::detach_dereferenceable_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 595 · function

```
void boost::multi_index::safe_mode::safe_container::detach_dereferenceable_iterators()
```

AST · строки 595–608

```
597 Объявляет — Iterator end_=view.end();
598 Объявляет — Iterator *prev_,*next_;
599 Цикл — for( prev_=static_cast<Iterator*>(&this->header); (next_=static_cast<Iterator*>(prev_->next))!=0;)
602   Если (*next_!=end_)
603     Записывает в prev_->next значение next_->next
604     Записывает в next_->cont значение 0
606   Иначе
606     Записывает в prev_ значение next_
```

<a id="sym-1699153"></a>

## boost::multi_index::safe_mode::safe_container::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 610 · function

```
void boost::multi_index::safe_mode::safe_container::swap(safe_container<Iterator> & x)
```

Передаёт управление super::swap с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает super::swap(x)
```

<a id="sym-1699154"></a>

## boost::multi_index::safe_mode::detach_equivalent_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 622 · function

```
void boost::multi_index::safe_mode::detach_equivalent_iterators(Iterator & it)
```

AST · строки 622–643

```
624 Если (it.valid())
626   Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
627     Объявляет — boost::detail::lightweight_mutex::scoped_lock lock(it.cont->mutex);
630   Объявляет — Iterator *prev_,*next_;
631   Цикл — for( prev_=static_cast<Iterator*>(&it.cont->header); (next_=static_cast<Iterator*>(prev_->next))!=0;)
634     Если (next_!=&it&&*next_==it)
635       Записывает в prev_->next значение next_->next
636       Записывает в next_->cont значение 0
638     Иначе
638       Записывает в prev_ значение next_
641   Вызывает it.detach()
```

<a id="sym-1699155"></a>

## boost::multi_index::safe_mode::transfer_equivalent_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 650 · function

```
void boost::multi_index::safe_mode::transfer_equivalent_iterators(Dst & dst,Iterator & i)
```

AST · строки 650–654

```
652 Вызывает safe_mode_detail::transfer_equivalent_iterators( dst,i,boost::is_same<Iterator,typename Dst::iterator>())
```

<a id="sym-1699156"></a>

## boost::multi_index::safe_mode::safe_mode_detail::transfer_equivalent_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 659 · function

```
void boost::multi_index::safe_mode::safe_mode_detail::transfer_equivalent_iterators(Dst & dst,Iterator it,boost::true_type)
```

AST · строки 659–686

```
662 Если (it.valid())
664   Объявляет — safe_container_base* cont_=dst.end().cont;
666   Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
667     Объявляет — detail::scoped_bilock<boost::detail::lightweight_mutex> scoped_bilock(it.cont->mutex,cont_->mutex);
671   Объявляет — Iterator *prev_,*next_;
672   Цикл — for( prev_=static_cast<Iterator*>(&it.cont->header); (next_=static_cast<Iterator*>(prev_->next))!=0;)
675     Если (next_!=&it&&*next_==it)
676       Записывает в prev_->next значение next_->next
677       Записывает в next_->cont значение cont_
678       Записывает в next_->next значение cont_->header.next
679       Записывает в cont_->header.next значение next_
681     Иначе
681       Записывает в prev_ значение next_
```

<a id="sym-1699157"></a>

## boost::multi_index::safe_mode::safe_mode_detail::transfer_equivalent_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 689 · function

```
void boost::multi_index::safe_mode::safe_mode_detail::transfer_equivalent_iterators(Dst &,Iterator & it,boost::false_type)
```

Передаёт управление detach_equivalent_iterators с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 689–693

```
692 Вызывает detach_equivalent_iterators(it)
```

<a id="sym-1699158"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/safe_mode.hpp, строка 708 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=boost::serialization::version<Iterator>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699159"></a>

## boost::multi_index::detail::scope_guard_impl_base::scope_guard_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 63 · function

```
boost::multi_index::detail::scope_guard_impl_base::scope_guard_impl_base()
```

AST · строки 63–63

```
63 Инициализирует — :dismissed_(false)
63 Пустое тело функции.
```

<a id="sym-1699160"></a>

## boost::multi_index::detail::scope_guard_impl_base::dismiss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 64 · function

```
void boost::multi_index::detail::scope_guard_impl_base::dismiss() const
```

Выполняет присваивание dismissed_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в dismissed_ значение true
```

<a id="sym-1699161"></a>

## boost::multi_index::detail::scope_guard_impl_base::touch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 69 · function

```
void boost::multi_index::detail::scope_guard_impl_base::touch() const
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1699162"></a>

## boost::multi_index::detail::scope_guard_impl_base::~scope_guard_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 72 · function

```
boost::multi_index::detail::scope_guard_impl_base::~scope_guard_impl_base()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1699163"></a>

## boost::multi_index::detail::scope_guard_impl_base::scope_guard_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 74 · function

```
boost::multi_index::detail::scope_guard_impl_base::scope_guard_impl_base(const scope_guard_impl_base & other)
```

AST · строки 74–78

```
74 Инициализирует — : dismissed_(other.dismissed_)
77 Вызывает other.dismiss()
```

<a id="sym-1699164"></a>

## boost::multi_index::detail::scope_guard_impl_base::safe_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 81 · function

```
void boost::multi_index::detail::scope_guard_impl_base::safe_execute(J & j)
```

AST с фрагментами · строки 81–87

```
82 Операция — BOOST_TRY{ if(!j.dismissed_)j.execute()
```

<a id="sym-1699165"></a>

## boost::multi_index::detail::scope_guard_impl_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 92 · prototype

```
scope_guard_impl_base & boost::multi_index::detail::scope_guard_impl_base::operator =(const scope_guard_impl_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1699166"></a>

## boost::multi_index::detail::null_guard::null_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 100 · function

```
boost::multi_index::detail::null_guard::null_guard(const T1 &)
```

AST · строки 100–101

```
101 Пустое тело функции.
```

<a id="sym-1699167"></a>

## boost::multi_index::detail::null_guard::null_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 104 · function

```
boost::multi_index::detail::null_guard::null_guard(const T1 &,const T2 &)
```

AST · строки 104–105

```
105 Пустое тело функции.
```

<a id="sym-1699168"></a>

## boost::multi_index::detail::null_guard::null_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 108 · function

```
boost::multi_index::detail::null_guard::null_guard(const T1 &,const T2 &,const T3 &)
```

AST · строки 108–109

```
109 Пустое тело функции.
```

<a id="sym-1699169"></a>

## boost::multi_index::detail::null_guard::null_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 112 · function

```
boost::multi_index::detail::null_guard::null_guard(const T1 &,const T2 &,const T3 &,const T4 &)
```

AST · строки 112–113

```
113 Пустое тело функции.
```

<a id="sym-1699170"></a>

## boost::multi_index::detail::null_guard::null_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 116 · function

```
boost::multi_index::detail::null_guard::null_guard(const T1 &,const T2 &,const T3 &,const T4 &,const T5 &)
```

AST · строки 116–117

```
117 Пустое тело функции.
```

<a id="sym-1699171"></a>

## boost::multi_index::detail::scope_guard_impl0::scope_guard_impl0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 130 · function

```
boost::multi_index::detail::scope_guard_impl0::scope_guard_impl0(F fun)
```

AST · строки 130–130

```
130 Инициализирует — :fun_(fun)
130 Пустое тело функции.
```

<a id="sym-1699172"></a>

## boost::multi_index::detail::scope_guard_impl0::~scope_guard_impl0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 131 · function

```
boost::multi_index::detail::scope_guard_impl0::~scope_guard_impl0()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699173"></a>

## boost::multi_index::detail::scope_guard_impl0::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 132 · function

```
void boost::multi_index::detail::scope_guard_impl0::execute()
```

Передаёт управление fun_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает fun_()
```

<a id="sym-1699174"></a>

## boost::multi_index::detail::make_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 140 · function

```
scope_guard_impl0<F> boost::multi_index::detail::make_guard(F fun)
```

AST · строки 140–143

```
142 Возвращает scope_guard_impl0<F>(fun)
```

<a id="sym-1699175"></a>

## boost::multi_index::detail::make_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 147 · function

```
null_guard_return<cond,scope_guard_impl0<F>>::type boost::multi_index::detail::make_guard_if_c(F fun)
```

AST с фрагментами · строки 147–150

```
149 Возвращает typename null_guard_return<cond,scope_guard_impl0<F> >::type(fun)
```

<a id="sym-1699176"></a>

## boost::multi_index::detail::make_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 154 · function

```
null_guard_return<C::value,scope_guard_impl0<F>>::type boost::multi_index::detail::make_guard_if(F fun)
```

AST · строки 154–157

```
156 Возвращает make_guard_if<C::value>(fun)
```

<a id="sym-1699177"></a>

## boost::multi_index::detail::scope_guard_impl1::scope_guard_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 163 · function

```
boost::multi_index::detail::scope_guard_impl1::scope_guard_impl1(F fun,P1 p1)
```

AST · строки 163–163

```
163 Инициализирует — :fun_(fun),p1_(p1)
163 Пустое тело функции.
```

<a id="sym-1699178"></a>

## boost::multi_index::detail::scope_guard_impl1::~scope_guard_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 164 · function

```
boost::multi_index::detail::scope_guard_impl1::~scope_guard_impl1()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699179"></a>

## boost::multi_index::detail::scope_guard_impl1::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 165 · function

```
void boost::multi_index::detail::scope_guard_impl1::execute()
```

Передаёт управление fun_ с аргументами p1_. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает fun_(p1_)
```

<a id="sym-1699180"></a>

## boost::multi_index::detail::make_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 173 · function

```
scope_guard_impl1<F,P1> boost::multi_index::detail::make_guard(F fun,P1 p1)
```

AST · строки 173–176

```
175 Возвращает scope_guard_impl1<F,P1>(fun,p1)
```

<a id="sym-1699181"></a>

## boost::multi_index::detail::make_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 180 · function

```
null_guard_return<cond,scope_guard_impl1<F,P1>>::type boost::multi_index::detail::make_guard_if_c(F fun,P1 p1)
```

AST с фрагментами · строки 180–183

```
182 Возвращает typename null_guard_return<cond,scope_guard_impl1<F,P1> >::type(fun,p1)
```

<a id="sym-1699182"></a>

## boost::multi_index::detail::make_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 187 · function

```
null_guard_return<C::value,scope_guard_impl1<F,P1>>::type boost::multi_index::detail::make_guard_if(F fun,P1 p1)
```

AST · строки 187–190

```
189 Возвращает make_guard_if_c<C::value>(fun,p1)
```

<a id="sym-1699183"></a>

## boost::multi_index::detail::scope_guard_impl2::scope_guard_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 196 · function

```
boost::multi_index::detail::scope_guard_impl2::scope_guard_impl2(F fun,P1 p1,P2 p2)
```

AST · строки 196–196

```
196 Инициализирует — :fun_(fun),p1_(p1),p2_(p2)
196 Пустое тело функции.
```

<a id="sym-1699184"></a>

## boost::multi_index::detail::scope_guard_impl2::~scope_guard_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 197 · function

```
boost::multi_index::detail::scope_guard_impl2::~scope_guard_impl2()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699185"></a>

## boost::multi_index::detail::scope_guard_impl2::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 198 · function

```
void boost::multi_index::detail::scope_guard_impl2::execute()
```

Передаёт управление fun_ с аргументами p1_,p2_. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает fun_(p1_,p2_)
```

<a id="sym-1699186"></a>

## boost::multi_index::detail::make_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 207 · function

```
scope_guard_impl2<F,P1,P2> boost::multi_index::detail::make_guard(F fun,P1 p1,P2 p2)
```

AST · строки 207–210

```
209 Возвращает scope_guard_impl2<F,P1,P2>(fun,p1,p2)
```

<a id="sym-1699187"></a>

## boost::multi_index::detail::make_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 214 · function

```
null_guard_return<cond,scope_guard_impl2<F,P1,P2>>::type boost::multi_index::detail::make_guard_if_c(F fun,P1 p1,P2 p2)
```

AST с фрагментами · строки 214–217

```
216 Возвращает typename null_guard_return<cond,scope_guard_impl2<F,P1,P2> >::type(fun,p1,p2)
```

<a id="sym-1699188"></a>

## boost::multi_index::detail::make_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 221 · function

```
null_guard_return<C::value,scope_guard_impl2<F,P1,P2>>::type boost::multi_index::detail::make_guard_if(F fun,P1 p1,P2 p2)
```

AST · строки 221–224

```
223 Возвращает make_guard_if_c<C::value>(fun,p1,p2)
```

<a id="sym-1699189"></a>

## boost::multi_index::detail::scope_guard_impl3::scope_guard_impl3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 230 · function

```
boost::multi_index::detail::scope_guard_impl3::scope_guard_impl3(F fun,P1 p1,P2 p2,P3 p3)
```

AST · строки 230–230

```
230 Инициализирует — :fun_(fun),p1_(p1),p2_(p2),p3_(p3)
230 Пустое тело функции.
```

<a id="sym-1699190"></a>

## boost::multi_index::detail::scope_guard_impl3::~scope_guard_impl3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 231 · function

```
boost::multi_index::detail::scope_guard_impl3::~scope_guard_impl3()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 231–231

```
231 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699191"></a>

## boost::multi_index::detail::scope_guard_impl3::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 232 · function

```
void boost::multi_index::detail::scope_guard_impl3::execute()
```

Передаёт управление fun_ с аргументами p1_,p2_,p3_. Сам вызов записан как отдельная инструкция.

AST · строки 232–232

```
232 Вызывает fun_(p1_,p2_,p3_)
```

<a id="sym-1699192"></a>

## boost::multi_index::detail::make_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 242 · function

```
scope_guard_impl3<F,P1,P2,P3> boost::multi_index::detail::make_guard(F fun,P1 p1,P2 p2,P3 p3)
```

AST · строки 242–245

```
244 Возвращает scope_guard_impl3<F,P1,P2,P3>(fun,p1,p2,p3)
```

<a id="sym-1699193"></a>

## boost::multi_index::detail::make_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 249 · function

```
null_guard_return<cond,scope_guard_impl3<F,P1,P2,P3>>::type boost::multi_index::detail::make_guard_if_c(F fun,P1 p1,P2 p2,P3 p3)
```

AST с фрагментами · строки 249–252

```
251 Возвращает typename null_guard_return<cond,scope_guard_impl3<F,P1,P2,P3> >::type(fun,p1,p2,p3)
```

<a id="sym-1699194"></a>

## boost::multi_index::detail::make_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 256 · function

```
null_guard_return<C::value,scope_guard_impl3<F,P1,P2,P3>>::type boost::multi_index::detail::make_guard_if(F fun,P1 p1,P2 p2,P3 p3)
```

AST · строки 256–259

```
258 Возвращает make_guard_if_c<C::value>(fun,p1,p2,p3)
```

<a id="sym-1699195"></a>

## boost::multi_index::detail::scope_guard_impl4::scope_guard_impl4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 265 · function

```
boost::multi_index::detail::scope_guard_impl4::scope_guard_impl4(F fun,P1 p1,P2 p2,P3 p3,P4 p4)
```

AST · строки 265–266

```
265 Инициализирует — : fun_(fun),p1_(p1),p2_(p2),p3_(p3),p4_(p4)
266 Пустое тело функции.
```

<a id="sym-1699196"></a>

## boost::multi_index::detail::scope_guard_impl4::~scope_guard_impl4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 267 · function

```
boost::multi_index::detail::scope_guard_impl4::~scope_guard_impl4()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 267–267

```
267 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699197"></a>

## boost::multi_index::detail::scope_guard_impl4::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 268 · function

```
void boost::multi_index::detail::scope_guard_impl4::execute()
```

Передаёт управление fun_ с аргументами p1_,p2_,p3_,p4_. Сам вызов записан как отдельная инструкция.

AST · строки 268–268

```
268 Вызывает fun_(p1_,p2_,p3_,p4_)
```

<a id="sym-1699198"></a>

## boost::multi_index::detail::make_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 279 · function

```
scope_guard_impl4<F,P1,P2,P3,P4> boost::multi_index::detail::make_guard(F fun,P1 p1,P2 p2,P3 p3,P4 p4)
```

AST · строки 279–283

```
282 Возвращает scope_guard_impl4<F,P1,P2,P3,P4>(fun,p1,p2,p3,p4)
```

<a id="sym-1699199"></a>

## boost::multi_index::detail::make_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 287 · function

```
null_guard_return<cond,scope_guard_impl4<F,P1,P2,P3,P4>>::type boost::multi_index::detail::make_guard_if_c(F fun,P1 p1,P2 p2,P3 p3,P4 p4)
```

AST с фрагментами · строки 287–291

```
290 Возвращает typename null_guard_return<cond,scope_guard_impl4<F,P1,P2,P3,P4> >::type(fun,p1,p2,p3,p4)
```

<a id="sym-1699200"></a>

## boost::multi_index::detail::make_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 295 · function

```
null_guard_return<C::value,scope_guard_impl4<F,P1,P2,P3,P4>>::type boost::multi_index::detail::make_guard_if(F fun,P1 p1,P2 p2,P3 p3,P4 p4)
```

AST · строки 295–299

```
298 Возвращает make_guard_if_c<C::value>(fun,p1,p2,p3,p4)
```

<a id="sym-1699201"></a>

## boost::multi_index::detail::obj_scope_guard_impl0::obj_scope_guard_impl0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 305 · function

```
boost::multi_index::detail::obj_scope_guard_impl0::obj_scope_guard_impl0(Obj & obj,MemFun mem_fun)
```

AST · строки 305–305

```
305 Инициализирует — :obj_(obj),mem_fun_(mem_fun)
305 Пустое тело функции.
```

<a id="sym-1699202"></a>

## boost::multi_index::detail::obj_scope_guard_impl0::~obj_scope_guard_impl0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 306 · function

```
boost::multi_index::detail::obj_scope_guard_impl0::~obj_scope_guard_impl0()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 306–306

```
306 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699203"></a>

## boost::multi_index::detail::obj_scope_guard_impl0::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 307 · function

```
void boost::multi_index::detail::obj_scope_guard_impl0::execute()
```

AST · строки 307–307

```
307 Вызывает (obj_.*mem_fun_)()
```

<a id="sym-1699204"></a>

## boost::multi_index::detail::make_obj_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 315 · function

```
obj_scope_guard_impl0<Obj,MemFun> boost::multi_index::detail::make_obj_guard(Obj & obj,MemFun mem_fun)
```

AST · строки 315–318

```
317 Возвращает obj_scope_guard_impl0<Obj,MemFun>(obj,mem_fun)
```

<a id="sym-1699205"></a>

## boost::multi_index::detail::make_obj_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 322 · function

```
null_guard_return<cond,obj_scope_guard_impl0<Obj,MemFun>>::type boost::multi_index::detail::make_obj_guard_if_c(Obj & obj,MemFun mem_fun)
```

AST с фрагментами · строки 322–325

```
324 Возвращает typename null_guard_return<cond,obj_scope_guard_impl0<Obj,MemFun> >::type(obj,mem_fun)
```

<a id="sym-1699206"></a>

## boost::multi_index::detail::make_obj_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 329 · function

```
null_guard_return<C::value,obj_scope_guard_impl0<Obj,MemFun>>::type boost::multi_index::detail::make_obj_guard_if(Obj & obj,MemFun mem_fun)
```

AST · строки 329–332

```
331 Возвращает make_obj_guard_if_c<C::value>(obj,mem_fun)
```

<a id="sym-1699207"></a>

## boost::multi_index::detail::obj_scope_guard_impl1::obj_scope_guard_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 338 · function

```
boost::multi_index::detail::obj_scope_guard_impl1::obj_scope_guard_impl1(Obj & obj,MemFun mem_fun,P1 p1)
```

AST · строки 338–339

```
338 Инициализирует — : obj_(obj),mem_fun_(mem_fun),p1_(p1)
339 Пустое тело функции.
```

<a id="sym-1699208"></a>

## boost::multi_index::detail::obj_scope_guard_impl1::~obj_scope_guard_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 340 · function

```
boost::multi_index::detail::obj_scope_guard_impl1::~obj_scope_guard_impl1()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 340–340

```
340 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699209"></a>

## boost::multi_index::detail::obj_scope_guard_impl1::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 341 · function

```
void boost::multi_index::detail::obj_scope_guard_impl1::execute()
```

AST · строки 341–341

```
341 Вызывает (obj_.*mem_fun_)(p1_)
```

<a id="sym-1699210"></a>

## boost::multi_index::detail::make_obj_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 350 · function

```
obj_scope_guard_impl1<Obj,MemFun,P1> boost::multi_index::detail::make_obj_guard(Obj & obj,MemFun mem_fun,P1 p1)
```

AST · строки 350–354

```
353 Возвращает obj_scope_guard_impl1<Obj,MemFun,P1>(obj,mem_fun,p1)
```

<a id="sym-1699211"></a>

## boost::multi_index::detail::make_obj_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 358 · function

```
null_guard_return<cond,obj_scope_guard_impl1<Obj,MemFun,P1>>::type boost::multi_index::detail::make_obj_guard_if_c(Obj & obj,MemFun mem_fun,P1 p1)
```

AST с фрагментами · строки 358–361

```
360 Возвращает typename null_guard_return<cond,obj_scope_guard_impl1<Obj,MemFun,P1> >::type(obj,mem_fun,p1)
```

<a id="sym-1699212"></a>

## boost::multi_index::detail::make_obj_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 365 · function

```
null_guard_return<C::value,obj_scope_guard_impl1<Obj,MemFun,P1>>::type boost::multi_index::detail::make_obj_guard_if(Obj & obj,MemFun mem_fun,P1 p1)
```

AST · строки 365–368

```
367 Возвращает make_obj_guard_if_c<C::value>(obj,mem_fun,p1)
```

<a id="sym-1699213"></a>

## boost::multi_index::detail::obj_scope_guard_impl2::obj_scope_guard_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 374 · function

```
boost::multi_index::detail::obj_scope_guard_impl2::obj_scope_guard_impl2(Obj & obj,MemFun mem_fun,P1 p1,P2 p2)
```

AST · строки 374–376

```
374 Инициализирует — : obj_(obj),mem_fun_(mem_fun),p1_(p1),p2_(p2)
376 Пустое тело функции.
```

<a id="sym-1699214"></a>

## boost::multi_index::detail::obj_scope_guard_impl2::~obj_scope_guard_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 377 · function

```
boost::multi_index::detail::obj_scope_guard_impl2::~obj_scope_guard_impl2()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 377–377

```
377 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699215"></a>

## boost::multi_index::detail::obj_scope_guard_impl2::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 378 · function

```
void boost::multi_index::detail::obj_scope_guard_impl2::execute()
```

AST · строки 378–378

```
378 Вызывает (obj_.*mem_fun_)(p1_,p2_)
```

<a id="sym-1699216"></a>

## boost::multi_index::detail::make_obj_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 389 · function

```
obj_scope_guard_impl2<Obj,MemFun,P1,P2> boost::multi_index::detail::make_obj_guard(Obj & obj,MemFun mem_fun,P1 p1,P2 p2)
```

AST · строки 389–392

```
391 Возвращает obj_scope_guard_impl2<Obj,MemFun,P1,P2>(obj,mem_fun,p1,p2)
```

<a id="sym-1699217"></a>

## boost::multi_index::detail::make_obj_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 396 · function

```
null_guard_return<cond,obj_scope_guard_impl2<Obj,MemFun,P1,P2>>::type boost::multi_index::detail::make_obj_guard_if_c(Obj & obj,MemFun mem_fun,P1 p1,P2 p2)
```

AST с фрагментами · строки 396–399

```
398 Возвращает typename null_guard_return<cond,obj_scope_guard_impl2<Obj,MemFun,P1,P2> >::type(obj,mem_fun,p1,p2)
```

<a id="sym-1699218"></a>

## boost::multi_index::detail::make_obj_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 403 · function

```
null_guard_return<C::value,obj_scope_guard_impl2<Obj,MemFun,P1,P2>>::type boost::multi_index::detail::make_obj_guard_if(Obj & obj,MemFun mem_fun,P1 p1,P2 p2)
```

AST · строки 403–406

```
405 Возвращает make_obj_guard_if_c<C::value>(obj,mem_fun,p1,p2)
```

<a id="sym-1699219"></a>

## boost::multi_index::detail::obj_scope_guard_impl3::obj_scope_guard_impl3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 412 · function

```
boost::multi_index::detail::obj_scope_guard_impl3::obj_scope_guard_impl3(Obj & obj,MemFun mem_fun,P1 p1,P2 p2,P3 p3)
```

AST · строки 412–414

```
412 Инициализирует — : obj_(obj),mem_fun_(mem_fun),p1_(p1),p2_(p2),p3_(p3)
414 Пустое тело функции.
```

<a id="sym-1699220"></a>

## boost::multi_index::detail::obj_scope_guard_impl3::~obj_scope_guard_impl3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 415 · function

```
boost::multi_index::detail::obj_scope_guard_impl3::~obj_scope_guard_impl3()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 415–415

```
415 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1699221"></a>

## boost::multi_index::detail::obj_scope_guard_impl3::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 416 · function

```
void boost::multi_index::detail::obj_scope_guard_impl3::execute()
```

AST · строки 416–416

```
416 Вызывает (obj_.*mem_fun_)(p1_,p2_,p3_)
```

<a id="sym-1699222"></a>

## boost::multi_index::detail::make_obj_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 428 · function

```
obj_scope_guard_impl3<Obj,MemFun,P1,P2,P3> boost::multi_index::detail::make_obj_guard(Obj & obj,MemFun mem_fun,P1 p1,P2 p2,P3 p3)
```

AST · строки 428–431

```
430 Возвращает obj_scope_guard_impl3<Obj,MemFun,P1,P2,P3>(obj,mem_fun,p1,p2,p3)
```

<a id="sym-1699223"></a>

## boost::multi_index::detail::make_obj_guard_if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 435 · function

```
null_guard_return<cond,obj_scope_guard_impl3<Obj,MemFun,P1,P2,P3>>::type boost::multi_index::detail::make_obj_guard_if_c(Obj & obj,MemFun mem_fun,P1 p1,P2 p2,P3 p3)
```

AST с фрагментами · строки 435–438

```
437 Возвращает typename null_guard_return<cond,obj_scope_guard_impl3<Obj,MemFun,P1,P2,P3> >::type(obj,mem_fun,p1,p2,p3)
```

<a id="sym-1699224"></a>

## boost::multi_index::detail::make_obj_guard_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scope_guard.hpp, строка 442 · function

```
null_guard_return<C::value,obj_scope_guard_impl3<Obj,MemFun,P1,P2,P3>>::type boost::multi_index::detail::make_obj_guard_if(Obj & obj,MemFun mem_fun,P1 p1,P2 p2,P3 p3)
```

AST · строки 442–445

```
444 Возвращает make_obj_guard_if_c<C::value>(obj,mem_fun,p1,p2,p3)
```

<a id="sym-1699225"></a>

## boost::multi_index::detail::scoped_bilock::scoped_bilock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scoped_bilock.hpp, строка 37 · function

```
boost::multi_index::detail::scoped_bilock::scoped_bilock(Mutex & mutex1,Mutex & mutex2)
```

AST · строки 37–44

```
37 Инициализирует — :mutex_eq(&mutex1==&mutex2)
39 Объявляет — bool mutex_lt=std::less<Mutex*>()(&mutex1,&mutex2);
41 Операция — ::new (static_cast<void*>(&lock1)) scoped_lock(mutex_lt?mutex1:mutex2)
42 Если (!mutex_eq)
43   Операция — ::new (static_cast<void*>(&lock2)) scoped_lock(mutex_lt?mutex2:mutex1)
```

<a id="sym-1699226"></a>

## boost::multi_index::detail::scoped_bilock::~scoped_bilock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/scoped_bilock.hpp, строка 46 · function

```
boost::multi_index::detail::scoped_bilock::~scoped_bilock()
```

AST · строки 46–51

```
48 Вызывает reinterpret_cast<scoped_lock*>(&lock1)->~scoped_lock()
49 Если (!mutex_eq)
50   Вызывает reinterpret_cast<scoped_lock*>(&lock2)->~scoped_lock()
```

<a id="sym-1699227"></a>

## boost::multi_index::detail::sequenced_index_node_impl::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 40 · function

```
pointer & boost::multi_index::detail::sequenced_index_node_impl::prior()
```

Границы Ctags · строки 40–40

```
40 Возвращает prior_
```

<a id="sym-1699228"></a>

## boost::multi_index::detail::sequenced_index_node_impl::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 41 · function

```
pointer boost::multi_index::detail::sequenced_index_node_impl::prior() const
```

AST · строки 41–41

```
41 Возвращает prior_
```

<a id="sym-1699229"></a>

## boost::multi_index::detail::sequenced_index_node_impl::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 42 · function

```
pointer & boost::multi_index::detail::sequenced_index_node_impl::next()
```

Границы Ctags · строки 42–42

```
42 Возвращает next_
```

<a id="sym-1699230"></a>

## boost::multi_index::detail::sequenced_index_node_impl::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 43 · function

```
pointer boost::multi_index::detail::sequenced_index_node_impl::next() const
```

AST · строки 43–43

```
43 Возвращает next_
```

<a id="sym-1699231"></a>

## boost::multi_index::detail::sequenced_index_node_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 47 · function

```
void boost::multi_index::detail::sequenced_index_node_impl::increment(pointer & x)
```

AST · строки 47–47

```
47 Записывает в x значение x->next()
```

<a id="sym-1699232"></a>

## boost::multi_index::detail::sequenced_index_node_impl::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 48 · function

```
void boost::multi_index::detail::sequenced_index_node_impl::decrement(pointer & x)
```

AST · строки 48–48

```
48 Записывает в x значение x->prior()
```

<a id="sym-1699233"></a>

## boost::multi_index::detail::sequenced_index_node_impl::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 52 · function

```
void boost::multi_index::detail::sequenced_index_node_impl::link(pointer x,pointer header)
```

AST · строки 52–57

```
54 Записывает в x->prior() значение header->prior()
55 Записывает в x->next() значение header
56 Записывает в x->prior()->next() значение x->next()->prior()=x
```

<a id="sym-1699234"></a>

## boost::multi_index::detail::sequenced_index_node_impl::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 59 · function

```
void boost::multi_index::detail::sequenced_index_node_impl::unlink(pointer x)
```

AST · строки 59–63

```
61 Записывает в x->prior()->next() значение x->next()
62 Записывает в x->next()->prior() значение x->prior()
```

<a id="sym-1699235"></a>

## boost::multi_index::detail::sequenced_index_node_impl::relink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 65 · function

```
void boost::multi_index::detail::sequenced_index_node_impl::relink(pointer position,pointer x)
```

AST · строки 65–71

```
67 Вызывает unlink(x)
68 Записывает в x->prior() значение position->prior()
69 Записывает в x->next() значение position
70 Записывает в x->prior()->next() значение x->next()->prior()=x
```

<a id="sym-1699236"></a>

## boost::multi_index::detail::sequenced_index_node_impl::relink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 73 · function

```
void boost::multi_index::detail::sequenced_index_node_impl::relink(pointer position,pointer x,pointer y)
```

AST · строки 73–86

```
77 Если (x!=y)
78   Объявляет — pointer z=y->prior();
79   Записывает в x->prior()->next() значение y
80   Записывает в y->prior() значение x->prior()
81   Записывает в x->prior() значение position->prior()
82   Записывает в z->next() значение position
83   Записывает в x->prior()->next() значение x
84   Записывает в z->next()->prior() значение z
```

<a id="sym-1699237"></a>

## boost::multi_index::detail::sequenced_index_node_impl::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 88 · function

```
void boost::multi_index::detail::sequenced_index_node_impl::reverse(pointer header)
```

AST · строки 88–96

```
90 Объявляет — pointer x=header;
91 Тело цикла — do
92   Объявляет — pointer y=x->next();
93   Вызывает std::swap(x->prior(),x->next())
94   Записывает в x значение y
91 Условие продолжения — (x!=header)
```

<a id="sym-1699238"></a>

## boost::multi_index::detail::sequenced_index_node_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 98 · function

```
void boost::multi_index::detail::sequenced_index_node_impl::swap(pointer x,pointer y)
```

AST · строки 98–125

```
105 Если (x->next()!=x)
106   Если (y->next()!=y)
107     Вызывает std::swap(x->next(),y->next())
108     Вызывает std::swap(x->prior(),y->prior())
109     Записывает в x->next()->prior() значение x->prior()->next()=x
110     Записывает в y->next()->prior() значение y->prior()->next()=y
112   Иначе
113     Записывает в y->next() значение x->next()
114     Записывает в y->prior() значение x->prior()
115     Записывает в x->next() значение x->prior()=x
116     Записывает в y->next()->prior() значение y->prior()->next()=y
119 Иначе
119   Если (y->next()!=y)
120     Записывает в x->next() значение y->next()
121     Записывает в x->prior() значение y->prior()
122     Записывает в y->next() значение y->prior()=y
123     Записывает в x->next()->prior() значение x->prior()->next()=x
```

<a id="sym-1699239"></a>

## boost::multi_index::detail::sequenced_index_node::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 161 · function

```
impl_pointer & boost::multi_index::detail::sequenced_index_node::prior()
```

Возвращает результат trampoline::prior без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161–161

```
161 Возвращает trampoline::prior()
```

<a id="sym-1699240"></a>

## boost::multi_index::detail::sequenced_index_node::prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 162 · function

```
impl_pointer boost::multi_index::detail::sequenced_index_node::prior() const
```

Возвращает результат trampoline::prior без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает trampoline::prior()
```

<a id="sym-1699241"></a>

## boost::multi_index::detail::sequenced_index_node::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 163 · function

```
impl_pointer & boost::multi_index::detail::sequenced_index_node::next()
```

Возвращает результат trampoline::next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–163

```
163 Возвращает trampoline::next()
```

<a id="sym-1699242"></a>

## boost::multi_index::detail::sequenced_index_node::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 164 · function

```
impl_pointer boost::multi_index::detail::sequenced_index_node::next() const
```

Возвращает результат trampoline::next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает trampoline::next()
```

<a id="sym-1699243"></a>

## boost::multi_index::detail::sequenced_index_node::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 166 · function

```
impl_pointer boost::multi_index::detail::sequenced_index_node::impl()
```

AST · строки 166–170

```
168 Возвращает static_cast<impl_pointer>( static_cast<impl_type*>(static_cast<trampoline*>(this)))
```

<a id="sym-1699244"></a>

## boost::multi_index::detail::sequenced_index_node::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 172 · function

```
const_impl_pointer boost::multi_index::detail::sequenced_index_node::impl() const
```

AST · строки 172–176

```
174 Возвращает static_cast<const_impl_pointer>( static_cast<const impl_type*>(static_cast<const trampoline*>(this)))
```

<a id="sym-1699245"></a>

## boost::multi_index::detail::sequenced_index_node::from_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 178 · function

```
sequenced_index_node * boost::multi_index::detail::sequenced_index_node::from_impl(impl_pointer x)
```

AST · строки 178–184

```
180 Возвращает static_cast<sequenced_index_node*>( static_cast<trampoline*>( raw_ptr<impl_type*>(x)))
```

<a id="sym-1699246"></a>

## boost::multi_index::detail::sequenced_index_node::from_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 186 · function

```
const sequenced_index_node * boost::multi_index::detail::sequenced_index_node::from_impl(const_impl_pointer x)
```

AST · строки 186–192

```
188 Возвращает static_cast<const sequenced_index_node*>( static_cast<const trampoline*>( raw_ptr<const impl_type*>(x)))
```

<a id="sym-1699247"></a>

## boost::multi_index::detail::sequenced_index_node::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 196 · function

```
void boost::multi_index::detail::sequenced_index_node::increment(sequenced_index_node * & x)
```

AST · строки 196–201

```
198 Объявляет — impl_pointer xi=x->impl();
199 Вызывает trampoline::increment(xi)
200 Записывает в x значение from_impl(xi)
```

<a id="sym-1699248"></a>

## boost::multi_index::detail::sequenced_index_node::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_node.hpp, строка 203 · function

```
void boost::multi_index::detail::sequenced_index_node::decrement(sequenced_index_node * & x)
```

AST · строки 203–208

```
205 Объявляет — impl_pointer xi=x->impl();
206 Вызывает trampoline::decrement(xi)
207 Записывает в x значение from_impl(xi)
```

<a id="sym-1699249"></a>

## boost::multi_index::detail::sequenced_index_remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_ops.hpp, строка 35 · function

```
void boost::multi_index::detail::sequenced_index_remove(SequencedIndex & x,Predicate pred)
```

AST · строки 35–43

```
37 Операция — typedef typename SequencedIndex::iterator iterator;
38 Объявляет — iterator first=x.begin(),last=x.end();
39 Цикл с условием — while(first!=last)
40   Если (pred(*first))
40     Вызывает x.erase(first++)
41   Иначе
41     Операция — ++first
```

<a id="sym-1699250"></a>

## boost::multi_index::detail::sequenced_index_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_ops.hpp, строка 46 · function

```
void boost::multi_index::detail::sequenced_index_unique(SequencedIndex & x,BinaryPredicate binary_pred)
```

AST · строки 46–57

```
48 Операция — typedef typename SequencedIndex::iterator iterator;
49 Объявляет — iterator first=x.begin();
50 Объявляет — iterator last=x.end();
51 Если (first!=last)
52   Цикл — for(iterator middle=first;++middle!=last;middle=first)
53     Если (binary_pred(*middle,*first))
53       Вызывает x.erase(middle)
54     Иначе
54       Записывает в first значение middle
```

<a id="sym-1699251"></a>

## boost::multi_index::detail::sequenced_index_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_ops.hpp, строка 60 · function

```
void boost::multi_index::detail::sequenced_index_merge(SequencedIndex & x,SequencedIndex & y,Compare comp)
```

AST · строки 60–72

```
62 Операция — typedef typename SequencedIndex::iterator iterator;
63 Если (&x!=&y)
64   Объявляет — iterator first0=x.begin(),last0=x.end();
65   Объявляет — iterator first1=y.begin(),last1=y.end();
66   Цикл с условием — while(first0!=last0&&first1!=last1)
67     Если (comp(*first1,*first0))
67       Вызывает x.splice(first0,y,first1++)
68     Иначе
68       Операция — ++first0
70   Вызывает x.splice(last0,y,first1,last1)
```

<a id="sym-1699252"></a>

## boost::multi_index::detail::sequenced_index_collate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_ops.hpp, строка 79 · function

```
void boost::multi_index::detail::sequenced_index_collate(BOOST_DEDUCED_TYPENAME Node::impl_type * x,BOOST_DEDUCED_TYPENAME Node::impl_type * y,Compare comp)
```

AST · строки 79–101

```
84 Операция — typedef typename Node::impl_type impl_type;
85 Операция — typedef typename Node::impl_pointer impl_pointer;
87 Объявляет — impl_pointer first0=x->next();
88 Объявляет — impl_pointer last0=x;
89 Объявляет — impl_pointer first1=y->next();
90 Объявляет — impl_pointer last1=y;
91 Цикл с условием — while(first0!=last0&&first1!=last1)
92   Если (comp( Node::from_impl(first1)->value(),Node::from_impl(first0)->value()))
94     Объявляет — impl_pointer tmp=first1->next();
95     Вызывает impl_type::relink(first0,first1)
96     Записывает в first1 значение tmp
98   Иначе
98     Записывает в first0 значение first0->next()
100 Вызывает impl_type::relink(last0,first1,last1)
```

<a id="sym-1699253"></a>

## boost::multi_index::detail::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_ops.hpp, строка 108 · prototype

```
boost::multi_index::detail::BOOST_STATIC_CONSTANT(std::size_t,sequenced_index_sort_max_fill=(std::size_t)std::numeric_limits<std::size_t>::digits+1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699254"></a>

## boost::multi_index::detail::sequenced_index_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/seq_index_ops.hpp, строка 116 · function

```
void boost::multi_index::detail::sequenced_index_sort(Node * header,Compare comp)
```

AST файла с фрагментами · строки 116–201

```
128 Если (header->next()==header->impl()|| header->next()->next()==header->impl())
129   Завершает вызов без значения
131 Операция — typedef typename Node::impl_type impl_type;
132 Операция — typedef typename Node::impl_pointer impl_pointer;
134 Операция — typedef typename aligned_storage< sizeof(impl_type), alignment_of<impl_type>::value >::type carry_spc_type;
138 Объявляет — carry_spc_type carry_spc;
139 Объявляет — impl_type& carry= *reinterpret_cast<impl_type*>(&carry_spc);
141 Операция — typedef typename aligned_storage< sizeof( impl_type [sequenced_index_sort_max_fill]), alignment_of< impl_type [sequenced_index_sort_max_fill] >::value >::type counter_spc_type;
150 Объявляет — counter_spc_type counter_spc;
151 Объявляет — impl_type* counter= reinterpret_cast<impl_type*>(&counter_spc);
153 Объявляет — std::size_t fill=0;
155 Записывает в carry.prior() значение carry.next()=static_cast<impl_pointer>(&carry)
156 Записывает в counter[0].prior() значение counter[0].next()=static_cast<impl_pointer>(&counter[0])
158 Операция — BOOST_TRY{ while(header->next()!=header->impl()){ impl_type::relink(carry.next(),header->next()); std::size_t i=0; while(i<fill&&counter[i].next()!=static_cast<impl_pointer>(&counter[i])){ sequenced_index_collate<Node>(&carry,&counter[i++],comp); } impl_type::swap( static_cast<impl_pointer>(&carry), static_cast<impl_pointer>(&counter[i])); if(i==fill){ ++fill; counter[fill].prior()=counter[fill].next()= static_cast<impl_pointer>(&counter[fill]); } } for(std::size_t i=1;i<fill;++i){ sequenced_index_collate<Node>(&counter[i],&counter[i-1],comp); } impl_type::swap( header->impl(),static_cast<impl_pointer>(&counter[fill-1])); } BOOST_CATCH(...) { impl_type::relink( header->impl(),carry.next(),static_cast<impl_pointer>(&carry)); for(std::size_t i=0;i<=fill;++i){ impl_type::relink( header->impl(),counter[i].next(), static_cast<impl_pointer>(&counter[i])); } BOOST_RETHROW; } BOOST_CATCH_END } #include <boost/multi_index/detail/restore_wstrict_aliasing.hpp> } /* namespace multi_index::detail */ }
```

<a id="sym-1699255"></a>

## boost::multi_index::detail::serialization_version::serialization_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/serialization_version.hpp, строка 34 · function

```
boost::multi_index::detail::serialization_version::serialization_version()
```

AST · строки 34–35

```
34 Инициализирует — : value(boost::serialization::version<serialization_version>::value)
35 Пустое тело функции.
```

<a id="sym-1699256"></a>

## boost::multi_index::detail::serialization_version::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/serialization_version.hpp, строка 37 · function

```
serialization_version & boost::multi_index::detail::serialization_version::operator =(unsigned int x)
```

Границы Ctags · строки 37–37

```
37 Записывает в value значение x
37 Возвращает *this
```

<a id="sym-1699257"></a>

## boost::multi_index::detail::serialization_version::operator unsigned int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/serialization_version.hpp, строка 39 · function

```
boost::multi_index::detail::serialization_version::operator unsigned int() const
```

Границы Ctags · строки 39–39

```
39 Возвращает value
```

<a id="sym-1699258"></a>

## boost::multi_index::detail::serialization_version::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/serialization_version.hpp, строка 45 · function

```
void boost::multi_index::detail::serialization_version::serialize(Archive & ar,const unsigned int version)
```

Передаёт управление core::split_member с аргументами ar,*this,version. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает core::split_member(ar,*this,version)
```

<a id="sym-1699259"></a>

## boost::multi_index::detail::serialization_version::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/serialization_version.hpp, строка 51 · function

```
void boost::multi_index::detail::serialization_version::save(Archive &,const unsigned int) const
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1699260"></a>

## boost::multi_index::detail::serialization_version::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/serialization_version.hpp, строка 54 · function

```
void boost::multi_index::detail::serialization_version::load(Archive &,const unsigned int version)
```

Выполняет присваивание this->value из version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в this->value значение version
```

<a id="sym-1699261"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/serialization_version.hpp, строка 70 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=version<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699262"></a>

## boost::multi_index::detail::uintptr_aux::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/uintptr_type.hpp, строка 55 · prototype

```
boost::multi_index::detail::uintptr_aux::BOOST_STATIC_CONSTANT(int,index=sizeof (void *)==sizeof (uintptr_candidates<0>::type)?0:sizeof (void *)==sizeof (uintptr_candidates<1>::type)?1:sizeof (void *)==sizeof (uintptr_candidates<2>::type)?2:sizeof (void *)==sizeof (uintptr_candidates<3>::type)?3:sizeof (void *)==sizeof (uintptr_candidates<4>::type)?4:-1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699263"></a>

## boost::multi_index::detail::uintptr_aux::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/uintptr_type.hpp, строка 62 · prototype

```
boost::multi_index::detail::uintptr_aux::BOOST_STATIC_CONSTANT(bool,has_uintptr_type=(index>=0))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699264"></a>

## boost::multi_index::unbounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/unbounded.hpp, строка 31 · prototype

```
detail::unbounded_helper boost::multi_index::unbounded(detail::unbounded_helper)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699267)

<a id="sym-1699265"></a>

## boost::multi_index::detail::unbounded_helper::unbounded_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/unbounded.hpp, строка 37 · function

```
boost::multi_index::detail::unbounded_helper::unbounded_helper()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1699266"></a>

## boost::multi_index::detail::unbounded_helper::unbounded_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/unbounded.hpp, строка 38 · function

```
boost::multi_index::detail::unbounded_helper::unbounded_helper(const unbounded_helper &)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1699267"></a>

## boost::multi_index::unbounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/unbounded.hpp, строка 46 · function

```
detail::unbounded_helper boost::multi_index::unbounded(detail::unbounded_helper)
```

Возвращает результат detail::unbounded_helper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает detail::unbounded_helper()
```

<a id="sym-1699268"></a>

## boost::multi_index::detail::value_comparison::value_comparison

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/value_compare.hpp, строка 32 · function

```
boost::multi_index::detail::value_comparison::value_comparison(const KeyFromValue & key_=KeyFromValue (),const Compare & comp_=Compare ())
```

AST · строки 32–36

```
33 Инициализирует — : key(key_),comp(comp_)
35 Пустое тело функции.
```

<a id="sym-1699269"></a>

## boost::multi_index::detail::value_comparison::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/value_compare.hpp, строка 38 · function

```
bool boost::multi_index::detail::value_comparison::operator ()(typename call_traits<Value>::param_type x,typename call_traits<Value>::param_type y) const
```

AST · строки 38–43

```
42 Возвращает comp(key(x),key(y))
```

<a id="sym-1699270"></a>

## boost::multi_index::detail::vartempl_placement_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/detail/vartempl_support.hpp, строка 235 · function

```
Value * boost::multi_index::detail::vartempl_placement_new(Value * x,Args &&...args)
```

AST · строки 235–238

```
237 Возвращает new(x) Value(std::forward<Args>(args)...)
```

<a id="sym-1699271"></a>

## boost::multi_index::detail::const_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 64 · function

```
disable_if<is_convertible<const ChainedPtr &,Value>,Type>::type boost::multi_index::detail::const_ref_global_fun_base::operator ()(const ChainedPtr & x) const
```

AST · строки 64–67

```
66 Возвращает operator()(*x)
```

<a id="sym-1699272"></a>

## boost::multi_index::detail::const_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 69 · function

```
Type boost::multi_index::detail::const_ref_global_fun_base::operator ()(Value x) const
```

Возвращает результат PtrToFunction с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает PtrToFunction(x)
```

<a id="sym-1699273"></a>

## boost::multi_index::detail::const_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 74 · function

```
Type boost::multi_index::detail::const_ref_global_fun_base::operator ()(const reference_wrapper<typename remove_reference<Value>::type> & x) const
```

AST · строки 74–79

```
78 Возвращает operator()(x.get())
```

<a id="sym-1699274"></a>

## boost::multi_index::detail::const_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 81 · function

```
Type boost::multi_index::detail::const_ref_global_fun_base::operator ()(const reference_wrapper<typename remove_const<typename remove_reference<Value>::type>::type> & x,int=0) const
```

AST · строки 81–94

```
93 Возвращает operator()(x.get())
```

<a id="sym-1699275"></a>

## boost::multi_index::detail::non_const_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 111 · function

```
disable_if<is_convertible<ChainedPtr &,Value>,Type>::type boost::multi_index::detail::non_const_ref_global_fun_base::operator ()(const ChainedPtr & x) const
```

AST · строки 111–114

```
113 Возвращает operator()(*x)
```

<a id="sym-1699276"></a>

## boost::multi_index::detail::non_const_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 116 · function

```
Type boost::multi_index::detail::non_const_ref_global_fun_base::operator ()(Value x) const
```

Возвращает результат PtrToFunction с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает PtrToFunction(x)
```

<a id="sym-1699277"></a>

## boost::multi_index::detail::non_const_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 121 · function

```
Type boost::multi_index::detail::non_const_ref_global_fun_base::operator ()(const reference_wrapper<typename remove_reference<Value>::type> & x) const
```

AST · строки 121–126

```
125 Возвращает operator()(x.get())
```

<a id="sym-1699278"></a>

## boost::multi_index::detail::non_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 143 · function

```
disable_if<is_convertible<const ChainedPtr &,const Value &>,Type>::type boost::multi_index::detail::non_ref_global_fun_base::operator ()(const ChainedPtr & x) const
```

AST · строки 143–146

```
145 Возвращает operator()(*x)
```

<a id="sym-1699279"></a>

## boost::multi_index::detail::non_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 148 · function

```
Type boost::multi_index::detail::non_ref_global_fun_base::operator ()(const Value & x) const
```

Возвращает результат PtrToFunction с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает PtrToFunction(x)
```

<a id="sym-1699280"></a>

## boost::multi_index::detail::non_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 153 · function

```
Type boost::multi_index::detail::non_ref_global_fun_base::operator ()(const reference_wrapper<const Value> & x) const
```

AST · строки 153–156

```
155 Возвращает operator()(x.get())
```

<a id="sym-1699281"></a>

## boost::multi_index::detail::non_ref_global_fun_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/global_fun.hpp, строка 158 · function

```
Type boost::multi_index::detail::non_ref_global_fun_base::operator ()(const reference_wrapper<typename remove_const<Value>::type> & x) const
```

AST · строки 158–162

```
161 Возвращает operator()(x.get())
```

<a id="sym-1699282"></a>

## boost::multi_index::detail::hashed_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 216 · function

```
hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & boost::multi_index::detail::hashed_index::operator =(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x)
```

Границы Ctags · строки 216–221

```
219 Записывает в this->final() значение x.final()
220 Возвращает *this
```

<a id="sym-1699283"></a>

## boost::multi_index::detail::hashed_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 224 · function

```
hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & boost::multi_index::detail::hashed_index::operator =(std::initializer_list<value_type> list)
```

Границы Ctags · строки 224–229

```
227 Записывает в this->final() значение list
228 Возвращает *this
```

<a id="sym-1699284"></a>

## boost::multi_index::detail::hashed_index::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 232 · function

```
allocator_type boost::multi_index::detail::hashed_index::get_allocator() const
```

AST · строки 232–235

```
234 Возвращает this->final().get_allocator()
```

<a id="sym-1699285"></a>

## boost::multi_index::detail::hashed_index::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 239 · function

```
bool boost::multi_index::detail::hashed_index::empty() const
```

Возвращает результат this->final_empty_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–239

```
239 Возвращает this->final_empty_()
```

<a id="sym-1699286"></a>

## boost::multi_index::detail::hashed_index::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 240 · function

```
size_type boost::multi_index::detail::hashed_index::size() const
```

Возвращает результат this->final_size_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 240–240

```
240 Возвращает this->final_size_()
```

<a id="sym-1699287"></a>

## boost::multi_index::detail::hashed_index::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 241 · function

```
size_type boost::multi_index::detail::hashed_index::max_size() const
```

Возвращает результат this->final_max_size_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает this->final_max_size_()
```

<a id="sym-1699288"></a>

## boost::multi_index::detail::hashed_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 245 · function

```
iterator boost::multi_index::detail::hashed_index::begin()
```

Границы Ctags · строки 245–250

```
247 Возвращает make_iterator( index_node_type::from_impl(header()->next()->prior()))
```

<a id="sym-1699289"></a>

## boost::multi_index::detail::hashed_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 251 · function

```
const_iterator boost::multi_index::detail::hashed_index::begin() const
```

Границы Ctags · строки 251–255

```
253 Возвращает make_iterator( index_node_type::from_impl(header()->next()->prior()))
```

<a id="sym-1699290"></a>

## boost::multi_index::detail::hashed_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 257 · function

```
iterator boost::multi_index::detail::hashed_index::end()
```

Границы Ctags · строки 257–257

```
257 Возвращает make_iterator(header())
```

<a id="sym-1699291"></a>

## boost::multi_index::detail::hashed_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 258 · function

```
const_iterator boost::multi_index::detail::hashed_index::end() const
```

Границы Ctags · строки 258–258

```
258 Возвращает make_iterator(header())
```

<a id="sym-1699292"></a>

## boost::multi_index::detail::hashed_index::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 259 · function

```
const_iterator boost::multi_index::detail::hashed_index::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–259

```
259 Возвращает begin()
```

<a id="sym-1699293"></a>

## boost::multi_index::detail::hashed_index::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 260 · function

```
const_iterator boost::multi_index::detail::hashed_index::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–260

```
260 Возвращает end()
```

<a id="sym-1699294"></a>

## boost::multi_index::detail::hashed_index::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 262 · function

```
iterator boost::multi_index::detail::hashed_index::iterator_to(const value_type & x)
```

AST · строки 262–266

```
264 Возвращает make_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1699295"></a>

## boost::multi_index::detail::hashed_index::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 268 · function

```
const_iterator boost::multi_index::detail::hashed_index::iterator_to(const value_type & x) const
```

AST · строки 268–272

```
270 Возвращает make_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1699296"></a>

## boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 276 · function

```
boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL(pair_return_type,emplace,emplace_impl)
```

Границы Ctags · строки 276–287

```
284 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
285 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_(x);
286 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699297"></a>

## boost::multi_index::detail::hashed_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 289 · function

```
std::pair<iterator,bool> boost::multi_index::detail::hashed_index::insert(BOOST_RV_REF (value_type)x)
```

AST · строки 289–294

```
291 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
292 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_rv_(x);
293 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699298"></a>

## boost::multi_index::detail::hashed_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 296 · function

```
iterator boost::multi_index::detail::hashed_index::insert(iterator position,const value_type & x)
```

AST · строки 296–304

```
298 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
299 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
300 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
301 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_( x,static_cast<final_node_type*>(position.get_node()));
303 Возвращает make_iterator(p.first)
```

<a id="sym-1699299"></a>

## boost::multi_index::detail::hashed_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 306 · function

```
iterator boost::multi_index::detail::hashed_index::insert(iterator position,BOOST_RV_REF (value_type)x)
```

AST · строки 306–314

```
308 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
309 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
310 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
311 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_rv_( x,static_cast<final_node_type*>(position.get_node()));
313 Возвращает make_iterator(p.first)
```

<a id="sym-1699300"></a>

## boost::multi_index::detail::hashed_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 317 · function

```
void boost::multi_index::detail::hashed_index::insert(InputIterator first,InputIterator last)
```

AST · строки 317–321

```
319 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
320 Цикл — for(;first!=last;++first)
320   Вызывает this->final_insert_ref_(*first)
```

<a id="sym-1699301"></a>

## boost::multi_index::detail::hashed_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 324 · function

```
void boost::multi_index::detail::hashed_index::insert(std::initializer_list<value_type> list)
```

AST · строки 324–327

```
326 Вызывает insert(list.begin(),list.end())
```

<a id="sym-1699302"></a>

## boost::multi_index::detail::hashed_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 330 · function

```
insert_return_type boost::multi_index::detail::hashed_index::insert(BOOST_RV_REF (node_type)nh)
```

AST · строки 330–336

```
332 Если (nh)
332   Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,nh)
333 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
334 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_nh_(nh);
335 Возвращает insert_return_type(make_iterator(p.first),p.second,boost::move(nh))
```

<a id="sym-1699303"></a>

## boost::multi_index::detail::hashed_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 338 · function

```
iterator boost::multi_index::detail::hashed_index::insert(const_iterator position,BOOST_RV_REF (node_type)nh)
```

AST · строки 338–347

```
340 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
341 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
342 Если (nh)
342   Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,nh)
343 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
344 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_nh_( nh,static_cast<final_node_type*>(position.get_node()));
346 Возвращает make_iterator(p.first)
```

<a id="sym-1699304"></a>

## boost::multi_index::detail::hashed_index::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 349 · function

```
node_type boost::multi_index::detail::hashed_index::extract(const_iterator position)
```

AST · строки 349–357

```
351 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
352 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
353 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
354 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
355 Возвращает this->final_extract_( static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699305"></a>

## boost::multi_index::detail::hashed_index::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 359 · function

```
node_type boost::multi_index::detail::hashed_index::extract(key_param_type x)
```

AST · строки 359–364

```
361 Объявляет — iterator position=find(x);
362 Если (position==end())
362   Возвращает node_type()
363 Иначе
363   Возвращает extract(position)
```

<a id="sym-1699306"></a>

## boost::multi_index::detail::hashed_index::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 366 · function

```
iterator boost::multi_index::detail::hashed_index::erase(iterator position)
```

AST · строки 366–374

```
368 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
369 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
370 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
371 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
372 Вызывает this->final_erase_(static_cast<final_node_type*>(position++.get_node()))
373 Возвращает position
```

<a id="sym-1699307"></a>

## boost::multi_index::detail::hashed_index::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 376 · function

```
size_type boost::multi_index::detail::hashed_index::erase(key_param_type k)
```

AST · строки 376–397

```
378 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
380 Объявляет — std::size_t buc=buckets.position(hash_(k));
381 Цикл — for(node_impl_pointer x=buckets.at(buc)->prior(); x!=node_impl_pointer(0);x=node_alg::next_to_inspect(x))
383   Если (eq_(k,key(index_node_type::from_impl(x)->value())))
384     Объявляет — node_impl_pointer y=end_of_range(x);
385     Объявляет — size_type s=0;
386     Тело цикла — do
387       Объявляет — node_impl_pointer z=node_alg::after(x);
388       Вызывает this->final_erase_( static_cast<final_node_type*>(index_node_type::from_impl(x)))
390       Записывает в x значение z
391       Операция — ++s
386     Условие продолжения — (x!=y)
393     Возвращает s
396 Возвращает 0
```

<a id="sym-1699308"></a>

## boost::multi_index::detail::hashed_index::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 399 · function

```
iterator boost::multi_index::detail::hashed_index::erase(iterator first,iterator last)
```

AST · строки 399–411

```
401 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
402 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
403 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,*this)
404 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,*this)
405 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
406 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
407 Цикл с условием — while(first!=last)
408   Записывает в first значение erase(first)
410 Возвращает first
```

<a id="sym-1699309"></a>

## boost::multi_index::detail::hashed_index::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 413 · function

```
bool boost::multi_index::detail::hashed_index::replace(iterator position,const value_type & x)
```

AST · строки 413–421

```
415 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
416 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
417 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
418 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
419 Возвращает this->final_replace_( x,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699310"></a>

## boost::multi_index::detail::hashed_index::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 423 · function

```
bool boost::multi_index::detail::hashed_index::replace(iterator position,BOOST_RV_REF (value_type)x)
```

AST · строки 423–431

```
425 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
426 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
427 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
428 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
429 Возвращает this->final_replace_rv_( x,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699311"></a>

## boost::multi_index::detail::hashed_index::modify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 434 · function

```
bool boost::multi_index::detail::hashed_index::modify(iterator position,Modifier mod)
```

AST · строки 434–452

```
436 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
437 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
438 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
439 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
441 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
447   Вызывает position.detach()
450 Возвращает this->final_modify_( mod,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699312"></a>

## boost::multi_index::detail::hashed_index::modify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 455 · function

```
bool boost::multi_index::detail::hashed_index::modify(iterator position,Modifier mod,Rollback back_)
```

AST · строки 455–473

```
457 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
458 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
459 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
460 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
462 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
468   Вызывает position.detach()
471 Возвращает this->final_modify_( mod,back_,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699313"></a>

## boost::multi_index::detail::hashed_index::modify_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 476 · function

```
bool boost::multi_index::detail::hashed_index::modify_key(iterator position,Modifier mod)
```

AST · строки 476–484

```
478 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
479 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
480 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
481 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
482 Возвращает modify( position,modify_key_adaptor<Modifier,value_type,KeyFromValue>(mod,key))
```

<a id="sym-1699314"></a>

## boost::multi_index::detail::hashed_index::modify_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 487 · function

```
bool boost::multi_index::detail::hashed_index::modify_key(iterator position,Modifier mod,Rollback back_)
```

AST · строки 487–497

```
489 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
490 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
491 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
492 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
493 Возвращает modify( position, modify_key_adaptor<Modifier,value_type,KeyFromValue>(mod,key), modify_key_adaptor<Rollback,value_type,KeyFromValue>(back_,key))
```

<a id="sym-1699315"></a>

## boost::multi_index::detail::hashed_index::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 499 · function

```
void boost::multi_index::detail::hashed_index::clear()
```

Границы Ctags · строки 499–503

```
501 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
502 Вызывает this->final_clear_()
```

<a id="sym-1699316"></a>

## boost::multi_index::detail::hashed_index::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 505 · function

```
void boost::multi_index::detail::hashed_index::swap(hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x)
```

AST · строки 505–510

```
507 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
508 Вызывает BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT_OF(x)
509 Вызывает this->final_swap_(x.final())
```

<a id="sym-1699317"></a>

## boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 513 · function

```
boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(hashed_index,Index,void)
```

Границы Ctags · строки 513–517

```
516 Вызывает merge(x,x.begin(),x.end())
```

<a id="sym-1699318"></a>

## boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 520 · function

```
boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(hashed_index,Index,void)
```

Границы Ctags · строки 520–521

```
521 Вызывает merge(static_cast<Index&>(x))
```

<a id="sym-1699319"></a>

## boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 524 · function

```
boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(hashed_index,Index,pair_return_type)
```

Границы Ctags · строки 524–541

```
527 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(i)
528 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(i)
529 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(i,x)
530 Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,x)
531 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
532 Если (x.end().get_node()==this->header())
533   Возвращает std::pair<iterator,bool>( make_iterator(static_cast<final_node_type*>(i.get_node())),true)
536 Иначе
537   Объявляет — std::pair<final_node_type*,bool> p=this->final_transfer_( x,static_cast<final_node_type*>(i.get_node()));
539   Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699320"></a>

## boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 544 · function

```
boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(hashed_index,Index,pair_return_type)
```

Границы Ctags · строки 544–548

```
547 Возвращает merge(static_cast<Index&>(x),i)
```

<a id="sym-1699321"></a>

## boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 551 · function

```
boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(hashed_index,Index,void)
```

Границы Ctags · строки 551–567

```
557 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
558 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
559 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,x)
560 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,x)
561 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
562 Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,x)
563 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
564 Если (x.end().get_node()!=this->header())
565   Вызывает this->final_transfer_range_(x,first,last)
```

<a id="sym-1699322"></a>

## boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 570 · function

```
boost::multi_index::detail::hashed_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(hashed_index,Index,void)
```

Границы Ctags · строки 570–577

```
576 Вызывает merge(static_cast<Index&>(x),first,last)
```

<a id="sym-1699323"></a>

## boost::multi_index::detail::hashed_index::key_extractor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 581 · function

```
key_from_value boost::multi_index::detail::hashed_index::key_extractor() const
```

AST · строки 581–581

```
581 Возвращает key
```

<a id="sym-1699324"></a>

## boost::multi_index::detail::hashed_index::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 582 · function

```
hasher boost::multi_index::detail::hashed_index::hash_function() const
```

AST · строки 582–582

```
582 Возвращает hash_
```

<a id="sym-1699325"></a>

## boost::multi_index::detail::hashed_index::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 583 · function

```
key_equal boost::multi_index::detail::hashed_index::key_eq() const
```

AST · строки 583–583

```
583 Возвращает eq_
```

<a id="sym-1699326"></a>

## boost::multi_index::detail::hashed_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 597 · function

```
iterator boost::multi_index::detail::hashed_index::find(const CompatibleKey & k) const
```

Возвращает результат find с аргументами k,hash_,eq_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает find(k,hash_,eq_)
```

<a id="sym-1699327"></a>

## boost::multi_index::detail::hashed_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 605 · function

```
iterator boost::multi_index::detail::hashed_index::find(const CompatibleKey & k,const CompatibleHash & hash,const CompatiblePred & eq) const
```

AST · строки 605–611

```
609 Возвращает find( k,hash,eq,promotes_1st_arg<CompatiblePred,CompatibleKey,key_type>())
```

<a id="sym-1699328"></a>

## boost::multi_index::detail::hashed_index::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 614 · function

```
size_type boost::multi_index::detail::hashed_index::count(const CompatibleKey & k) const
```

Возвращает результат count с аргументами k,hash_,eq_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает count(k,hash_,eq_)
```

<a id="sym-1699329"></a>

## boost::multi_index::detail::hashed_index::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 622 · function

```
size_type boost::multi_index::detail::hashed_index::count(const CompatibleKey & k,const CompatibleHash & hash,const CompatiblePred & eq) const
```

AST · строки 622–628

```
626 Возвращает count( k,hash,eq,promotes_1st_arg<CompatiblePred,CompatibleKey,key_type>())
```

<a id="sym-1699330"></a>

## boost::multi_index::detail::hashed_index::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 631 · function

```
bool boost::multi_index::detail::hashed_index::contains(const CompatibleKey & k) const
```

Возвращает результат contains с аргументами k,hash_,eq_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает contains(k,hash_,eq_)
```

<a id="sym-1699331"></a>

## boost::multi_index::detail::hashed_index::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 639 · function

```
bool boost::multi_index::detail::hashed_index::contains(const CompatibleKey & k,const CompatibleHash & hash,const CompatiblePred & eq) const
```

AST · строки 639–644

```
643 Возвращает find(k,hash,eq)!=end()
```

<a id="sym-1699332"></a>

## boost::multi_index::detail::hashed_index::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 647 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::hashed_index::equal_range(const CompatibleKey & k) const
```

Возвращает результат equal_range с аргументами k,hash_,eq_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает equal_range(k,hash_,eq_)
```

<a id="sym-1699333"></a>

## boost::multi_index::detail::hashed_index::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 655 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::hashed_index::equal_range(const CompatibleKey & k,const CompatibleHash & hash,const CompatiblePred & eq) const
```

AST · строки 655–661

```
659 Возвращает equal_range( k,hash,eq,promotes_1st_arg<CompatiblePred,CompatibleKey,key_type>())
```

<a id="sym-1699334"></a>

## boost::multi_index::detail::hashed_index::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 665 · function

```
size_type boost::multi_index::detail::hashed_index::bucket_count() const
```

AST · строки 665–668

```
667 Возвращает static_cast<size_type>(buckets.size())
```

<a id="sym-1699335"></a>

## boost::multi_index::detail::hashed_index::max_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 670 · function

```
size_type boost::multi_index::detail::hashed_index::max_bucket_count() const
```

AST · строки 670–670

```
670 Возвращает static_cast<size_type>(-1)
```

<a id="sym-1699336"></a>

## boost::multi_index::detail::hashed_index::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 672 · function

```
size_type boost::multi_index::detail::hashed_index::bucket_size(size_type n) const
```

AST · строки 672–680

```
674 Объявляет — size_type res=0;
675 Цикл — for(node_impl_pointer x=buckets.at(n)->prior(); x!=node_impl_pointer(0);x=node_alg::after_local(x))
677   Операция — ++res
679 Возвращает res
```

<a id="sym-1699337"></a>

## boost::multi_index::detail::hashed_index::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 682 · function

```
size_type boost::multi_index::detail::hashed_index::bucket(key_param_type k) const
```

AST · строки 682–685

```
684 Возвращает static_cast<size_type>(buckets.position(hash_(k)))
```

<a id="sym-1699338"></a>

## boost::multi_index::detail::hashed_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 687 · function

```
local_iterator boost::multi_index::detail::hashed_index::begin(size_type n)
```

AST · строки 687–690

```
689 Возвращает const_cast<const hashed_index*>(this)->begin(n)
```

<a id="sym-1699339"></a>

## boost::multi_index::detail::hashed_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 692 · function

```
const_local_iterator boost::multi_index::detail::hashed_index::begin(size_type n) const
```

AST · строки 692–697

```
694 Объявляет — node_impl_pointer x=buckets.at(n)->prior();
695 Если (x==node_impl_pointer(0))
695   Возвращает end(n)
696 Возвращает make_local_iterator(index_node_type::from_impl(x))
```

<a id="sym-1699340"></a>

## boost::multi_index::detail::hashed_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 699 · function

```
local_iterator boost::multi_index::detail::hashed_index::end(size_type n)
```

AST · строки 699–702

```
701 Возвращает const_cast<const hashed_index*>(this)->end(n)
```

<a id="sym-1699341"></a>

## boost::multi_index::detail::hashed_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 704 · function

```
const_local_iterator boost::multi_index::detail::hashed_index::end(size_type) const
```

Возвращает результат make_local_iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает make_local_iterator(0)
```

<a id="sym-1699342"></a>

## boost::multi_index::detail::hashed_index::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 709 · function

```
const_local_iterator boost::multi_index::detail::hashed_index::cbegin(size_type n) const
```

Возвращает результат begin с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–709

```
709 Возвращает begin(n)
```

<a id="sym-1699343"></a>

## boost::multi_index::detail::hashed_index::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 710 · function

```
const_local_iterator boost::multi_index::detail::hashed_index::cend(size_type n) const
```

Возвращает результат end с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–710

```
710 Возвращает end(n)
```

<a id="sym-1699344"></a>

## boost::multi_index::detail::hashed_index::local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 712 · function

```
local_iterator boost::multi_index::detail::hashed_index::local_iterator_to(const value_type & x)
```

AST · строки 712–716

```
714 Возвращает make_local_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1699345"></a>

## boost::multi_index::detail::hashed_index::local_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 718 · function

```
const_local_iterator boost::multi_index::detail::hashed_index::local_iterator_to(const value_type & x) const
```

AST · строки 718–722

```
720 Возвращает make_local_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1699346"></a>

## boost::multi_index::detail::hashed_index::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 726 · function

```
float boost::multi_index::detail::hashed_index::load_factor() const
```

AST · строки 726–727

```
727 Возвращает static_cast<float>(size())/bucket_count()
```

<a id="sym-1699347"></a>

## boost::multi_index::detail::hashed_index::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 728 · function

```
float boost::multi_index::detail::hashed_index::max_load_factor() const
```

AST · строки 728–728

```
728 Возвращает mlf
```

<a id="sym-1699348"></a>

## boost::multi_index::detail::hashed_index::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 729 · function

```
void boost::multi_index::detail::hashed_index::max_load_factor(float z)
```

AST · строки 729–729

```
729 Записывает в mlf значение z
729 Вызывает calculate_max_load()
```

<a id="sym-1699349"></a>

## boost::multi_index::detail::hashed_index::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 731 · function

```
void boost::multi_index::detail::hashed_index::rehash(size_type n)
```

AST · строки 731–743

```
733 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
734 Если (size()<=max_load&&n<=bucket_count())
734   Завершает вызов без значения
736 Объявляет — size_type bc =(std::numeric_limits<size_type>::max)();
737 Объявляет — float fbc=1.0f+static_cast<float>(size())/mlf;
738 Если (bc>fbc)
739   Записывает в bc значение static_cast<size_type>(fbc)
740   Если (bc<n)
740     Записывает в bc значение n
742 Вызывает unchecked_rehash(bc)
```

<a id="sym-1699350"></a>

## boost::multi_index::detail::hashed_index::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 745 · function

```
void boost::multi_index::detail::hashed_index::reserve(size_type n)
```

AST · строки 745–748

```
747 Вызывает rehash(static_cast<size_type>(std::ceil(static_cast<float>(n)/mlf)))
```

<a id="sym-1699351"></a>

## boost::multi_index::detail::hashed_index::calculate_max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 764 · prototype

```
boost::multi_index::detail::hashed_index::calculate_max_load()
```

Вхождение вызова · строки 764–764

```
764 В теле другой функции вызывается calculate_max_load(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1699352"></a>

## boost::multi_index::detail::hashed_index::hashed_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 767 · function

```
boost::multi_index::detail::hashed_index::hashed_index(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x)
```

AST · строки 767–785

```
768 Инициализирует — : super(x), key(x.key), hash_(x.hash_), eq_(x.eq_), buckets(x.get_allocator(),header()->impl(),x.buckets.size()), mlf(x.mlf), max_load(x.max_load) #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE) ,safe(*this)
781 Пустое тело функции.
```

<a id="sym-1699353"></a>

## boost::multi_index::detail::hashed_index::hashed_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 787 · function

```
boost::multi_index::detail::hashed_index::hashed_index(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,do_not_copy_elements_tag)
```

AST · строки 787–803

```
789 Инициализирует — : super(x,do_not_copy_elements_tag()), key(x.key), hash_(x.hash_), eq_(x.eq_), buckets(x.get_allocator(),header()->impl(),0), mlf(1.0f) #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE) ,safe(*this)
802 Вызывает calculate_max_load()
```

<a id="sym-1699354"></a>

## boost::multi_index::detail::hashed_index::~hashed_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 805 · function

```
boost::multi_index::detail::hashed_index::~hashed_index()
```

AST · строки 805–808

```
806 Пустое тело функции.
```

<a id="sym-1699355"></a>

## boost::multi_index::detail::hashed_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 811 · function

```
iterator boost::multi_index::detail::hashed_index::make_iterator(index_node_type * node)
```

Возвращает результат iterator с аргументами node,&safe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–814

```
813 Возвращает iterator(node,&safe)
```

<a id="sym-1699356"></a>

## boost::multi_index::detail::hashed_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 816 · function

```
const_iterator boost::multi_index::detail::hashed_index::make_iterator(index_node_type * node) const
```

AST · строки 816–819

```
818 Возвращает const_iterator(node,const_cast<safe_container*>(&safe))
```

<a id="sym-1699357"></a>

## boost::multi_index::detail::hashed_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 821 · function

```
iterator boost::multi_index::detail::hashed_index::make_iterator(index_node_type * node)
```

Возвращает результат iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–824

```
823 Возвращает iterator(node)
```

<a id="sym-1699358"></a>

## boost::multi_index::detail::hashed_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 826 · function

```
const_iterator boost::multi_index::detail::hashed_index::make_iterator(index_node_type * node) const
```

Возвращает результат const_iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает const_iterator(node)
```

<a id="sym-1699359"></a>

## boost::multi_index::detail::hashed_index::make_local_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 832 · function

```
local_iterator boost::multi_index::detail::hashed_index::make_local_iterator(index_node_type * node)
```

Возвращает результат local_iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает local_iterator(node)
```

<a id="sym-1699360"></a>

## boost::multi_index::detail::hashed_index::make_local_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 837 · function

```
const_local_iterator boost::multi_index::detail::hashed_index::make_local_iterator(index_node_type * node) const
```

Возвращает результат const_local_iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает const_local_iterator(node)
```

<a id="sym-1699361"></a>

## boost::multi_index::detail::hashed_index::copy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 842 · function

```
void boost::multi_index::detail::hashed_index::copy_(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,const copy_map_type & map)
```

AST · строки 842–847

```
846 Вызывает copy_(x,map,Category())
```

<a id="sym-1699362"></a>

## boost::multi_index::detail::hashed_index::copy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 849 · function

```
void boost::multi_index::detail::hashed_index::copy_(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,const copy_map_type & map,hashed_unique_tag)
```

AST · строки 849–879

```
853 Если (x.size()!=0)
854   Объявляет — node_impl_pointer end_org=x.header()->impl(), org=end_org, cpy=header()->impl();
857   Тело цикла — do
858     Объявляет — node_impl_pointer prev_org=org->prior(), prev_cpy= static_cast<index_node_type*>(map.find(static_cast<final_node_type*>( index_node_type::from_impl(prev_org))))->impl();
862     Записывает в cpy->prior() значение prev_cpy
863     Если (node_alg::is_first_of_bucket(org))
864       Объявляет — node_impl_base_pointer buc_org=prev_org->next(), buc_cpy= buckets.begin()+(buc_org-x.buckets.begin());
867       Записывает в prev_cpy->next() значение buc_cpy
868       Записывает в buc_cpy->prior() значение cpy
870     Иначе
871       Записывает в prev_cpy->next() значение node_impl_type::base_pointer_from(cpy)
873     Записывает в org значение prev_org
874     Записывает в cpy значение prev_cpy
857   Условие продолжения — (org!=end_org)
878 Вызывает super::copy_(x,map)
```

<a id="sym-1699363"></a>

## boost::multi_index::detail::hashed_index::copy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 881 · function

```
void boost::multi_index::detail::hashed_index::copy_(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,const copy_map_type & map,hashed_non_unique_tag)
```

AST · строки 881–931

```
885 Если (x.size()!=0)
886   Объявляет — node_impl_pointer end_org=x.header()->impl(), org=end_org, cpy=header()->impl();
889   Тело цикла — do
890     Объявляет — node_impl_pointer next_org=node_alg::after(org), next_cpy= static_cast<index_node_type*>(map.find(static_cast<final_node_type*>( index_node_type::from_impl(next_org))))->impl();
894     Если (node_alg::is_first_of_bucket(next_org))
895       Объявляет — node_impl_base_pointer buc_org=org->next(), buc_cpy= buckets.begin()+(buc_org-x.buckets.begin());
898       Записывает в cpy->next() значение buc_cpy
899       Записывает в buc_cpy->prior() значение next_cpy
900       Записывает в next_cpy->prior() значение cpy
902     Иначе
903       Если (org->next()==node_impl_type::base_pointer_from(next_org))
904         Записывает в cpy->next() значение node_impl_type::base_pointer_from(next_cpy)
906       Иначе
907         Записывает в cpy->next() значение node_impl_type::base_pointer_from( static_cast<index_node_type*>( map.find(static_cast<final_node_type*>( index_node_type::from_impl( node_impl_type::pointer_from(org->next())))))->impl())
915       Если (next_org->prior()!=org)
916         Записывает в next_cpy->prior() значение static_cast<index_node_type*>( map.find(static_cast<final_node_type*>( index_node_type::from_impl(next_org->prior()))))->impl()
921       Иначе
922         Записывает в next_cpy->prior() значение cpy
925     Записывает в org значение next_org
926     Записывает в cpy значение next_cpy
889   Условие продолжения — (org!=end_org)
930 Вызывает super::copy_(x,map)
```

<a id="sym-1699364"></a>

## boost::multi_index::detail::hashed_index::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 934 · function

```
final_node_type * boost::multi_index::detail::hashed_index::insert_(value_param_type v,final_node_type * & x,Variant variant)
```

AST · строки 934–949

```
937 Вызывает reserve_for_insert(size()+1)
939 Объявляет — std::size_t buc=find_bucket(v);
940 Объявляет — link_info pos(buckets.at(buc));
941 Если (!link_point(v,pos))
942   Возвращает static_cast<final_node_type*>( index_node_type::from_impl(node_impl_type::pointer_from(pos)))
946 Объявляет — final_node_type* res=super::insert_(v,x,variant);
947 Если (res==x)
947   Вызывает link(static_cast<index_node_type*>(x),pos)
948 Возвращает res
```

<a id="sym-1699365"></a>

## boost::multi_index::detail::hashed_index::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 952 · function

```
final_node_type * boost::multi_index::detail::hashed_index::insert_(value_param_type v,index_node_type * position,final_node_type * & x,Variant variant)
```

AST · строки 952–968

```
956 Вызывает reserve_for_insert(size()+1)
958 Объявляет — std::size_t buc=find_bucket(v);
959 Объявляет — link_info pos(buckets.at(buc));
960 Если (!link_point(v,pos))
961   Возвращает static_cast<final_node_type*>( index_node_type::from_impl(node_impl_type::pointer_from(pos)))
965 Объявляет — final_node_type* res=super::insert_(v,position,x,variant);
966 Если (res==x)
966   Вызывает link(static_cast<index_node_type*>(x),pos)
967 Возвращает res
```

<a id="sym-1699366"></a>

## boost::multi_index::detail::hashed_index::extract_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 971 · function

```
void boost::multi_index::detail::hashed_index::extract_(index_node_type * x,Dst dst)
```

AST · строки 971–979

```
973 Вызывает unlink(x)
974 Вызывает super::extract_(x,dst.next())
976 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
977   Вызывает transfer_iterators(dst.get(),x)
```

<a id="sym-1699367"></a>

## boost::multi_index::detail::hashed_index::delete_all_nodes_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 981 · function

```
void boost::multi_index::detail::hashed_index::delete_all_nodes_()
```

AST · строки 981–984

```
983 Вызывает delete_all_nodes_(Category())
```

<a id="sym-1699368"></a>

## boost::multi_index::detail::hashed_index::delete_all_nodes_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 986 · function

```
void boost::multi_index::detail::hashed_index::delete_all_nodes_(hashed_unique_tag)
```

AST · строки 986–994

```
988 Цикл — for(node_impl_pointer x_end=header()->impl(),x=x_end->prior();x!=x_end;)
989   Объявляет — node_impl_pointer y=x->prior();
990   Вызывает this->final_delete_node_( static_cast<final_node_type*>(index_node_type::from_impl(x)))
992   Записывает в x значение y
```

<a id="sym-1699369"></a>

## boost::multi_index::detail::hashed_index::delete_all_nodes_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 996 · function

```
void boost::multi_index::detail::hashed_index::delete_all_nodes_(hashed_non_unique_tag)
```

AST · строки 996–1013

```
998 Цикл — for(node_impl_pointer x_end=header()->impl(),x=x_end->prior();x!=x_end;)
999   Объявляет — node_impl_pointer y=x->prior();
1000   Если (y->next()!=node_impl_type::base_pointer_from(x)&& y->next()->prior()!=x)
1006     Объявляет — node_impl_pointer first=node_impl_type::pointer_from(y->next());
1007     Записывает в first->next()->prior() значение first
1009   Вызывает this->final_delete_node_( static_cast<final_node_type*>(index_node_type::from_impl(x)))
1011   Записывает в x значение y
```

<a id="sym-1699370"></a>

## boost::multi_index::detail::hashed_index::clear_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1015 · function

```
void boost::multi_index::detail::hashed_index::clear_()
```

AST · строки 1015–1023

```
1017 Вызывает super::clear_()
1018 Вызывает buckets.clear(header()->impl())
1020 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
1021   Вызывает safe.detach_dereferenceable_iterators()
```

<a id="sym-1699371"></a>

## boost::multi_index::detail::hashed_index::swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1026 · function

```
void boost::multi_index::detail::hashed_index::swap_(hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,BoolConstant swap_allocators)
```

AST · строки 1026–1042

```
1030 Вызывает adl_swap(key,x.key)
1031 Вызывает adl_swap(hash_,x.hash_)
1032 Вызывает adl_swap(eq_,x.eq_)
1033 Вызывает buckets.swap(x.buckets,swap_allocators)
1034 Вызывает std::swap(mlf,x.mlf)
1035 Вызывает std::swap(max_load,x.max_load)
1037 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
1038   Вызывает safe.swap(x.safe)
1041 Вызывает super::swap_(x,swap_allocators)
```

<a id="sym-1699372"></a>

## boost::multi_index::detail::hashed_index::swap_elements_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1044 · function

```
void boost::multi_index::detail::hashed_index::swap_elements_(hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x)
```

AST · строки 1044–1056

```
1047 Вызывает buckets.swap(x.buckets)
1048 Вызывает std::swap(mlf,x.mlf)
1049 Вызывает std::swap(max_load,x.max_load)
1051 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
1052   Вызывает safe.swap(x.safe)
1055 Вызывает super::swap_elements_(x)
```

<a id="sym-1699373"></a>

## boost::multi_index::detail::hashed_index::replace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1059 · function

```
bool boost::multi_index::detail::hashed_index::replace_(value_param_type v,index_node_type * x,Variant variant)
```

AST с фрагментами · строки 1059–1083

```
1061 Если (eq_(key(v),key(x->value())))
1062   Возвращает super::replace_(v,x,variant)
1065 Объявляет — unlink_undo undo;
1066 Вызывает unlink(x,undo)
1068 Операция — BOOST_TRY{ std::size_t buc=find_bucket(v)
1070 Объявляет — link_info pos(buckets.at(buc));
1071 Если (link_point(v,pos)&&super::replace_(v,x,variant))
1072   Вызывает link(x,pos)
1073   Возвращает true
1075 Вызывает undo()
1076 Возвращает false
```

<a id="sym-1699374"></a>

## boost::multi_index::detail::hashed_index::modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1085 · function

```
bool boost::multi_index::detail::hashed_index::modify_(index_node_type * x)
```

AST с фрагментами · строки 1085–1145

```
1087 Объявляет — std::size_t buc;
1088 Объявляет — bool b;
1089 Операция — BOOST_TRY{ buc=find_bucket(x->value())
1091 Записывает в b значение in_place(x->impl(),key(x->value()),buc)
```

<a id="sym-1699375"></a>

## boost::multi_index::detail::hashed_index::modify_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1147 · function

```
bool boost::multi_index::detail::hashed_index::modify_rollback_(index_node_type * x)
```

AST с фрагментами · строки 1147–1171

```
1149 Объявляет — std::size_t buc=find_bucket(x->value());
1150 Если (in_place(x->impl(),key(x->value()),buc))
1151   Возвращает super::modify_rollback_(x)
1154 Объявляет — unlink_undo undo;
1155 Вызывает unlink(x,undo)
1157 Операция — BOOST_TRY{ link_info pos(buckets.at(buc))
1159 Если (link_point(x->value(),pos)&&super::modify_rollback_(x))
1160   Вызывает link(x,pos)
1161   Возвращает true
1163 Вызывает undo()
1164 Возвращает false
```

<a id="sym-1699376"></a>

## boost::multi_index::detail::hashed_index::check_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1173 · function

```
bool boost::multi_index::detail::hashed_index::check_rollback_(index_node_type * x) const
```

AST · строки 1173–1177

```
1175 Объявляет — std::size_t buc=find_bucket(x->value());
1176 Возвращает in_place(x->impl(),key(x->value()),buc)&&super::check_rollback_(x)
```

<a id="sym-1699377"></a>

## boost::multi_index::detail::hashed_index::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1189 · function

```
bool boost::multi_index::detail::hashed_index::equals(const hashed_index & x) const
```

AST · строки 1189–1189

```
1189 Возвращает equals(x,Category())
```

<a id="sym-1699378"></a>

## boost::multi_index::detail::hashed_index::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1191 · function

```
bool boost::multi_index::detail::hashed_index::equals(const hashed_index & x,hashed_unique_tag) const
```

AST · строки 1191–1200

```
1193 Если (size()!=x.size())
1193   Возвращает false
1194 Цикл — for(const_iterator it=begin(),it_end=end(),it2_end=x.end(); it!=it_end;++it)
1196   Объявляет — const_iterator it2=x.find(key(*it));
1197   Если (it2==it2_end||!(*it==*it2))
1197     Возвращает false
1199 Возвращает true
```

<a id="sym-1699379"></a>

## boost::multi_index::detail::hashed_index::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1202 · function

```
bool boost::multi_index::detail::hashed_index::equals(const hashed_index & x,hashed_non_unique_tag) const
```

AST · строки 1202–1231

```
1204 Если (size()!=x.size())
1204   Возвращает false
1205 Цикл — for(const_iterator it=begin(),it_end=end();it!=it_end;)
1206   Объявляет — const_iterator it2,it2_last;
1207   Записывает в boost::tie(it2,it2_last) значение x.equal_range(key(*it))
1208   Если (it2==it2_last)
1208     Возвращает false
1210   Объявляет — const_iterator it_last=make_iterator( index_node_type::from_impl(end_of_range(it.get_node()->impl())));
1212   Если (std::distance(it,it_last)!=std::distance(it2,it2_last))
1212     Возвращает false
1218   Цикл — for(;it!=it_last;++it,++it2)
1219     Если (!(*it==*it2))
1219       Выходит из ближайшего цикла или switch — break;
1221   Если (it!=it_last)
1222     Цикл — for(const_iterator scan=it;scan!=it_last;++scan)
1223       Если (std::find(it,scan,*scan)!=scan)
1223         Переходит к следующей итерации — continue;
1224       Объявляет — difference_type matches=std::count(it2,it2_last,*scan);
1225       Если (matches==0||matches!=std::count(scan,it_last,*scan))
1225         Возвращает false
1227     Записывает в it значение it_last
1230 Возвращает true
```

<a id="sym-1699380"></a>

## boost::multi_index::detail::hashed_index::save_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1237 · function

```
void boost::multi_index::detail::hashed_index::save_(Archive & ar,const unsigned int version,const index_saver_type & sm) const
```

AST · строки 1237–1242

```
1240 Операция — ar<<core::make_nvp("position",buckets)
1241 Вызывает super::save_(ar,version,sm)
```

<a id="sym-1699381"></a>

## boost::multi_index::detail::hashed_index::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1245 · function

```
void boost::multi_index::detail::hashed_index::load_(Archive & ar,const unsigned int version,const index_loader_type & lm)
```

AST · строки 1245–1249

```
1247 Операция — ar>>core::make_nvp("position",buckets)
1248 Вызывает super::load_(ar,version,lm)
```

<a id="sym-1699382"></a>

## boost::multi_index::detail::hashed_index::invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1255 · function

```
bool boost::multi_index::detail::hashed_index::invariant_() const
```

AST · строки 1255–1279

```
1257 Если (size()==0||begin()==end())
1258   Если (size()!=0||begin()!=end())
1258     Возвращает false
1260 Иначе
1261   Объявляет — size_type s0=0;
1262   Цикл — for(const_iterator it=begin(),it_end=end();it!=it_end;++it,++s0)
1263   Если (s0!=size())
1263     Возвращает false
1265   Объявляет — size_type s1=0;
1266   Цикл — for(size_type buc=0;buc<bucket_count();++buc)
1267     Объявляет — size_type ss1=0;
1268     Цикл — for(const_local_iterator it=begin(buc),it_end=end(buc); it!=it_end;++it,++ss1)
1270       Если (find_bucket(*it)!=buc)
1270         Возвращает false
1272     Если (ss1!=bucket_size(buc))
1272       Возвращает false
1273     Обновляет s1 операцией += с ss1
1275   Если (s1!=size())
1275     Возвращает false
1278 Возвращает super::invariant_()
```

<a id="sym-1699383"></a>

## boost::multi_index::detail::hashed_index::check_invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1285 · function

```
void boost::multi_index::detail::hashed_index::check_invariant_() const
```

Передаёт управление this->final_check_invariant_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1285–1285

```
1285 Вызывает this->final_check_invariant_()
```

<a id="sym-1699384"></a>

## boost::multi_index::detail::hashed_index::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1289 · function

```
index_node_type * boost::multi_index::detail::hashed_index::header() const
```

Возвращает результат this->final_header без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1289

```
1289 Возвращает this->final_header()
```

<a id="sym-1699385"></a>

## boost::multi_index::detail::hashed_index::find_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1291 · function

```
std::size_t boost::multi_index::detail::hashed_index::find_bucket(value_param_type v) const
```

AST · строки 1291–1294

```
1293 Возвращает bucket(key(v))
```

<a id="sym-1699386"></a>

## boost::multi_index::detail::hashed_index::link_info_non_unique::link_info_non_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1298 · function

```
boost::multi_index::detail::hashed_index::link_info_non_unique::link_info_non_unique(node_impl_base_pointer pos)
```

AST · строки 1298–1299

```
1298 Инициализирует — : first(pos),last(node_impl_base_pointer(0))
1299 Пустое тело функции.
```

<a id="sym-1699387"></a>

## boost::multi_index::detail::hashed_index::link_info_non_unique::operator const node_impl_base_pointer&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1301 · function

```
boost::multi_index::detail::hashed_index::link_info_non_unique::operator const node_impl_base_pointer&() const
```

Границы Ctags · строки 1301–1301

```
1301 Возвращает this->first
```

<a id="sym-1699388"></a>

## boost::multi_index::detail::hashed_index::link_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1312 · function

```
bool boost::multi_index::detail::hashed_index::link_point(value_param_type v,link_info & pos)
```

AST · строки 1312–1315

```
1314 Возвращает link_point(v,pos,Category())
```

<a id="sym-1699389"></a>

## boost::multi_index::detail::hashed_index::link_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1317 · function

```
bool boost::multi_index::detail::hashed_index::link_point(value_param_type v,node_impl_base_pointer & pos,hashed_unique_tag)
```

AST · строки 1317–1328

```
1320 Цикл — for(node_impl_pointer x=pos->prior();x!=node_impl_pointer(0); x=node_alg::after_local(x))
1322   Если (eq_(key(v),key(index_node_type::from_impl(x)->value())))
1323     Записывает в pos значение node_impl_type::base_pointer_from(x)
1324     Возвращает false
1327 Возвращает true
```

<a id="sym-1699390"></a>

## boost::multi_index::detail::hashed_index::link_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1330 · function

```
bool boost::multi_index::detail::hashed_index::link_point(value_param_type v,link_info_non_unique & pos,hashed_non_unique_tag)
```

AST · строки 1330–1342

```
1333 Цикл — for(node_impl_pointer x=pos.first->prior();x!=node_impl_pointer(0); x=node_alg::next_to_inspect(x))
1335   Если (eq_(key(v),key(index_node_type::from_impl(x)->value())))
1336     Записывает в pos.first значение node_impl_type::base_pointer_from(x)
1337     Записывает в pos.last значение node_impl_type::base_pointer_from(last_of_range(x))
1338     Возвращает true
1341 Возвращает true
```

<a id="sym-1699391"></a>

## boost::multi_index::detail::hashed_index::last_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1344 · function

```
node_impl_pointer boost::multi_index::detail::hashed_index::last_of_range(node_impl_pointer x) const
```

AST · строки 1344–1347

```
1346 Возвращает last_of_range(x,Category())
```

<a id="sym-1699392"></a>

## boost::multi_index::detail::hashed_index::last_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1349 · function

```
node_impl_pointer boost::multi_index::detail::hashed_index::last_of_range(node_impl_pointer x,hashed_unique_tag) const
```

AST · строки 1349–1352

```
1351 Возвращает x
```

<a id="sym-1699393"></a>

## boost::multi_index::detail::hashed_index::last_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1354 · function

```
node_impl_pointer boost::multi_index::detail::hashed_index::last_of_range(node_impl_pointer x,hashed_non_unique_tag) const
```

AST · строки 1354–1370

```
1357 Объявляет — node_impl_base_pointer y=x->next();
1358 Объявляет — node_impl_pointer z=y->prior();
1359 Если (z==x)
1360   Объявляет — node_impl_pointer yy=node_impl_type::pointer_from(y);
1361   Возвращает eq_( key(index_node_type::from_impl(x)->value()), key(index_node_type::from_impl(yy)->value()))?yy:x
1366 Иначе
1366   Если (z->prior()==x)
1367     Возвращает x
1368   Иначе
1369     Возвращает z
```

<a id="sym-1699394"></a>

## boost::multi_index::detail::hashed_index::end_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1372 · function

```
node_impl_pointer boost::multi_index::detail::hashed_index::end_of_range(node_impl_pointer x) const
```

AST · строки 1372–1375

```
1374 Возвращает end_of_range(x,Category())
```

<a id="sym-1699395"></a>

## boost::multi_index::detail::hashed_index::end_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1377 · function

```
node_impl_pointer boost::multi_index::detail::hashed_index::end_of_range(node_impl_pointer x,hashed_unique_tag) const
```

AST · строки 1377–1380

```
1379 Возвращает node_alg::after(last_of_range(x))
```

<a id="sym-1699396"></a>

## boost::multi_index::detail::hashed_index::end_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1382 · function

```
node_impl_pointer boost::multi_index::detail::hashed_index::end_of_range(node_impl_pointer x,hashed_non_unique_tag) const
```

AST · строки 1382–1402

```
1385 Объявляет — node_impl_base_pointer y=x->next();
1386 Объявляет — node_impl_pointer z=y->prior();
1387 Если (z==x)
1388   Объявляет — node_impl_pointer yy=node_impl_type::pointer_from(y);
1389   Если (!eq_( key(index_node_type::from_impl(x)->value()), key(index_node_type::from_impl(yy)->value())))
1391     Записывает в yy значение x
1392   Возвращает yy->next()->prior()==yy? node_impl_type::pointer_from(yy->next()): yy->next()->prior()
1396 Иначе
1396   Если (z->prior()==x)
1397     Возвращает z
1398   Иначе
1399     Возвращает z->next()->prior()==z? node_impl_type::pointer_from(z->next()): z->next()->prior()
```

<a id="sym-1699397"></a>

## boost::multi_index::detail::hashed_index::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1404 · function

```
void boost::multi_index::detail::hashed_index::link(index_node_type * x,const link_info & pos)
```

AST · строки 1404–1407

```
1406 Вызывает link(x,pos,Category())
```

<a id="sym-1699398"></a>

## boost::multi_index::detail::hashed_index::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1409 · function

```
void boost::multi_index::detail::hashed_index::link(index_node_type * x,node_impl_base_pointer pos,hashed_unique_tag)
```

AST · строки 1409–1412

```
1411 Вызывает node_alg::link(x->impl(),pos,header()->impl())
```

<a id="sym-1699399"></a>

## boost::multi_index::detail::hashed_index::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1414 · function

```
void boost::multi_index::detail::hashed_index::link(index_node_type * x,const link_info_non_unique & pos,hashed_non_unique_tag)
```

AST · строки 1414–1426

```
1417 Если (pos.last==node_impl_base_pointer(0))
1418   Вызывает node_alg::link(x->impl(),pos.first,header()->impl())
1420 Иначе
1421   Вызывает node_alg::link( x->impl(), node_impl_type::pointer_from(pos.first), node_impl_type::pointer_from(pos.last))
```

<a id="sym-1699400"></a>

## boost::multi_index::detail::hashed_index::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1428 · function

```
void boost::multi_index::detail::hashed_index::unlink(index_node_type * x)
```

AST · строки 1428–1431

```
1430 Вызывает node_alg::unlink(x->impl())
```

<a id="sym-1699401"></a>

## boost::multi_index::detail::hashed_index::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1435 · function

```
void boost::multi_index::detail::hashed_index::unlink(index_node_type * x,unlink_undo & undo)
```

AST · строки 1435–1438

```
1437 Вызывает node_alg::unlink(x->impl(),undo)
```

<a id="sym-1699402"></a>

## boost::multi_index::detail::hashed_index::calculate_max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1440 · function

```
void boost::multi_index::detail::hashed_index::calculate_max_load()
```

AST · строки 1440–1445

```
1442 Объявляет — float fml=mlf*static_cast<float>(bucket_count());
1443 Записывает в max_load значение (std::numeric_limits<size_type>::max)()
1444 Если (max_load>fml)
1444   Записывает в max_load значение static_cast<size_type>(fml)
```

<a id="sym-1699403"></a>

## boost::multi_index::detail::hashed_index::reserve_for_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1447 · function

```
void boost::multi_index::detail::hashed_index::reserve_for_insert(size_type n)
```

AST · строки 1447–1455

```
1449 Если (n>max_load)
1450   Объявляет — size_type bc =(std::numeric_limits<size_type>::max)();
1451   Объявляет — float fbc=1.0f+static_cast<float>(n)/mlf;
1452   Если (bc>fbc)
1452     Записывает в bc значение static_cast<size_type>(fbc)
1453   Вызывает unchecked_rehash(bc)
```

<a id="sym-1699404"></a>

## boost::multi_index::detail::hashed_index::unchecked_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1457 · function

```
void boost::multi_index::detail::hashed_index::unchecked_rehash(size_type n)
```

AST · строки 1457–1457

```
1457 Вызывает unchecked_rehash(n,Category())
```

<a id="sym-1699405"></a>

## boost::multi_index::detail::hashed_index::unchecked_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1459 · function

```
void boost::multi_index::detail::hashed_index::unchecked_rehash(size_type n,hashed_unique_tag)
```

AST с фрагментами · строки 1459–1509

```
1461 Объявляет — node_impl_type cpy_end_node;
1462 Объявляет — node_impl_pointer cpy_end=node_impl_pointer(&cpy_end_node), end_=header()->impl();
1464 Объявляет — bucket_array_type buckets_cpy(get_allocator(),cpy_end,n);
1466 Если (size()!=0)
1467   Объявляет — auto_space< std::size_t,allocator_type> hashes(get_allocator(),size());
1469   Объявляет — auto_space< node_impl_pointer,allocator_type> node_ptrs(get_allocator(),size());
1471   Объявляет — std::size_t i=0,size_=size();
1472   Объявляет — bool within_bucket=false;
1473   Операция — BOOST_TRY{ for(;i!=size_;++i){ node_impl_pointer x=end_->prior(); /* only this can possibly throw */ std::size_t h=hash_(key(index_node_type::from_impl(x)->value())); hashes.data()[i]=h; node_ptrs.data()[i]=x; within_bucket=!node_alg::unlink_last(end_); node_alg::link(x,buckets_cpy.at(buckets_cpy.position(h)),cpy_end); } }
1486   Вложенное определение — BOOST_CATCH(...){
1501   Операция — BOOST_CATCH_END
1504 Записывает в end_->prior() значение cpy_end->prior()!=cpy_end?cpy_end->prior():end_
1505 Записывает в end_->next() значение cpy_end->next()
1506 Записывает в end_->prior()->next()->prior() значение end_->next()->prior()->prior()=end_
1507 Вызывает buckets.swap(buckets_cpy)
1508 Вызывает calculate_max_load()
```

<a id="sym-1699406"></a>

## boost::multi_index::detail::hashed_index::unchecked_rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1511 · function

```
void boost::multi_index::detail::hashed_index::unchecked_rehash(size_type n,hashed_non_unique_tag)
```

AST с фрагментами · строки 1511–1570

```
1513 Объявляет — node_impl_type cpy_end_node;
1514 Объявляет — node_impl_pointer cpy_end=node_impl_pointer(&cpy_end_node), end_=header()->impl();
1516 Объявляет — bucket_array_type buckets_cpy(get_allocator(),cpy_end,n);
1518 Если (size()!=0)
1519   Объявляет — auto_space< std::size_t,allocator_type> hashes(get_allocator(),size());
1521   Объявляет — auto_space< node_impl_pointer,allocator_type> node_ptrs(get_allocator(),size());
1523   Объявляет — std::size_t i=0;
1524   Объявляет — bool within_bucket=false;
1525   Фрагмент с неоднозначным синтаксисом — BOOST_TRY{ for(;;++i){ node_impl_pointer x=end_->prior()
1527   Операция — ;
1528   Если (x==end_)
1528     Выходит из ближайшего цикла или switch — break;
1531   Объявляет — std::size_t h=hash_(key(index_node_type::from_impl(x)->value()));
1533   Записывает в hashes.data()[i] значение h
1534   Записывает в node_ptrs.data()[i] значение x
1535   Объявляет — std::pair<node_impl_pointer,bool> p= node_alg::unlink_last_group(end_);
1537   Вызывает node_alg::link_range( p.first,x,buckets_cpy.at(buckets_cpy.position(h)),cpy_end)
1539   Записывает в within_bucket значение !(p.second)
```

<a id="sym-1699407"></a>

## boost::multi_index::detail::hashed_index::in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1572 · function

```
bool boost::multi_index::detail::hashed_index::in_place(node_impl_pointer x,key_param_type k,std::size_t buc) const
```

AST · строки 1572–1575

```
1574 Возвращает in_place(x,k,buc,Category())
```

<a id="sym-1699408"></a>

## boost::multi_index::detail::hashed_index::in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1577 · function

```
bool boost::multi_index::detail::hashed_index::in_place(node_impl_pointer x,key_param_type k,std::size_t buc,hashed_unique_tag) const
```

AST · строки 1577–1588

```
1581 Объявляет — bool found=false;
1582 Цикл — for(node_impl_pointer y=buckets.at(buc)->prior(); y!=node_impl_pointer(0);y=node_alg::after_local(y))
1584   Если (y==x)
1584     Записывает в found значение true
1585   Иначе
1585     Если (eq_(k,key(index_node_type::from_impl(y)->value())))
1585       Возвращает false
1587 Возвращает found
```

<a id="sym-1699409"></a>

## boost::multi_index::detail::hashed_index::in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1590 · function

```
bool boost::multi_index::detail::hashed_index::in_place(node_impl_pointer x,key_param_type k,std::size_t buc,hashed_non_unique_tag) const
```

AST · строки 1590–1645

```
1594 Объявляет — bool found=false;
1595 Объявляет — int range_size=0;
1596 Цикл — for(node_impl_pointer y=buckets.at(buc)->prior();y!=node_impl_pointer(0);)
1597   Если (node_alg::is_first_of_group(y))
1598     Если (y==x)
1600       Возвращает eq_( k, key(index_node_type::from_impl( node_impl_type::pointer_from(y->next()))->value()))
1605     Иначе
1606       Объявляет — node_impl_pointer z= node_alg::after_local(y->next()->prior());
1608       Если (eq_(k,key(index_node_type::from_impl(y)->value())))
1609         Если (found)
1609           Возвращает false
1610         Тело цикла — do
1611           Если (y==x)
1611             Возвращает true
1612           Записывает в y значение node_alg::after_local(y)
1610         Условие продолжения — (y!=z)
1614         Возвращает false
1616       Иначе
1617         Если (range_size==1&&!found)
1617           Возвращает false
1618         Если (range_size==2)
1618           Возвращает found
1619         Записывает в range_size значение 0
1620         Записывает в y значение z
1624   Иначе
1625     Если (y==x)
1626       Если (range_size==1)
1626         Возвращает true
1627       Записывает в range_size значение 1
1628       Записывает в found значение true
1630     Иначе
1630       Если (eq_(k,key(index_node_type::from_impl(y)->value())))
1631         Если (range_size==0&&found)
1631           Возвращает false
1632         Если (range_size==1&&!found)
1632           Возвращает false
1633         Если (range_size==2)
1633           Возвращает false
1634         Операция — ++range_size
1636       Иначе
1637         Если (range_size==1&&!found)
1637           Возвращает false
1638         Если (range_size==2)
1638           Возвращает found
1639         Записывает в range_size значение 0
1641     Записывает в y значение node_alg::after_local(y)
1644 Возвращает found
```

<a id="sym-1699410"></a>

## boost::multi_index::detail::hashed_index::detach_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1648 · function

```
void boost::multi_index::detail::hashed_index::detach_iterators(index_node_type * x)
```

AST · строки 1648–1652

```
1650 Объявляет — iterator it=make_iterator(x);
1651 Вызывает safe_mode::detach_equivalent_iterators(it)
```

<a id="sym-1699411"></a>

## boost::multi_index::detail::hashed_index::transfer_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1655 · function

```
void boost::multi_index::detail::hashed_index::transfer_iterators(Dst & dst,index_node_type * x)
```

AST · строки 1655–1659

```
1657 Объявляет — iterator it=make_iterator(x);
1658 Вызывает safe_mode::transfer_equivalent_iterators(dst,it)
```

<a id="sym-1699412"></a>

## boost::multi_index::detail::hashed_index::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1663 · function

```
std::pair<iterator,bool> boost::multi_index::detail::hashed_index::emplace_impl(BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1663–1669

```
1665 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
1666 Объявляет — std::pair<final_node_type*,bool>p= this->final_emplace_(BOOST_MULTI_INDEX_FORWARD_PARAM_PACK);
1668 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699413"></a>

## boost::multi_index::detail::hashed_index::emplace_hint_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1672 · function

```
iterator boost::multi_index::detail::hashed_index::emplace_hint_impl(iterator position,BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1672–1683

```
1675 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
1676 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
1677 Операция — BOOST_MULTI_INDEX_HASHED_INDEX_CHECK_INVARIANT
1678 Объявляет — std::pair<final_node_type*,bool>p= this->final_emplace_hint_( static_cast<final_node_type*>(position.get_node()), BOOST_MULTI_INDEX_FORWARD_PARAM_PACK);
1682 Возвращает make_iterator(p.first)
```

<a id="sym-1699414"></a>

## boost::multi_index::detail::hashed_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1688 · function

```
iterator boost::multi_index::detail::hashed_index::find(const key_type & k,const CompatibleHash & hash,const CompatiblePred & eq,mpl::true_) const
```

AST · строки 1688–1693

```
1692 Возвращает find(k,hash,eq,mpl::false_())
```

<a id="sym-1699415"></a>

## boost::multi_index::detail::hashed_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1698 · function

```
iterator boost::multi_index::detail::hashed_index::find(const CompatibleKey & k,const CompatibleHash & hash,const CompatiblePred & eq,mpl::false_) const
```

AST · строки 1698–1710

```
1702 Объявляет — std::size_t buc=buckets.position(hash(k));
1703 Цикл — for(node_impl_pointer x=buckets.at(buc)->prior(); x!=node_impl_pointer(0);x=node_alg::next_to_inspect(x))
1705   Если (eq(k,key(index_node_type::from_impl(x)->value())))
1706     Возвращает make_iterator(index_node_type::from_impl(x))
1709 Возвращает end()
```

<a id="sym-1699416"></a>

## boost::multi_index::detail::hashed_index::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1715 · function

```
size_type boost::multi_index::detail::hashed_index::count(const key_type & k,const CompatibleHash & hash,const CompatiblePred & eq,mpl::true_) const
```

AST · строки 1715–1720

```
1719 Возвращает count(k,hash,eq,mpl::false_())
```

<a id="sym-1699417"></a>

## boost::multi_index::detail::hashed_index::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1725 · function

```
size_type boost::multi_index::detail::hashed_index::count(const CompatibleKey & k,const CompatibleHash & hash,const CompatiblePred & eq,mpl::false_) const
```

AST · строки 1725–1743

```
1729 Объявляет — std::size_t buc=buckets.position(hash(k));
1730 Цикл — for(node_impl_pointer x=buckets.at(buc)->prior(); x!=node_impl_pointer(0);x=node_alg::next_to_inspect(x))
1732   Если (eq(k,key(index_node_type::from_impl(x)->value())))
1733     Объявляет — size_type res=0;
1734     Объявляет — node_impl_pointer y=end_of_range(x);
1735     Тело цикла — do
1736       Операция — ++res
1737       Записывает в x значение node_alg::after(x)
1735     Условие продолжения — (x!=y)
1739     Возвращает res
1742 Возвращает 0
```

<a id="sym-1699418"></a>

## boost::multi_index::detail::hashed_index::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1748 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::hashed_index::equal_range(const key_type & k,const CompatibleHash & hash,const CompatiblePred & eq,mpl::true_) const
```

AST · строки 1748–1753

```
1752 Возвращает equal_range(k,hash,eq,mpl::false_())
```

<a id="sym-1699419"></a>

## boost::multi_index::detail::hashed_index::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1758 · function

```
std::pair<iterator,iterator> boost::multi_index::detail::hashed_index::equal_range(const CompatibleKey & k,const CompatibleHash & hash,const CompatiblePred & eq,mpl::false_) const
```

AST · строки 1758–1772

```
1762 Объявляет — std::size_t buc=buckets.position(hash(k));
1763 Цикл — for(node_impl_pointer x=buckets.at(buc)->prior(); x!=node_impl_pointer(0);x=node_alg::next_to_inspect(x))
1765   Если (eq(k,key(index_node_type::from_impl(x)->value())))
1766     Возвращает std::pair<iterator,iterator>( make_iterator(index_node_type::from_impl(x)), make_iterator(index_node_type::from_impl(end_of_range(x))))
1771 Возвращает std::pair<iterator,iterator>(end(),end())
```

<a id="sym-1699420"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1801 · function

```
bool boost::multi_index::detail::operator ==(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & y)
```

Возвращает результат x.equals с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1801–1806

```
1805 Возвращает x.equals(y)
```

<a id="sym-1699421"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1812 · function

```
bool boost::multi_index::detail::operator !=(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & y)
```

AST · строки 1812–1817

```
1816 Возвращает !(x==y)
```

<a id="sym-1699422"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index.hpp, строка 1825 · function

```
void boost::multi_index::detail::swap(hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1825–1830

```
1829 Вызывает x.swap(y)
```

<a id="sym-1699423"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index_fwd.hpp, строка 34 · prototype

```
bool boost::multi_index::detail::operator ==(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699420)

<a id="sym-1699424"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index_fwd.hpp, строка 42 · prototype

```
bool boost::multi_index::detail::operator !=(const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,const hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699421)

<a id="sym-1699425"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/hashed_index_fwd.hpp, строка 50 · prototype

```
void boost::multi_index::detail::swap(hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & x,hashed_index<KeyFromValue,Hash,Pred,SuperMeta,TagList,Category> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699422)

<a id="sym-1699426"></a>

## boost::multi_index::detail::const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 59 · function

```
disable_if<is_convertible<const ChainedPtr &,Type &>,Type &>::type boost::multi_index::detail::const_identity_base::operator ()(const ChainedPtr & x) const
```

AST · строки 59–62

```
61 Возвращает operator()(*x)
```

<a id="sym-1699427"></a>

## boost::multi_index::detail::const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 64 · function

```
Type & boost::multi_index::detail::const_identity_base::operator ()(Type & x) const
```

Границы Ctags · строки 64–67

```
66 Возвращает x
```

<a id="sym-1699428"></a>

## boost::multi_index::detail::const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 69 · function

```
Type & boost::multi_index::detail::const_identity_base::operator ()(const reference_wrapper<Type> & x) const
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–72

```
71 Возвращает x.get()
```

<a id="sym-1699429"></a>

## boost::multi_index::detail::const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 74 · function

```
Type & boost::multi_index::detail::const_identity_base::operator ()(const reference_wrapper<typename remove_const<Type>::type> & x,int=0) const
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–85

```
84 Возвращает x.get()
```

<a id="sym-1699430"></a>

## boost::multi_index::detail::non_const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 104 · function

```
disable_if<is_convertible<const ChainedPtr &,const Type &>,Type &>::type boost::multi_index::detail::non_const_identity_base::operator ()(const ChainedPtr & x) const
```

AST · строки 104–107

```
106 Возвращает operator()(*x)
```

<a id="sym-1699431"></a>

## boost::multi_index::detail::non_const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 109 · function

```
const Type & boost::multi_index::detail::non_const_identity_base::operator ()(const Type & x) const
```

Границы Ctags · строки 109–112

```
111 Возвращает x
```

<a id="sym-1699432"></a>

## boost::multi_index::detail::non_const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 114 · function

```
Type & boost::multi_index::detail::non_const_identity_base::operator ()(Type & x) const
```

Границы Ctags · строки 114–117

```
116 Возвращает x
```

<a id="sym-1699433"></a>

## boost::multi_index::detail::non_const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 119 · function

```
const Type & boost::multi_index::detail::non_const_identity_base::operator ()(const reference_wrapper<const Type> & x) const
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–122

```
121 Возвращает x.get()
```

<a id="sym-1699434"></a>

## boost::multi_index::detail::non_const_identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/identity.hpp, строка 124 · function

```
Type & boost::multi_index::detail::non_const_identity_base::operator ()(const reference_wrapper<Type> & x) const
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает x.get()
```

<a id="sym-1699435"></a>

## boost::multi_index::detail::const_mem_fun_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 69 · function

```
disable_if<is_convertible<const ChainedPtr &,const Class &>,Type>::type boost::multi_index::detail::const_mem_fun_impl::operator ()(const ChainedPtr & x) const
```

AST · строки 69–72

```
71 Возвращает operator()(*x)
```

<a id="sym-1699436"></a>

## boost::multi_index::detail::const_mem_fun_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 74 · function

```
Type boost::multi_index::detail::const_mem_fun_impl::operator ()(const Class & x) const
```

AST · строки 74–77

```
76 Возвращает (x.*PtrToMemberFunction)()
```

<a id="sym-1699437"></a>

## boost::multi_index::detail::const_mem_fun_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 79 · function

```
Type boost::multi_index::detail::const_mem_fun_impl::operator ()(const reference_wrapper<const Class> & x) const
```

AST · строки 79–82

```
81 Возвращает operator()(x.get())
```

<a id="sym-1699438"></a>

## boost::multi_index::detail::const_mem_fun_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 84 · function

```
Type boost::multi_index::detail::const_mem_fun_impl::operator ()(const reference_wrapper<Class> & x) const
```

AST · строки 84–87

```
86 Возвращает operator()(x.get())
```

<a id="sym-1699439"></a>

## boost::multi_index::detail::mem_fun_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 107 · function

```
disable_if<is_convertible<ChainedPtr &,Class &>,Type>::type boost::multi_index::detail::mem_fun_impl::operator ()(const ChainedPtr & x) const
```

AST · строки 107–110

```
109 Возвращает operator()(*x)
```

<a id="sym-1699440"></a>

## boost::multi_index::detail::mem_fun_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 112 · function

```
Type boost::multi_index::detail::mem_fun_impl::operator ()(Class & x) const
```

AST · строки 112–115

```
114 Возвращает (x.*PtrToMemberFunction)()
```

<a id="sym-1699441"></a>

## boost::multi_index::detail::mem_fun_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 117 · function

```
Type boost::multi_index::detail::mem_fun_impl::operator ()(const reference_wrapper<Class> & x) const
```

AST · строки 117–120

```
119 Возвращает operator()(x.get())
```

<a id="sym-1699442"></a>

## boost::multi_index::const_mem_fun_explicit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 209 · function

```
disable_if<is_convertible<const ChainedPtr &,const Class &>,Type>::type boost::multi_index::const_mem_fun_explicit::operator ()(const ChainedPtr & x) const
```

AST · строки 209–212

```
211 Возвращает operator()(*x)
```

<a id="sym-1699443"></a>

## boost::multi_index::const_mem_fun_explicit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 214 · function

```
Type boost::multi_index::const_mem_fun_explicit::operator ()(const Class & x) const
```

AST · строки 214–217

```
216 Возвращает (x.*PtrToMemberFunction)()
```

<a id="sym-1699444"></a>

## boost::multi_index::const_mem_fun_explicit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 219 · function

```
Type boost::multi_index::const_mem_fun_explicit::operator ()(const reference_wrapper<const Class> & x) const
```

AST · строки 219–222

```
221 Возвращает operator()(x.get())
```

<a id="sym-1699445"></a>

## boost::multi_index::const_mem_fun_explicit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 224 · function

```
Type boost::multi_index::const_mem_fun_explicit::operator ()(const reference_wrapper<Class> & x) const
```

AST · строки 224–227

```
226 Возвращает operator()(x.get())
```

<a id="sym-1699446"></a>

## boost::multi_index::mem_fun_explicit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 247 · function

```
disable_if<is_convertible<ChainedPtr &,Class &>,Type>::type boost::multi_index::mem_fun_explicit::operator ()(const ChainedPtr & x) const
```

AST · строки 247–250

```
249 Возвращает operator()(*x)
```

<a id="sym-1699447"></a>

## boost::multi_index::mem_fun_explicit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 252 · function

```
Type boost::multi_index::mem_fun_explicit::operator ()(Class & x) const
```

AST · строки 252–255

```
254 Возвращает (x.*PtrToMemberFunction)()
```

<a id="sym-1699448"></a>

## boost::multi_index::mem_fun_explicit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/mem_fun.hpp, строка 257 · function

```
Type boost::multi_index::mem_fun_explicit::operator ()(const reference_wrapper<Class> & x) const
```

AST · строки 257–260

```
259 Возвращает operator()(x.get())
```

<a id="sym-1699449"></a>

## boost::multi_index::detail::const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 58 · function

```
disable_if<is_convertible<const ChainedPtr &,const Class &>,Type &>::type boost::multi_index::detail::const_member_base::operator ()(const ChainedPtr & x) const
```

AST · строки 58–61

```
60 Возвращает operator()(*x)
```

<a id="sym-1699450"></a>

## boost::multi_index::detail::const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 63 · function

```
Type & boost::multi_index::detail::const_member_base::operator ()(const Class & x) const
```

Границы Ctags · строки 63–66

```
65 Возвращает x.*PtrToMember
```

<a id="sym-1699451"></a>

## boost::multi_index::detail::const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 68 · function

```
Type & boost::multi_index::detail::const_member_base::operator ()(const reference_wrapper<const Class> & x) const
```

Границы Ctags · строки 68–71

```
70 Возвращает operator()(x.get())
```

<a id="sym-1699452"></a>

## boost::multi_index::detail::const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 73 · function

```
Type & boost::multi_index::detail::const_member_base::operator ()(const reference_wrapper<Class> & x) const
```

Границы Ctags · строки 73–76

```
75 Возвращает operator()(x.get())
```

<a id="sym-1699453"></a>

## boost::multi_index::detail::non_const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 93 · function

```
disable_if<is_convertible<const ChainedPtr &,const Class &>,Type &>::type boost::multi_index::detail::non_const_member_base::operator ()(const ChainedPtr & x) const
```

AST · строки 93–96

```
95 Возвращает operator()(*x)
```

<a id="sym-1699454"></a>

## boost::multi_index::detail::non_const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 98 · function

```
const Type & boost::multi_index::detail::non_const_member_base::operator ()(const Class & x) const
```

Границы Ctags · строки 98–101

```
100 Возвращает x.*PtrToMember
```

<a id="sym-1699455"></a>

## boost::multi_index::detail::non_const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 103 · function

```
Type & boost::multi_index::detail::non_const_member_base::operator ()(Class & x) const
```

Границы Ctags · строки 103–106

```
105 Возвращает x.*PtrToMember
```

<a id="sym-1699456"></a>

## boost::multi_index::detail::non_const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 108 · function

```
const Type & boost::multi_index::detail::non_const_member_base::operator ()(const reference_wrapper<const Class> & x) const
```

Границы Ctags · строки 108–111

```
110 Возвращает operator()(x.get())
```

<a id="sym-1699457"></a>

## boost::multi_index::detail::non_const_member_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 113 · function

```
Type & boost::multi_index::detail::non_const_member_base::operator ()(const reference_wrapper<Class> & x) const
```

Границы Ctags · строки 113–116

```
115 Возвращает operator()(x.get())
```

<a id="sym-1699458"></a>

## boost::multi_index::detail::const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 164 · function

```
disable_if<is_convertible<const ChainedPtr &,const Class &>,Type &>::type boost::multi_index::detail::const_member_offset_base::operator ()(const ChainedPtr & x) const
```

AST · строки 164–167

```
166 Возвращает operator()(*x)
```

<a id="sym-1699459"></a>

## boost::multi_index::detail::const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 169 · function

```
Type & boost::multi_index::detail::const_member_offset_base::operator ()(const Class & x) const
```

Границы Ctags · строки 169–175

```
171 Возвращает *static_cast<const Type*>( static_cast<const void*>( static_cast<const char*>( static_cast<const void *>(&x))+OffsetOfMember))
```

<a id="sym-1699460"></a>

## boost::multi_index::detail::const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 177 · function

```
Type & boost::multi_index::detail::const_member_offset_base::operator ()(const reference_wrapper<const Class> & x) const
```

Границы Ctags · строки 177–180

```
179 Возвращает operator()(x.get())
```

<a id="sym-1699461"></a>

## boost::multi_index::detail::const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 182 · function

```
Type & boost::multi_index::detail::const_member_offset_base::operator ()(const reference_wrapper<Class> & x) const
```

Границы Ctags · строки 182–185

```
184 Возвращает operator()(x.get())
```

<a id="sym-1699462"></a>

## boost::multi_index::detail::non_const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 202 · function

```
disable_if<is_convertible<const ChainedPtr &,const Class &>,Type &>::type boost::multi_index::detail::non_const_member_offset_base::operator ()(const ChainedPtr & x) const
```

AST · строки 202–205

```
204 Возвращает operator()(*x)
```

<a id="sym-1699463"></a>

## boost::multi_index::detail::non_const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 207 · function

```
const Type & boost::multi_index::detail::non_const_member_offset_base::operator ()(const Class & x) const
```

Границы Ctags · строки 207–213

```
209 Возвращает *static_cast<const Type*>( static_cast<const void*>( static_cast<const char*>( static_cast<const void *>(&x))+OffsetOfMember))
```

<a id="sym-1699464"></a>

## boost::multi_index::detail::non_const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 215 · function

```
Type & boost::multi_index::detail::non_const_member_offset_base::operator ()(Class & x) const
```

Границы Ctags · строки 215–220

```
217 Возвращает *static_cast<Type*>( static_cast<void*>( static_cast<char*>(static_cast<void *>(&x))+OffsetOfMember))
```

<a id="sym-1699465"></a>

## boost::multi_index::detail::non_const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 222 · function

```
const Type & boost::multi_index::detail::non_const_member_offset_base::operator ()(const reference_wrapper<const Class> & x) const
```

Границы Ctags · строки 222–225

```
224 Возвращает operator()(x.get())
```

<a id="sym-1699466"></a>

## boost::multi_index::detail::non_const_member_offset_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/member.hpp, строка 227 · function

```
Type & boost::multi_index::detail::non_const_member_offset_base::operator ()(const reference_wrapper<Class> & x) const
```

Границы Ctags · строки 227–230

```
229 Возвращает operator()(x.get())
```

<a id="sym-1699467"></a>

## boost::multi_index::detail::null_augment_policy::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ordered_index.hpp, строка 42 · function

```
void boost::multi_index::detail::null_augment_policy::add(Pointer,Pointer)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1699468"></a>

## boost::multi_index::detail::null_augment_policy::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ordered_index.hpp, строка 43 · function

```
void boost::multi_index::detail::null_augment_policy::remove(Pointer,Pointer)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1699469"></a>

## boost::multi_index::detail::null_augment_policy::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ordered_index.hpp, строка 44 · function

```
void boost::multi_index::detail::null_augment_policy::copy(Pointer,Pointer)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1699470"></a>

## boost::multi_index::detail::null_augment_policy::rotate_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ordered_index.hpp, строка 45 · function

```
void boost::multi_index::detail::null_augment_policy::rotate_left(Pointer,Pointer)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1699471"></a>

## boost::multi_index::detail::null_augment_policy::rotate_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ordered_index.hpp, строка 46 · function

```
void boost::multi_index::detail::null_augment_policy::rotate_right(Pointer,Pointer)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1699472"></a>

## boost::multi_index::detail::null_augment_policy::invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ordered_index.hpp, строка 51 · function

```
bool boost::multi_index::detail::null_augment_policy::invariant(Pointer)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1699473"></a>

## boost::multi_index::detail::random_access_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 192 · function

```
random_access_index<SuperMeta,TagList> & boost::multi_index::detail::random_access_index::operator =(const random_access_index<SuperMeta,TagList> & x)
```

Границы Ctags · строки 192–197

```
195 Записывает в this->final() значение x.final()
196 Возвращает *this
```

<a id="sym-1699474"></a>

## boost::multi_index::detail::random_access_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 200 · function

```
random_access_index<SuperMeta,TagList> & boost::multi_index::detail::random_access_index::operator =(std::initializer_list<value_type> list)
```

Границы Ctags · строки 200–205

```
203 Записывает в this->final() значение list
204 Возвращает *this
```

<a id="sym-1699475"></a>

## boost::multi_index::detail::random_access_index::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 209 · function

```
void boost::multi_index::detail::random_access_index::assign(InputIterator first,InputIterator last)
```

AST · строки 209–212

```
211 Вызывает assign_iter(first,last,mpl::not_<is_integral<InputIterator> >())
```

<a id="sym-1699476"></a>

## boost::multi_index::detail::random_access_index::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 215 · function

```
void boost::multi_index::detail::random_access_index::assign(std::initializer_list<value_type> list)
```

AST · строки 215–218

```
217 Вызывает assign(list.begin(),list.end())
```

<a id="sym-1699477"></a>

## boost::multi_index::detail::random_access_index::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 221 · function

```
void boost::multi_index::detail::random_access_index::assign(size_type n,value_param_type value)
```

AST · строки 221–226

```
223 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
224 Вызывает clear()
225 Цикл — for(size_type i=0;i<n;++i)
225   Вызывает push_back(value)
```

<a id="sym-1699478"></a>

## boost::multi_index::detail::random_access_index::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 228 · function

```
allocator_type boost::multi_index::detail::random_access_index::get_allocator() const
```

AST · строки 228–231

```
230 Возвращает this->final().get_allocator()
```

<a id="sym-1699479"></a>

## boost::multi_index::detail::random_access_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 235 · function

```
iterator boost::multi_index::detail::random_access_index::begin()
```

Границы Ctags · строки 235–236

```
236 Возвращает make_iterator(index_node_type::from_impl(*ptrs.begin()))
```

<a id="sym-1699480"></a>

## boost::multi_index::detail::random_access_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 237 · function

```
const_iterator boost::multi_index::detail::random_access_index::begin() const
```

Границы Ctags · строки 237–238

```
238 Возвращает make_iterator(index_node_type::from_impl(*ptrs.begin()))
```

<a id="sym-1699481"></a>

## boost::multi_index::detail::random_access_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 240 · function

```
iterator boost::multi_index::detail::random_access_index::end()
```

Границы Ctags · строки 240–240

```
240 Возвращает make_iterator(header())
```

<a id="sym-1699482"></a>

## boost::multi_index::detail::random_access_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 242 · function

```
const_iterator boost::multi_index::detail::random_access_index::end() const
```

AST · строки 242–242

```
242 Возвращает make_iterator(header())
```

<a id="sym-1699483"></a>

## boost::multi_index::detail::random_access_index::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 244 · function

```
reverse_iterator boost::multi_index::detail::random_access_index::rbegin()
```

Границы Ctags · строки 244–244

```
244 Возвращает boost::make_reverse_iterator(end())
```

<a id="sym-1699484"></a>

## boost::multi_index::detail::random_access_index::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 246 · function

```
const_reverse_iterator boost::multi_index::detail::random_access_index::rbegin() const
```

AST · строки 246–246

```
246 Возвращает boost::make_reverse_iterator(end())
```

<a id="sym-1699485"></a>

## boost::multi_index::detail::random_access_index::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 248 · function

```
reverse_iterator boost::multi_index::detail::random_access_index::rend()
```

Границы Ctags · строки 248–248

```
248 Возвращает boost::make_reverse_iterator(begin())
```

<a id="sym-1699486"></a>

## boost::multi_index::detail::random_access_index::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 250 · function

```
const_reverse_iterator boost::multi_index::detail::random_access_index::rend() const
```

AST · строки 250–250

```
250 Возвращает boost::make_reverse_iterator(begin())
```

<a id="sym-1699487"></a>

## boost::multi_index::detail::random_access_index::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 252 · function

```
const_iterator boost::multi_index::detail::random_access_index::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает begin()
```

<a id="sym-1699488"></a>

## boost::multi_index::detail::random_access_index::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 254 · function

```
const_iterator boost::multi_index::detail::random_access_index::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает end()
```

<a id="sym-1699489"></a>

## boost::multi_index::detail::random_access_index::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 256 · function

```
const_reverse_iterator boost::multi_index::detail::random_access_index::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает rbegin()
```

<a id="sym-1699490"></a>

## boost::multi_index::detail::random_access_index::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 258 · function

```
const_reverse_iterator boost::multi_index::detail::random_access_index::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает rend()
```

<a id="sym-1699491"></a>

## boost::multi_index::detail::random_access_index::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 260 · function

```
iterator boost::multi_index::detail::random_access_index::iterator_to(const value_type & x)
```

AST · строки 260–264

```
262 Возвращает make_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1699492"></a>

## boost::multi_index::detail::random_access_index::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 266 · function

```
const_iterator boost::multi_index::detail::random_access_index::iterator_to(const value_type & x) const
```

AST · строки 266–270

```
268 Возвращает make_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1699493"></a>

## boost::multi_index::detail::random_access_index::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 274 · function

```
bool boost::multi_index::detail::random_access_index::empty() const
```

Возвращает результат this->final_empty_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 274–274

```
274 Возвращает this->final_empty_()
```

<a id="sym-1699494"></a>

## boost::multi_index::detail::random_access_index::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 275 · function

```
size_type boost::multi_index::detail::random_access_index::size() const
```

Возвращает результат this->final_size_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–275

```
275 Возвращает this->final_size_()
```

<a id="sym-1699495"></a>

## boost::multi_index::detail::random_access_index::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 276 · function

```
size_type boost::multi_index::detail::random_access_index::max_size() const
```

Возвращает результат this->final_max_size_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает this->final_max_size_()
```

<a id="sym-1699496"></a>

## boost::multi_index::detail::random_access_index::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 277 · function

```
size_type boost::multi_index::detail::random_access_index::capacity() const
```

Возвращает результат ptrs.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает ptrs.capacity()
```

<a id="sym-1699497"></a>

## boost::multi_index::detail::random_access_index::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 279 · function

```
void boost::multi_index::detail::random_access_index::reserve(size_type n)
```

AST · строки 279–283

```
281 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
282 Вызывает ptrs.reserve(n)
```

<a id="sym-1699498"></a>

## boost::multi_index::detail::random_access_index::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 285 · function

```
void boost::multi_index::detail::random_access_index::shrink_to_fit()
```

AST · строки 285–289

```
287 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
288 Вызывает ptrs.shrink_to_fit()
```

<a id="sym-1699499"></a>

## boost::multi_index::detail::random_access_index::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 291 · function

```
void boost::multi_index::detail::random_access_index::resize(size_type n)
```

AST · строки 291–298

```
293 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
294 Если (n>size())
295   Цикл — for(size_type m=n-size();m--;)
296     Вызывает this->final_emplace_(BOOST_MULTI_INDEX_NULL_PARAM_PACK)
297 Иначе
297   Если (n<size())
297     Вызывает erase(begin()+n,end())
```

<a id="sym-1699500"></a>

## boost::multi_index::detail::random_access_index::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 300 · function

```
void boost::multi_index::detail::random_access_index::resize(size_type n,value_param_type x)
```

AST · строки 300–305

```
302 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
303 Если (n>size())
303   Цикл — for(size_type m=n-size();m--;)
303     Вызывает this->final_insert_(x)
304 Иначе
304   Если (n<size())
304     Вызывает erase(begin()+n,end())
```

<a id="sym-1699501"></a>

## boost::multi_index::detail::random_access_index::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 311 · function

```
const_reference boost::multi_index::detail::random_access_index::operator [](size_type n) const
```

AST · строки 311–315

```
313 Вызывает BOOST_MULTI_INDEX_SAFE_MODE_ASSERT(n<size(),safe_mode::out_of_bounds)
314 Возвращает index_node_type::from_impl(*ptrs.at(n))->value()
```

<a id="sym-1699502"></a>

## boost::multi_index::detail::random_access_index::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 317 · function

```
const_reference boost::multi_index::detail::random_access_index::at(size_type n) const
```

AST · строки 317–321

```
319 Если (n>=size())
319   Вызывает throw_exception(std::out_of_range("random access index"))
320 Возвращает index_node_type::from_impl(*ptrs.at(n))->value()
```

<a id="sym-1699503"></a>

## boost::multi_index::detail::random_access_index::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 323 · function

```
const_reference boost::multi_index::detail::random_access_index::front() const
```

AST · строки 323–323

```
323 Возвращает operator[](0)
```

<a id="sym-1699504"></a>

## boost::multi_index::detail::random_access_index::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 324 · function

```
const_reference boost::multi_index::detail::random_access_index::back() const
```

AST · строки 324–324

```
324 Возвращает operator[](size()-1)
```

<a id="sym-1699505"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 328 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL(pair_return_type,emplace_front,emplace_front_impl)
```

Границы Ctags · строки 328–332

```
332 Возвращает insert(begin(),x)
```

<a id="sym-1699506"></a>

## boost::multi_index::detail::random_access_index::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 333 · function

```
std::pair<iterator,bool> boost::multi_index::detail::random_access_index::push_front(BOOST_RV_REF (value_type)x)
```

AST · строки 333–334

```
334 Возвращает insert(begin(),boost::move(x))
```

<a id="sym-1699507"></a>

## boost::multi_index::detail::random_access_index::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 335 · function

```
void boost::multi_index::detail::random_access_index::pop_front()
```

AST · строки 335–335

```
335 Вызывает erase(begin())
```

<a id="sym-1699508"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 337 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL(pair_return_type,emplace_back,emplace_back_impl)
```

Границы Ctags · строки 337–341

```
341 Возвращает insert(end(),x)
```

<a id="sym-1699509"></a>

## boost::multi_index::detail::random_access_index::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 342 · function

```
std::pair<iterator,bool> boost::multi_index::detail::random_access_index::push_back(BOOST_RV_REF (value_type)x)
```

AST · строки 342–343

```
343 Возвращает insert(end(),boost::move(x))
```

<a id="sym-1699510"></a>

## boost::multi_index::detail::random_access_index::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 344 · function

```
void boost::multi_index::detail::random_access_index::pop_back()
```

AST · строки 344–344

```
344 Вызывает erase(--end())
```

<a id="sym-1699511"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL_EXTRA_ARG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 346 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL_EXTRA_ARG(pair_return_type,emplace,emplace_impl,iterator,position)
```

Границы Ctags · строки 346–359

```
351 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
352 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
353 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
354 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_(x);
355 Если (p.second&&position.get_node()!=header())
356   Вызывает relocate(position.get_node(),p.first)
358 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699512"></a>

## boost::multi_index::detail::random_access_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 361 · function

```
std::pair<iterator,bool> boost::multi_index::detail::random_access_index::insert(iterator position,BOOST_RV_REF (value_type)x)
```

AST · строки 361–371

```
363 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
364 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
365 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
366 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_rv_(x);
367 Если (p.second&&position.get_node()!=header())
368   Вызывает relocate(position.get_node(),p.first)
370 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699513"></a>

## boost::multi_index::detail::random_access_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 373 · function

```
void boost::multi_index::detail::random_access_index::insert(iterator position,size_type n,value_param_type x)
```

AST с фрагментами · строки 373–390

```
375 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
376 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
377 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
378 Объявляет — size_type s=0;
379 Операция — BOOST_TRY{ while(n--){ if(push_back(x).second)++s; } }
384 Вложенное определение — BOOST_CATCH(...){
388 Объявляет — BOOST_CATCH_END relocate(position,end()-s,end());
```

<a id="sym-1699514"></a>

## boost::multi_index::detail::random_access_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 393 · function

```
void boost::multi_index::detail::random_access_index::insert(iterator position,InputIterator first,InputIterator last)
```

AST · строки 393–396

```
395 Вызывает insert_iter(position,first,last,mpl::not_<is_integral<InputIterator> >())
```

<a id="sym-1699515"></a>

## boost::multi_index::detail::random_access_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 399 · function

```
void boost::multi_index::detail::random_access_index::insert(iterator position,std::initializer_list<value_type> list)
```

AST · строки 399–402

```
401 Вызывает insert(position,list.begin(),list.end())
```

<a id="sym-1699516"></a>

## boost::multi_index::detail::random_access_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 405 · function

```
insert_return_type boost::multi_index::detail::random_access_index::insert(const_iterator position,BOOST_RV_REF (node_type)nh)
```

AST · строки 405–416

```
407 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
408 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
409 Если (nh)
409   Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,nh)
410 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
411 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_nh_(nh);
412 Если (p.second&&position.get_node()!=header())
413   Вызывает relocate(position.get_node(),p.first)
415 Возвращает insert_return_type(make_iterator(p.first),p.second,boost::move(nh))
```

<a id="sym-1699517"></a>

## boost::multi_index::detail::random_access_index::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 418 · function

```
node_type boost::multi_index::detail::random_access_index::extract(const_iterator position)
```

AST · строки 418–426

```
420 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
421 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
422 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
423 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
424 Возвращает this->final_extract_( static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699518"></a>

## boost::multi_index::detail::random_access_index::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 428 · function

```
iterator boost::multi_index::detail::random_access_index::erase(iterator position)
```

AST · строки 428–436

```
430 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
431 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
432 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
433 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
434 Вызывает this->final_erase_(static_cast<final_node_type*>(position++.get_node()))
435 Возвращает position
```

<a id="sym-1699519"></a>

## boost::multi_index::detail::random_access_index::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 438 · function

```
iterator boost::multi_index::detail::random_access_index::erase(iterator first,iterator last)
```

AST · строки 438–450

```
440 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
441 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
442 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,*this)
443 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,*this)
444 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
445 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
446 Объявляет — difference_type n=static_cast<difference_type>(last-first);
447 Вызывает relocate(end(),first,last)
448 Цикл с условием — while(n--)
448   Вызывает pop_back()
449 Возвращает last
```

<a id="sym-1699520"></a>

## boost::multi_index::detail::random_access_index::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 452 · function

```
bool boost::multi_index::detail::random_access_index::replace(iterator position,const value_type & x)
```

AST · строки 452–460

```
454 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
455 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
456 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
457 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
458 Возвращает this->final_replace_( x,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699521"></a>

## boost::multi_index::detail::random_access_index::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 462 · function

```
bool boost::multi_index::detail::random_access_index::replace(iterator position,BOOST_RV_REF (value_type)x)
```

AST · строки 462–470

```
464 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
465 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
466 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
467 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
468 Возвращает this->final_replace_rv_( x,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699522"></a>

## boost::multi_index::detail::random_access_index::modify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 473 · function

```
bool boost::multi_index::detail::random_access_index::modify(iterator position,Modifier mod)
```

AST · строки 473–491

```
475 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
476 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
477 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
478 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
480 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
486   Вызывает position.detach()
489 Возвращает this->final_modify_( mod,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699523"></a>

## boost::multi_index::detail::random_access_index::modify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 494 · function

```
bool boost::multi_index::detail::random_access_index::modify(iterator position,Modifier mod,Rollback back_)
```

AST · строки 494–512

```
496 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
497 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
498 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
499 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
501 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
507   Вызывает position.detach()
510 Возвращает this->final_modify_( mod,back_,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699524"></a>

## boost::multi_index::detail::random_access_index::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 514 · function

```
void boost::multi_index::detail::random_access_index::swap(random_access_index<SuperMeta,TagList> & x)
```

AST · строки 514–519

```
516 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
517 Вызывает BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT_OF(x)
518 Вызывает this->final_swap_(x.final())
```

<a id="sym-1699525"></a>

## boost::multi_index::detail::random_access_index::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 521 · function

```
void boost::multi_index::detail::random_access_index::clear()
```

Границы Ctags · строки 521–525

```
523 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
524 Вызывает this->final_clear_()
```

<a id="sym-1699526"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 530 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(random_access_index,Index,void)
```

Границы Ctags · строки 530–545

```
533 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
534 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
535 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
536 Если (x.end().get_node()==this->header())
537   Вызывает BOOST_MULTI_INDEX_SAFE_MODE_ASSERT( position==end(),safe_mode::inside_range)
540 Иначе
541   Вызывает external_splice( position,x,x.begin(),x.end(), boost::is_copy_constructible<value_type>())
```

<a id="sym-1699527"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 548 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(random_access_index,Index,void)
```

Границы Ctags · строки 548–552

```
551 Вызывает splice(position,static_cast<Index&>(x))
```

<a id="sym-1699528"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 555 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(random_access_index,Index,pair_return_type)
```

Границы Ctags · строки 555–578

```
560 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
561 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
562 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(i)
563 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(i)
564 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(i,x)
565 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
566 Если (x.end().get_node()==this->header())
567   Объявляет — index_node_type* pn=position.get_node();
568   Объявляет — index_node_type* in=static_cast<index_node_type*>(i.get_node());
569   Если (pn!=in)
569     Вызывает relocate(pn,in)
570   Возвращает std::pair<iterator,bool>(make_iterator(in),true)
572 Иначе
573   Объявляет — std::pair<final_node_type*,bool> p= external_splice( position,x,i,boost::is_copy_constructible<value_type>());
576   Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699529"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 581 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(random_access_index,Index,pair_return_type)
```

Границы Ctags · строки 581–588

```
587 Возвращает splice(position,static_cast<Index&>(x),i)
```

<a id="sym-1699530"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 591 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(random_access_index,Index,void)
```

Границы Ctags · строки 591–613

```
597 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
598 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
599 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
600 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
601 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,x)
602 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,x)
603 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
604 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
605 Если (x.end().get_node()==this->header())
606   Вызывает BOOST_MULTI_INDEX_CHECK_OUTSIDE_RANGE(position,first,last)
607   Вызывает internal_splice(position,first,last)
609 Иначе
610   Вызывает external_splice( position,x,first,last,boost::is_copy_constructible<value_type>())
```

<a id="sym-1699531"></a>

## boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 616 · function

```
boost::multi_index::detail::random_access_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(random_access_index,Index,void)
```

Границы Ctags · строки 616–623

```
622 Вызывает splice(position,static_cast<Index&>(x),first,last)
```

<a id="sym-1699532"></a>

## boost::multi_index::detail::random_access_index::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 625 · function

```
void boost::multi_index::detail::random_access_index::remove(value_param_type value)
```

AST · строки 625–635

```
627 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
628 Объявляет — difference_type n= end()-make_iterator( random_access_index_remove<index_node_type>( ptrs, ::boost::bind<bool>( std::equal_to<value_type>(),::boost::arg<1>(),value)));
634 Цикл с условием — while(n--)
634   Вызывает pop_back()
```

<a id="sym-1699533"></a>

## boost::multi_index::detail::random_access_index::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 638 · function

```
void boost::multi_index::detail::random_access_index::remove_if(Predicate pred)
```

AST · строки 638–645

```
640 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
641 Объявляет — difference_type n= end()-make_iterator( random_access_index_remove<index_node_type>(ptrs,pred));
644 Цикл с условием — while(n--)
644   Вызывает pop_back()
```

<a id="sym-1699534"></a>

## boost::multi_index::detail::random_access_index::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 647 · function

```
void boost::multi_index::detail::random_access_index::unique()
```

AST · строки 647–655

```
649 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
650 Объявляет — difference_type n= end()-make_iterator( random_access_index_unique<index_node_type>( ptrs,std::equal_to<value_type>()));
654 Цикл с условием — while(n--)
654   Вызывает pop_back()
```

<a id="sym-1699535"></a>

## boost::multi_index::detail::random_access_index::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 658 · function

```
void boost::multi_index::detail::random_access_index::unique(BinaryPredicate binary_pred)
```

AST · строки 658–665

```
660 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
661 Объявляет — difference_type n= end()-make_iterator( random_access_index_unique<index_node_type>(ptrs,binary_pred));
664 Цикл с условием — while(n--)
664   Вызывает pop_back()
```

<a id="sym-1699536"></a>

## boost::multi_index::detail::random_access_index::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 667 · function

```
void boost::multi_index::detail::random_access_index::merge(random_access_index<SuperMeta,TagList> & x)
```

AST · строки 667–676

```
669 Если (this!=&x)
670   Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
671   Объявляет — size_type s=size();
672   Вызывает splice(end(),x)
673   Вызывает random_access_index_inplace_merge<index_node_type>( get_allocator(),ptrs,ptrs.at(s),std::less<value_type>())
```

<a id="sym-1699537"></a>

## boost::multi_index::detail::random_access_index::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 679 · function

```
void boost::multi_index::detail::random_access_index::merge(random_access_index<SuperMeta,TagList> & x,Compare comp)
```

AST · строки 679–688

```
681 Если (this!=&x)
682   Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
683   Объявляет — size_type s=size();
684   Вызывает splice(end(),x)
685   Вызывает random_access_index_inplace_merge<index_node_type>( get_allocator(),ptrs,ptrs.at(s),comp)
```

<a id="sym-1699538"></a>

## boost::multi_index::detail::random_access_index::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 690 · function

```
void boost::multi_index::detail::random_access_index::sort()
```

AST · строки 690–695

```
692 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
693 Вызывает random_access_index_sort<index_node_type>( get_allocator(),ptrs,std::less<value_type>())
```

<a id="sym-1699539"></a>

## boost::multi_index::detail::random_access_index::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 698 · function

```
void boost::multi_index::detail::random_access_index::sort(Compare comp)
```

AST · строки 698–703

```
700 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
701 Вызывает random_access_index_sort<index_node_type>( get_allocator(),ptrs,comp)
```

<a id="sym-1699540"></a>

## boost::multi_index::detail::random_access_index::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 705 · function

```
void boost::multi_index::detail::random_access_index::reverse()
```

Границы Ctags · строки 705–709

```
707 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
708 Вызывает node_impl_type::reverse(ptrs.begin(),ptrs.end())
```

<a id="sym-1699541"></a>

## boost::multi_index::detail::random_access_index::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 713 · function

```
void boost::multi_index::detail::random_access_index::relocate(iterator position,iterator i)
```

AST · строки 713–722

```
715 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
716 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
717 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(i)
718 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(i)
719 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(i,*this)
720 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
721 Если (position!=i)
721   Вызывает relocate(position.get_node(),i.get_node())
```

<a id="sym-1699542"></a>

## boost::multi_index::detail::random_access_index::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 724 · function

```
void boost::multi_index::detail::random_access_index::relocate(iterator position,iterator first,iterator last)
```

AST · строки 724–737

```
726 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
727 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
728 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
729 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
730 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,*this)
731 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,*this)
732 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
733 Вызывает BOOST_MULTI_INDEX_CHECK_OUTSIDE_RANGE(position,first,last)
734 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
735 Если (position!=last)
735   Вызывает relocate( position.get_node(),first.get_node(),last.get_node())
```

<a id="sym-1699543"></a>

## boost::multi_index::detail::random_access_index::rearrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 740 · function

```
void boost::multi_index::detail::random_access_index::rearrange(InputIterator first)
```

AST · строки 740–752

```
742 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
743 Цикл — for(node_impl_ptr_pointer p0=ptrs.begin(),p0_end=ptrs.end(); p0!=p0_end;++first,++p0)
745   Объявляет — const value_type& v1=*first;
746   Объявляет — node_impl_ptr_pointer p1=node_from_value<index_node_type>(&v1)->up();
748   Вызывает std::swap(*p0,*p1)
749   Записывает в (*p0)->up() значение p0
750   Записывает в (*p1)->up() значение p1
```

<a id="sym-1699544"></a>

## boost::multi_index::detail::random_access_index::random_access_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 767 · function

```
boost::multi_index::detail::random_access_index::random_access_index(const random_access_index<SuperMeta,TagList> & x)
```

Границы Ctags · строки 767–778

```
775 Пустое тело функции.
```

<a id="sym-1699545"></a>

## boost::multi_index::detail::random_access_index::random_access_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 780 · function

```
boost::multi_index::detail::random_access_index::random_access_index(const random_access_index<SuperMeta,TagList> & x,do_not_copy_elements_tag)
```

Границы Ctags · строки 780–790

```
789 Пустое тело функции.
```

<a id="sym-1699546"></a>

## boost::multi_index::detail::random_access_index::~random_access_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 792 · function

```
boost::multi_index::detail::random_access_index::~random_access_index()
```

AST · строки 792–795

```
793 Пустое тело функции.
```

<a id="sym-1699547"></a>

## boost::multi_index::detail::random_access_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 798 · function

```
iterator boost::multi_index::detail::random_access_index::make_iterator(index_node_type * node)
```

Возвращает результат iterator с аргументами node,&safe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–799

```
799 Возвращает iterator(node,&safe)
```

<a id="sym-1699548"></a>

## boost::multi_index::detail::random_access_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 800 · function

```
const_iterator boost::multi_index::detail::random_access_index::make_iterator(index_node_type * node) const
```

AST · строки 800–801

```
801 Возвращает const_iterator(node,const_cast<safe_container*>(&safe))
```

<a id="sym-1699549"></a>

## boost::multi_index::detail::random_access_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 803 · function

```
iterator boost::multi_index::detail::random_access_index::make_iterator(index_node_type * node)
```

Возвращает результат iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–803

```
803 Возвращает iterator(node)
```

<a id="sym-1699550"></a>

## boost::multi_index::detail::random_access_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 804 · function

```
const_iterator boost::multi_index::detail::random_access_index::make_iterator(index_node_type * node) const
```

Возвращает результат const_iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–805

```
805 Возвращает const_iterator(node)
```

<a id="sym-1699551"></a>

## boost::multi_index::detail::random_access_index::copy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 808 · function

```
void boost::multi_index::detail::random_access_index::copy_(const random_access_index<SuperMeta,TagList> & x,const copy_map_type & map)
```

AST · строки 808–824

```
811 Цикл — for(node_impl_ptr_pointer begin_org=x.ptrs.begin(), begin_cpy=ptrs.begin(), end_org=x.ptrs.end(); begin_org!=end_org;++begin_org,++begin_cpy)
815   Записывает в *begin_cpy значение static_cast<index_node_type*>( map.find( static_cast<final_node_type*>( index_node_type::from_impl(*begin_org))))->impl()
820   Записывает в (*begin_cpy)->up() значение begin_cpy
823 Вызывает super::copy_(x,map)
```

<a id="sym-1699552"></a>

## boost::multi_index::detail::random_access_index::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 827 · function

```
final_node_type * boost::multi_index::detail::random_access_index::insert_(value_param_type v,final_node_type * & x,Variant variant)
```

AST · строки 827–834

```
830 Вызывает ptrs.room_for_one()
831 Объявляет — final_node_type* res=super::insert_(v,x,variant);
832 Если (res==x)
832   Вызывает ptrs.push_back(static_cast<index_node_type*>(x)->impl())
833 Возвращает res
```

<a id="sym-1699553"></a>

## boost::multi_index::detail::random_access_index::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 837 · function

```
final_node_type * boost::multi_index::detail::random_access_index::insert_(value_param_type v,index_node_type * position,final_node_type * & x,Variant variant)
```

AST · строки 837–845

```
841 Вызывает ptrs.room_for_one()
842 Объявляет — final_node_type* res=super::insert_(v,position,x,variant);
843 Если (res==x)
843   Вызывает ptrs.push_back(static_cast<index_node_type*>(x)->impl())
844 Возвращает res
```

<a id="sym-1699554"></a>

## boost::multi_index::detail::random_access_index::extract_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 848 · function

```
void boost::multi_index::detail::random_access_index::extract_(index_node_type * x,Dst dst)
```

AST · строки 848–856

```
850 Вызывает ptrs.erase(x->impl())
851 Вызывает super::extract_(x,dst.next())
853 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
854   Вызывает transfer_iterators(dst.get(),x)
```

<a id="sym-1699555"></a>

## boost::multi_index::detail::random_access_index::delete_all_nodes_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 858 · function

```
void boost::multi_index::detail::random_access_index::delete_all_nodes_()
```

AST · строки 858–864

```
860 Цикл — for(node_impl_ptr_pointer x=ptrs.begin(),x_end=ptrs.end();x!=x_end;++x)
861   Вызывает this->final_delete_node_( static_cast<final_node_type*>(index_node_type::from_impl(*x)))
```

<a id="sym-1699556"></a>

## boost::multi_index::detail::random_access_index::clear_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 866 · function

```
void boost::multi_index::detail::random_access_index::clear_()
```

AST · строки 866–874

```
868 Вызывает super::clear_()
869 Вызывает ptrs.clear()
871 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
872   Вызывает safe.detach_dereferenceable_iterators()
```

<a id="sym-1699557"></a>

## boost::multi_index::detail::random_access_index::swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 877 · function

```
void boost::multi_index::detail::random_access_index::swap_(random_access_index<SuperMeta,TagList> & x,BoolConstant swap_allocators)
```

AST · строки 877–887

```
880 Вызывает ptrs.swap(x.ptrs,swap_allocators)
882 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
883   Вызывает safe.swap(x.safe)
886 Вызывает super::swap_(x,swap_allocators)
```

<a id="sym-1699558"></a>

## boost::multi_index::detail::random_access_index::swap_elements_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 889 · function

```
void boost::multi_index::detail::random_access_index::swap_elements_(random_access_index<SuperMeta,TagList> & x)
```

AST · строки 889–898

```
891 Вызывает ptrs.swap(x.ptrs)
893 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
894   Вызывает safe.swap(x.safe)
897 Вызывает super::swap_elements_(x)
```

<a id="sym-1699559"></a>

## boost::multi_index::detail::random_access_index::replace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 901 · function

```
bool boost::multi_index::detail::random_access_index::replace_(value_param_type v,index_node_type * x,Variant variant)
```

Возвращает результат super::replace_ с аргументами v,x,variant. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает super::replace_(v,x,variant)
```

<a id="sym-1699560"></a>

## boost::multi_index::detail::random_access_index::modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 906 · function

```
bool boost::multi_index::detail::random_access_index::modify_(index_node_type * x)
```

AST с фрагментами · строки 906–930

```
908 Фрагмент с неоднозначным синтаксисом — BOOST_TRY{ if(!super::modify_(x)){ ptrs.erase(x->impl())
910 Операция — ;
912 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
913   Вызывает detach_iterators(x)
916 Возвращает false
```

<a id="sym-1699561"></a>

## boost::multi_index::detail::random_access_index::modify_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 932 · function

```
bool boost::multi_index::detail::random_access_index::modify_rollback_(index_node_type * x)
```

Возвращает результат super::modify_rollback_ с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–935

```
934 Возвращает super::modify_rollback_(x)
```

<a id="sym-1699562"></a>

## boost::multi_index::detail::random_access_index::check_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 937 · function

```
bool boost::multi_index::detail::random_access_index::check_rollback_(index_node_type * x) const
```

Возвращает результат super::check_rollback_ с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает super::check_rollback_(x)
```

<a id="sym-1699563"></a>

## boost::multi_index::detail::random_access_index::save_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 946 · function

```
void boost::multi_index::detail::random_access_index::save_(Archive & ar,const unsigned int version,const index_saver_type & sm) const
```

AST · строки 946–951

```
949 Вызывает sm.save(begin(),end(),ar,version)
950 Вызывает super::save_(ar,version,sm)
```

<a id="sym-1699564"></a>

## boost::multi_index::detail::random_access_index::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 954 · function

```
void boost::multi_index::detail::random_access_index::load_(Archive & ar,const unsigned int version,const index_loader_type & lm)
```

AST · строки 954–968

```
958 Операция — typedef random_access_index_loader< index_node_type,allocator_type> loader;
961 Объявляет — loader ld(get_allocator(),ptrs);
962 Вызывает lm.load( ::boost::bind( &loader::rearrange,&ld,::boost::arg<1>(),::boost::arg<2>()), ar,version)
967 Вызывает super::load_(ar,version,lm)
```

<a id="sym-1699565"></a>

## boost::multi_index::detail::random_access_index::invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 974 · function

```
bool boost::multi_index::detail::random_access_index::invariant_() const
```

AST · строки 974–990

```
976 Если (size()>capacity())
976   Возвращает false
977 Если (size()==0||begin()==end())
978   Если (size()!=0||begin()!=end())
978     Возвращает false
980 Иначе
981   Объявляет — size_type s=0;
982   Цикл — for(const_iterator it=begin(),it_end=end();;++it,++s)
983     Если (*(it.get_node()->up())!=it.get_node()->impl())
983       Возвращает false
984     Если (it==it_end)
984       Выходит из ближайшего цикла или switch — break;
986   Если (s!=size())
986     Возвращает false
989 Возвращает super::invariant_()
```

<a id="sym-1699566"></a>

## boost::multi_index::detail::random_access_index::check_invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 996 · function

```
void boost::multi_index::detail::random_access_index::check_invariant_() const
```

Передаёт управление this->final_check_invariant_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 996–996

```
996 Вызывает this->final_check_invariant_()
```

<a id="sym-1699567"></a>

## boost::multi_index::detail::random_access_index::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1000 · function

```
index_node_type * boost::multi_index::detail::random_access_index::header() const
```

Возвращает результат this->final_header без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1000

```
1000 Возвращает this->final_header()
```

<a id="sym-1699568"></a>

## boost::multi_index::detail::random_access_index::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1002 · function

```
void boost::multi_index::detail::random_access_index::relocate(index_node_type * position,index_node_type * x)
```

AST · строки 1002–1005

```
1004 Вызывает node_impl_type::relocate(position->up(),x->up())
```

<a id="sym-1699569"></a>

## boost::multi_index::detail::random_access_index::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1007 · function

```
void boost::multi_index::detail::random_access_index::relocate(index_node_type * position,index_node_type * first,index_node_type * last)
```

AST · строки 1007–1012

```
1010 Вызывает node_impl_type::relocate( position->up(),first->up(),last->up())
```

<a id="sym-1699570"></a>

## boost::multi_index::detail::random_access_index::detach_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1015 · function

```
void boost::multi_index::detail::random_access_index::detach_iterators(index_node_type * x)
```

AST · строки 1015–1019

```
1017 Объявляет — iterator it=make_iterator(x);
1018 Вызывает safe_mode::detach_equivalent_iterators(it)
```

<a id="sym-1699571"></a>

## boost::multi_index::detail::random_access_index::transfer_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1022 · function

```
void boost::multi_index::detail::random_access_index::transfer_iterators(Dst & dst,index_node_type * x)
```

AST · строки 1022–1026

```
1024 Объявляет — iterator it=make_iterator(x);
1025 Вызывает safe_mode::transfer_equivalent_iterators(dst,it)
```

<a id="sym-1699572"></a>

## boost::multi_index::detail::random_access_index::assign_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1030 · function

```
void boost::multi_index::detail::random_access_index::assign_iter(InputIterator first,InputIterator last,mpl::true_)
```

AST · строки 1030–1035

```
1032 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
1033 Вызывает clear()
1034 Цикл — for(;first!=last;++first)
1034   Вызывает this->final_insert_ref_(*first)
```

<a id="sym-1699573"></a>

## boost::multi_index::detail::random_access_index::assign_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1037 · function

```
void boost::multi_index::detail::random_access_index::assign_iter(size_type n,value_param_type value,mpl::false_)
```

AST · строки 1037–1042

```
1039 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
1040 Вызывает clear()
1041 Цикл — for(size_type i=0;i<n;++i)
1041   Вызывает push_back(value)
```

<a id="sym-1699574"></a>

## boost::multi_index::detail::random_access_index::insert_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1045 · function

```
void boost::multi_index::detail::random_access_index::insert_iter(iterator position,InputIterator first,InputIterator last,mpl::true_)
```

AST с фрагментами · строки 1045–1061

```
1048 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
1049 Объявляет — size_type s=0;
1050 Операция — BOOST_TRY{ for(;first!=last;++first){ if(this->final_insert_ref_(*first).second)++s; } }
1055 Вложенное определение — BOOST_CATCH(...){
1059 Объявляет — BOOST_CATCH_END relocate(position,end()-s,end());
```

<a id="sym-1699575"></a>

## boost::multi_index::detail::random_access_index::insert_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1063 · function

```
void boost::multi_index::detail::random_access_index::insert_iter(iterator position,size_type n,value_param_type x,mpl::false_)
```

AST с фрагментами · строки 1063–1081

```
1066 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
1067 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
1068 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
1069 Объявляет — size_type s=0;
1070 Операция — BOOST_TRY{ while(n--){ if(push_back(x).second)++s; } }
1075 Вложенное определение — BOOST_CATCH(...){
1079 Объявляет — BOOST_CATCH_END relocate(position,end()-s,end());
```

<a id="sym-1699576"></a>

## boost::multi_index::detail::random_access_index::emplace_front_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1084 · function

```
std::pair<iterator,bool> boost::multi_index::detail::random_access_index::emplace_front_impl(BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1084–1088

```
1087 Возвращает emplace_impl(begin(),BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
```

<a id="sym-1699577"></a>

## boost::multi_index::detail::random_access_index::emplace_back_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1091 · function

```
std::pair<iterator,bool> boost::multi_index::detail::random_access_index::emplace_back_impl(BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1091–1095

```
1094 Возвращает emplace_impl(end(),BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
```

<a id="sym-1699578"></a>

## boost::multi_index::detail::random_access_index::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1098 · function

```
std::pair<iterator,bool> boost::multi_index::detail::random_access_index::emplace_impl(iterator position,BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1098–1110

```
1101 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
1102 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
1103 Операция — BOOST_MULTI_INDEX_RND_INDEX_CHECK_INVARIANT
1104 Объявляет — std::pair<final_node_type*,bool> p= this->final_emplace_(BOOST_MULTI_INDEX_FORWARD_PARAM_PACK);
1106 Если (p.second&&position.get_node()!=header())
1107   Вызывает relocate(position.get_node(),p.first)
1109 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699579"></a>

## boost::multi_index::detail::random_access_index::external_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1113 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::random_access_index::external_splice(iterator position,Index & x,BOOST_DEDUCED_TYPENAME Index::iterator i,boost::true_type)
```

AST · строки 1113–1128

```
1117 Если (get_allocator()==x.get_allocator())
1118   Возвращает external_splice(position,x,i,boost::false_type())
1120 Иначе
1123   Объявляет — std::pair<iterator,bool> p=insert(position,*i);
1124   Если (p.second)
1124     Вызывает x.erase(i)
1125   Возвращает std::pair<final_node_type*,bool>( static_cast<final_node_type*>(p.first.get_node()),p.second)
```

<a id="sym-1699580"></a>

## boost::multi_index::detail::random_access_index::external_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1131 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::random_access_index::external_splice(iterator position,Index & x,BOOST_DEDUCED_TYPENAME Index::iterator i,boost::false_type)
```

AST · строки 1131–1142

```
1135 Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,x)
1136 Объявляет — std::pair<final_node_type*,bool> p=this->final_transfer_( x,static_cast<final_node_type*>(i.get_node()));
1138 Если (p.second&&position.get_node()!=header())
1139   Вызывает relocate(position.get_node(),p.first)
1141 Возвращает p
```

<a id="sym-1699581"></a>

## boost::multi_index::detail::random_access_index::internal_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1145 · function

```
void boost::multi_index::detail::random_access_index::internal_splice(iterator position,Iterator first,Iterator last)
```

AST · строки 1145–1163

```
1149 Цикл — for(Iterator it=first;it!=last;++it)
1150   Записывает в *(static_cast<index_node_type*>(it.get_node())->up()) значение 0
1153 Объявляет — node_impl_ptr_pointer pp=node_impl_type::gather_nulls( ptrs.begin(),ptrs.end(), static_cast<index_node_type*>(position.get_node())->up());
1159 Цикл — for(Iterator it=first;it!=last;++it,++pp)
1160   Записывает в *pp значение static_cast<index_node_type*>(it.get_node())
1161   Записывает в (*pp)->up() значение pp
```

<a id="sym-1699582"></a>

## boost::multi_index::detail::random_access_index::internal_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1165 · function

```
void boost::multi_index::detail::random_access_index::internal_splice(iterator position,iterator first,iterator last)
```

AST · строки 1165–1171

```
1167 Объявляет — index_node_type* pn=position.get_node();
1168 Объявляет — index_node_type* fn=static_cast<index_node_type*>(first.get_node());
1169 Объявляет — index_node_type* ln=static_cast<index_node_type*>(last.get_node());
1170 Если (pn!=ln)
1170   Вызывает relocate(pn,fn,ln)
```

<a id="sym-1699583"></a>

## boost::multi_index::detail::random_access_index::external_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1174 · function

```
void boost::multi_index::detail::random_access_index::external_splice(iterator position,Index & x,BOOST_DEDUCED_TYPENAME Index::iterator first,BOOST_DEDUCED_TYPENAME Index::iterator last,boost::true_type)
```

AST с фрагментами · строки 1174–1200

```
1180 Если (get_allocator()==x.get_allocator())
1181   Вызывает external_splice(position,x,first,last,boost::false_type())
1183 Иначе
1186   Объявляет — size_type n=size();
1187   Операция — BOOST_TRY{ while(first!=last){ if(push_back(*first).second)first=x.erase(first); else ++first; } }
1193   Вложенное определение — BOOST_CATCH(...){
1197   Объявляет — BOOST_CATCH_END relocate(position,begin()+n,end());
```

<a id="sym-1699584"></a>

## boost::multi_index::detail::random_access_index::external_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1203 · function

```
void boost::multi_index::detail::random_access_index::external_splice(iterator position,Index & x,BOOST_DEDUCED_TYPENAME Index::iterator first,BOOST_DEDUCED_TYPENAME Index::iterator last,boost::false_type)
```

AST с фрагментами · строки 1203–1220

```
1209 Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,x)
1210 Объявляет — size_type n=size();
1211 Операция — BOOST_TRY{ this->final_transfer_range_(x,first,last)
```

<a id="sym-1699585"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1244 · function

```
bool boost::multi_index::detail::operator ==(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

AST · строки 1244–1249

```
1248 Возвращает x.size()==y.size()&&std::equal(x.begin(),x.end(),y.begin())
```

<a id="sym-1699586"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1255 · function

```
bool boost::multi_index::detail::operator <(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

AST · строки 1255–1260

```
1259 Возвращает std::lexicographical_compare(x.begin(),x.end(),y.begin(),y.end())
```

<a id="sym-1699587"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1266 · function

```
bool boost::multi_index::detail::operator !=(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

AST · строки 1266–1271

```
1270 Возвращает !(x==y)
```

<a id="sym-1699588"></a>

## boost::multi_index::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1277 · function

```
bool boost::multi_index::detail::operator >(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1277–1282

```
1281 Возвращает y<x
```

<a id="sym-1699589"></a>

## boost::multi_index::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1288 · function

```
bool boost::multi_index::detail::operator >=(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

AST · строки 1288–1293

```
1292 Возвращает !(x<y)
```

<a id="sym-1699590"></a>

## boost::multi_index::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1299 · function

```
bool boost::multi_index::detail::operator <=(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

AST · строки 1299–1304

```
1303 Возвращает !(x>y)
```

<a id="sym-1699591"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1309 · function

```
void boost::multi_index::detail::swap(random_access_index<SuperMeta,TagList> & x,random_access_index<SuperMeta,TagList> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1309–1314

```
1313 Вызывает x.swap(y)
```

<a id="sym-1699592"></a>

## boost::multi_index::random_access::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index.hpp, строка 1323 · prototype

```
boost::multi_index::random_access::BOOST_STATIC_ASSERT(detail::is_tag<TagList>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1699593"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index_fwd.hpp, строка 31 · prototype

```
bool boost::multi_index::detail::operator ==(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699585)

<a id="sym-1699594"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index_fwd.hpp, строка 39 · prototype

```
bool boost::multi_index::detail::operator <(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699586)

<a id="sym-1699595"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index_fwd.hpp, строка 47 · prototype

```
bool boost::multi_index::detail::operator !=(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699587)

<a id="sym-1699596"></a>

## boost::multi_index::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index_fwd.hpp, строка 55 · prototype

```
bool boost::multi_index::detail::operator >(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699588)

<a id="sym-1699597"></a>

## boost::multi_index::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index_fwd.hpp, строка 63 · prototype

```
bool boost::multi_index::detail::operator >=(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699589)

<a id="sym-1699598"></a>

## boost::multi_index::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index_fwd.hpp, строка 71 · prototype

```
bool boost::multi_index::detail::operator <=(const random_access_index<SuperMeta1,TagList1> & x,const random_access_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699590)

<a id="sym-1699599"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/random_access_index_fwd.hpp, строка 76 · prototype

```
void boost::multi_index::detail::swap(random_access_index<SuperMeta,TagList> & x,random_access_index<SuperMeta,TagList> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699591)

<a id="sym-1699600"></a>

## boost::multi_index::detail::ranked_index::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 55 · function

```
size_type boost::multi_index::detail::ranked_index::count(const CompatibleKey & x) const
```

Возвращает результат count с аргументами x,this->comp_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает count(x,this->comp_)
```

<a id="sym-1699601"></a>

## boost::multi_index::detail::ranked_index::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 61 · function

```
size_type boost::multi_index::detail::ranked_index::count(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 61–65

```
63 Объявляет — std::pair<size_type,size_type> p=this->equal_range_rank(x,comp);
64 Возвращает p.second-p.first
```

<a id="sym-1699602"></a>

## boost::multi_index::detail::ranked_index::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 69 · function

```
iterator boost::multi_index::detail::ranked_index::nth(size_type n) const
```

AST · строки 69–73

```
71 Возвращает this->make_iterator(index_node_type::from_impl( ranked_index_nth(n,this->header()->impl())))
```

<a id="sym-1699603"></a>

## boost::multi_index::detail::ranked_index::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 75 · function

```
size_type boost::multi_index::detail::ranked_index::rank(iterator position) const
```

AST · строки 75–82

```
77 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
78 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
80 Возвращает ranked_index_rank( position.get_node()->impl(),this->header()->impl())
```

<a id="sym-1699604"></a>

## boost::multi_index::detail::ranked_index::find_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 85 · function

```
size_type boost::multi_index::detail::ranked_index::find_rank(const CompatibleKey & x) const
```

AST · строки 85–89

```
87 Возвращает ranked_index_find_rank( this->root(),this->header(),this->key,x,this->comp_)
```

<a id="sym-1699605"></a>

## boost::multi_index::detail::ranked_index::find_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 92 · function

```
size_type boost::multi_index::detail::ranked_index::find_rank(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 92–97

```
95 Возвращает ranked_index_find_rank( this->root(),this->header(),this->key,x,comp)
```

<a id="sym-1699606"></a>

## boost::multi_index::detail::ranked_index::lower_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 100 · function

```
size_type boost::multi_index::detail::ranked_index::lower_bound_rank(const CompatibleKey & x) const
```

AST · строки 100–104

```
102 Возвращает ranked_index_lower_bound_rank( this->root(),this->header(),this->key,x,this->comp_)
```

<a id="sym-1699607"></a>

## boost::multi_index::detail::ranked_index::lower_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 107 · function

```
size_type boost::multi_index::detail::ranked_index::lower_bound_rank(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 107–112

```
110 Возвращает ranked_index_lower_bound_rank( this->root(),this->header(),this->key,x,comp)
```

<a id="sym-1699608"></a>

## boost::multi_index::detail::ranked_index::upper_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 115 · function

```
size_type boost::multi_index::detail::ranked_index::upper_bound_rank(const CompatibleKey & x) const
```

AST · строки 115–119

```
117 Возвращает ranked_index_upper_bound_rank( this->root(),this->header(),this->key,x,this->comp_)
```

<a id="sym-1699609"></a>

## boost::multi_index::detail::ranked_index::upper_bound_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 122 · function

```
size_type boost::multi_index::detail::ranked_index::upper_bound_rank(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 122–127

```
125 Возвращает ranked_index_upper_bound_rank( this->root(),this->header(),this->key,x,comp)
```

<a id="sym-1699610"></a>

## boost::multi_index::detail::ranked_index::equal_range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 130 · function

```
std::pair<size_type,size_type> boost::multi_index::detail::ranked_index::equal_range_rank(const CompatibleKey & x) const
```

AST · строки 130–135

```
133 Возвращает ranked_index_equal_range_rank( this->root(),this->header(),this->key,x,this->comp_)
```

<a id="sym-1699611"></a>

## boost::multi_index::detail::ranked_index::equal_range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 138 · function

```
std::pair<size_type,size_type> boost::multi_index::detail::ranked_index::equal_range_rank(const CompatibleKey & x,const CompatibleCompare & comp) const
```

AST · строки 138–143

```
141 Возвращает ranked_index_equal_range_rank( this->root(),this->header(),this->key,x,comp)
```

<a id="sym-1699612"></a>

## boost::multi_index::detail::ranked_index::range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 147 · function

```
std::pair<size_type,size_type> boost::multi_index::detail::ranked_index::range_rank(LowerBounder lower,UpperBounder upper) const
```

AST с фрагментами · строки 147–164

```
149 Операция — typedef typename mpl::if_< is_same<LowerBounder,unbounded_type>, BOOST_DEDUCED_TYPENAME mpl::if_< is_same<UpperBounder,unbounded_type>, both_unbounded_tag, lower_unbounded_tag >::type, BOOST_DEDUCED_TYPENAME mpl::if_< is_same<UpperBounder,unbounded_type>, upper_unbounded_tag, none_unbounded_tag >::type >::type dispatch;
163 Возвращает range_rank(lower,upper,dispatch())
```

<a id="sym-1699613"></a>

## boost::multi_index::detail::ranked_index::ranked_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 167 · function

```
boost::multi_index::detail::ranked_index::ranked_index(const ranked_index & x)
```

AST · строки 167–167

```
167 Инициализирует — :super(x)
167 Пустое тело функции.
```

<a id="sym-1699614"></a>

## boost::multi_index::detail::ranked_index::ranked_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 169 · function

```
boost::multi_index::detail::ranked_index::ranked_index(const ranked_index & x,do_not_copy_elements_tag)
```

AST · строки 169–170

```
169 Инициализирует — : super(x,do_not_copy_elements_tag())
170 Пустое тело функции.
```

<a id="sym-1699615"></a>

## boost::multi_index::detail::ranked_index::ranked_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 172 · function

```
boost::multi_index::detail::ranked_index::ranked_index(const ctor_args_list & args_list,const allocator_type & al)
```

AST · строки 172–174

```
173 Инициализирует — : super(args_list,al)
174 Пустое тело функции.
```

<a id="sym-1699616"></a>

## boost::multi_index::detail::ranked_index::range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 179 · function

```
std::pair<size_type,size_type> boost::multi_index::detail::ranked_index::range_rank(LowerBounder lower,UpperBounder upper,none_unbounded_tag) const
```

AST · строки 179–207

```
181 Объявляет — index_node_type* y=this->header();
182 Объявляет — index_node_type* z=this->root();
184 Если (!z)
184   Возвращает std::pair<size_type,size_type>(0,0)
186 Объявляет — size_type s=z->impl()->size;
188 Тело цикла — do
189   Если (!lower(this->key(z->value())))
190     Записывает в z значение index_node_type::from_impl(z->right())
192   Иначе
192     Если (!upper(this->key(z->value())))
193       Записывает в y значение z
194       Обновляет s операцией -= с ranked_node_size(y->right())+1
195       Записывает в z значение index_node_type::from_impl(z->left())
197     Иначе
198       Возвращает std::pair<size_type,size_type>( s-z->impl()->size+ lower_range_rank(index_node_type::from_impl(z->left()),z,lower), s-ranked_node_size(z->right())+ upper_range_rank(index_node_type::from_impl(z->right()),y,upper))
188 Условие продолжения — (z)
206 Возвращает std::pair<size_type,size_type>(s,s)
```

<a id="sym-1699617"></a>

## boost::multi_index::detail::ranked_index::range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 211 · function

```
std::pair<size_type,size_type> boost::multi_index::detail::ranked_index::range_rank(LowerBounder,UpperBounder upper,lower_unbounded_tag) const
```

AST · строки 211–216

```
213 Возвращает std::pair<size_type,size_type>( 0, upper_range_rank(this->root(),this->header(),upper))
```

<a id="sym-1699618"></a>

## boost::multi_index::detail::ranked_index::range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 220 · function

```
std::pair<size_type,size_type> boost::multi_index::detail::ranked_index::range_rank(LowerBounder lower,UpperBounder,upper_unbounded_tag) const
```

AST · строки 220–225

```
222 Возвращает std::pair<size_type,size_type>( lower_range_rank(this->root(),this->header(),lower), this->size())
```

<a id="sym-1699619"></a>

## boost::multi_index::detail::ranked_index::range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 229 · function

```
std::pair<size_type,size_type> boost::multi_index::detail::ranked_index::range_rank(LowerBounder,UpperBounder,both_unbounded_tag) const
```

AST · строки 229–232

```
231 Возвращает std::pair<size_type,size_type>(0,this->size())
```

<a id="sym-1699620"></a>

## boost::multi_index::detail::ranked_index::lower_range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 236 · function

```
size_type boost::multi_index::detail::ranked_index::lower_range_rank(index_node_type * top,index_node_type * y,LowerBounder lower) const
```

AST · строки 236–253

```
239 Если (!top)
239   Возвращает 0
241 Объявляет — size_type s=top->impl()->size;
243 Тело цикла — do
244   Если (lower(this->key(top->value())))
245     Записывает в y значение top
246     Обновляет s операцией -= с ranked_node_size(y->right())+1
247     Записывает в top значение index_node_type::from_impl(top->left())
249   Иначе
249     Записывает в top значение index_node_type::from_impl(top->right())
243 Условие продолжения — (top)
252 Возвращает s
```

<a id="sym-1699621"></a>

## boost::multi_index::detail::ranked_index::upper_range_rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 257 · function

```
size_type boost::multi_index::detail::ranked_index::upper_range_rank(index_node_type * top,index_node_type * y,UpperBounder upper) const
```

AST · строки 257–274

```
260 Если (!top)
260   Возвращает 0
262 Объявляет — size_type s=top->impl()->size;
264 Тело цикла — do
265   Если (!upper(this->key(top->value())))
266     Записывает в y значение top
267     Обновляет s операцией -= с ranked_node_size(y->right())+1
268     Записывает в top значение index_node_type::from_impl(top->left())
270   Иначе
270     Записывает в top значение index_node_type::from_impl(top->right())
264 Условие продолжения — (top)
273 Возвращает s
```

<a id="sym-1699622"></a>

## boost::multi_index::detail::rank_policy::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 296 · function

```
void boost::multi_index::detail::rank_policy::add(Pointer x,Pointer root)
```

AST · строки 296–303

```
298 Записывает в x->size значение 1
299 Цикл с условием — while(x!=root)
300   Записывает в x значение x->parent()
301   Операция — ++(x->size)
```

<a id="sym-1699623"></a>

## boost::multi_index::detail::rank_policy::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 306 · function

```
void boost::multi_index::detail::rank_policy::remove(Pointer x,Pointer root)
```

AST · строки 306–312

```
308 Цикл с условием — while(x!=root)
309   Записывает в x значение x->parent()
310   Операция — --(x->size)
```

<a id="sym-1699624"></a>

## boost::multi_index::detail::rank_policy::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 315 · function

```
void boost::multi_index::detail::rank_policy::copy(Pointer x,Pointer y)
```

Выполняет присваивание y->size из x->size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в y->size значение x->size
```

<a id="sym-1699625"></a>

## boost::multi_index::detail::rank_policy::rotate_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 321 · function

```
void boost::multi_index::detail::rank_policy::rotate_left(Pointer x,Pointer y)
```

AST · строки 321–325

```
323 Записывает в y->size значение x->size
324 Записывает в x->size значение ranked_node_size(x->left())+ranked_node_size(x->right())+1
```

<a id="sym-1699626"></a>

## boost::multi_index::detail::rank_policy::rotate_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 328 · function

```
void boost::multi_index::detail::rank_policy::rotate_right(Pointer x,Pointer y)
```

Передаёт управление rotate_left с аргументами x,y. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает rotate_left(x,y)
```

<a id="sym-1699627"></a>

## boost::multi_index::detail::rank_policy::invariant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/ranked_index.hpp, строка 337 · function

```
bool boost::multi_index::detail::rank_policy::invariant(Pointer x)
```

AST · строки 337–340

```
339 Возвращает x->size==ranked_node_size(x->left())+ranked_node_size(x->right())+1
```

<a id="sym-1699628"></a>

## boost::multi_index::detail::sequenced_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 178 · function

```
sequenced_index<SuperMeta,TagList> & boost::multi_index::detail::sequenced_index::operator =(const sequenced_index<SuperMeta,TagList> & x)
```

Границы Ctags · строки 178–183

```
181 Записывает в this->final() значение x.final()
182 Возвращает *this
```

<a id="sym-1699629"></a>

## boost::multi_index::detail::sequenced_index::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 186 · function

```
sequenced_index<SuperMeta,TagList> & boost::multi_index::detail::sequenced_index::operator =(std::initializer_list<value_type> list)
```

Границы Ctags · строки 186–191

```
189 Записывает в this->final() значение list
190 Возвращает *this
```

<a id="sym-1699630"></a>

## boost::multi_index::detail::sequenced_index::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 195 · function

```
void boost::multi_index::detail::sequenced_index::assign(InputIterator first,InputIterator last)
```

AST · строки 195–198

```
197 Вызывает assign_iter(first,last,mpl::not_<is_integral<InputIterator> >())
```

<a id="sym-1699631"></a>

## boost::multi_index::detail::sequenced_index::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 201 · function

```
void boost::multi_index::detail::sequenced_index::assign(std::initializer_list<value_type> list)
```

AST · строки 201–204

```
203 Вызывает assign(list.begin(),list.end())
```

<a id="sym-1699632"></a>

## boost::multi_index::detail::sequenced_index::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 207 · function

```
void boost::multi_index::detail::sequenced_index::assign(size_type n,value_param_type value)
```

AST · строки 207–212

```
209 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
210 Вызывает clear()
211 Цикл — for(size_type i=0;i<n;++i)
211   Вызывает push_back(value)
```

<a id="sym-1699633"></a>

## boost::multi_index::detail::sequenced_index::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 214 · function

```
allocator_type boost::multi_index::detail::sequenced_index::get_allocator() const
```

AST · строки 214–217

```
216 Возвращает this->final().get_allocator()
```

<a id="sym-1699634"></a>

## boost::multi_index::detail::sequenced_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 221 · function

```
iterator boost::multi_index::detail::sequenced_index::begin()
```

Границы Ctags · строки 221–222

```
222 Возвращает make_iterator(index_node_type::from_impl(header()->next()))
```

<a id="sym-1699635"></a>

## boost::multi_index::detail::sequenced_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 223 · function

```
const_iterator boost::multi_index::detail::sequenced_index::begin() const
```

Границы Ctags · строки 223–224

```
224 Возвращает make_iterator(index_node_type::from_impl(header()->next()))
```

<a id="sym-1699636"></a>

## boost::multi_index::detail::sequenced_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 226 · function

```
iterator boost::multi_index::detail::sequenced_index::end()
```

Границы Ctags · строки 226–226

```
226 Возвращает make_iterator(header())
```

<a id="sym-1699637"></a>

## boost::multi_index::detail::sequenced_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 228 · function

```
const_iterator boost::multi_index::detail::sequenced_index::end() const
```

AST · строки 228–228

```
228 Возвращает make_iterator(header())
```

<a id="sym-1699638"></a>

## boost::multi_index::detail::sequenced_index::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 230 · function

```
reverse_iterator boost::multi_index::detail::sequenced_index::rbegin()
```

Границы Ctags · строки 230–230

```
230 Возвращает boost::make_reverse_iterator(end())
```

<a id="sym-1699639"></a>

## boost::multi_index::detail::sequenced_index::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 232 · function

```
const_reverse_iterator boost::multi_index::detail::sequenced_index::rbegin() const
```

AST · строки 232–232

```
232 Возвращает boost::make_reverse_iterator(end())
```

<a id="sym-1699640"></a>

## boost::multi_index::detail::sequenced_index::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 234 · function

```
reverse_iterator boost::multi_index::detail::sequenced_index::rend()
```

Границы Ctags · строки 234–234

```
234 Возвращает boost::make_reverse_iterator(begin())
```

<a id="sym-1699641"></a>

## boost::multi_index::detail::sequenced_index::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 236 · function

```
const_reverse_iterator boost::multi_index::detail::sequenced_index::rend() const
```

AST · строки 236–236

```
236 Возвращает boost::make_reverse_iterator(begin())
```

<a id="sym-1699642"></a>

## boost::multi_index::detail::sequenced_index::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 238 · function

```
const_iterator boost::multi_index::detail::sequenced_index::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает begin()
```

<a id="sym-1699643"></a>

## boost::multi_index::detail::sequenced_index::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 240 · function

```
const_iterator boost::multi_index::detail::sequenced_index::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает end()
```

<a id="sym-1699644"></a>

## boost::multi_index::detail::sequenced_index::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 242 · function

```
const_reverse_iterator boost::multi_index::detail::sequenced_index::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает rbegin()
```

<a id="sym-1699645"></a>

## boost::multi_index::detail::sequenced_index::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 244 · function

```
const_reverse_iterator boost::multi_index::detail::sequenced_index::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает rend()
```

<a id="sym-1699646"></a>

## boost::multi_index::detail::sequenced_index::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 246 · function

```
iterator boost::multi_index::detail::sequenced_index::iterator_to(const value_type & x)
```

AST · строки 246–250

```
248 Возвращает make_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1699647"></a>

## boost::multi_index::detail::sequenced_index::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 252 · function

```
const_iterator boost::multi_index::detail::sequenced_index::iterator_to(const value_type & x) const
```

AST · строки 252–256

```
254 Возвращает make_iterator( node_from_value<index_node_type>(boost::addressof(x)))
```

<a id="sym-1699648"></a>

## boost::multi_index::detail::sequenced_index::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 260 · function

```
bool boost::multi_index::detail::sequenced_index::empty() const
```

Возвращает результат this->final_empty_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–260

```
260 Возвращает this->final_empty_()
```

<a id="sym-1699649"></a>

## boost::multi_index::detail::sequenced_index::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 261 · function

```
size_type boost::multi_index::detail::sequenced_index::size() const
```

Возвращает результат this->final_size_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–261

```
261 Возвращает this->final_size_()
```

<a id="sym-1699650"></a>

## boost::multi_index::detail::sequenced_index::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 262 · function

```
size_type boost::multi_index::detail::sequenced_index::max_size() const
```

Возвращает результат this->final_max_size_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает this->final_max_size_()
```

<a id="sym-1699651"></a>

## boost::multi_index::detail::sequenced_index::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 264 · function

```
void boost::multi_index::detail::sequenced_index::resize(size_type n)
```

AST · строки 264–272

```
266 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
267 Если (n>size())
268   Цикл — for(size_type m=n-size();m--;)
269     Вызывает this->final_emplace_(BOOST_MULTI_INDEX_NULL_PARAM_PACK)
271 Иначе
271   Если (n<size())
271     Цикл — for(size_type m=size()-n;m--;)
271       Вызывает pop_back()
```

<a id="sym-1699652"></a>

## boost::multi_index::detail::sequenced_index::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 274 · function

```
void boost::multi_index::detail::sequenced_index::resize(size_type n,value_param_type x)
```

AST · строки 274–279

```
276 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
277 Если (n>size())
277   Вызывает insert(end(),static_cast<size_type>(n-size()),x)
278 Иначе
278   Если (n<size())
278     Цикл — for(size_type m=size()-n;m--;)
278       Вызывает pop_back()
```

<a id="sym-1699653"></a>

## boost::multi_index::detail::sequenced_index::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 285 · function

```
const_reference boost::multi_index::detail::sequenced_index::front() const
```

AST · строки 285–285

```
285 Возвращает *begin()
```

<a id="sym-1699654"></a>

## boost::multi_index::detail::sequenced_index::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 286 · function

```
const_reference boost::multi_index::detail::sequenced_index::back() const
```

AST · строки 286–286

```
286 Возвращает *--end()
```

<a id="sym-1699655"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 290 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL(pair_return_type,emplace_front,emplace_front_impl)
```

Границы Ctags · строки 290–294

```
294 Возвращает insert(begin(),x)
```

<a id="sym-1699656"></a>

## boost::multi_index::detail::sequenced_index::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 295 · function

```
std::pair<iterator,bool> boost::multi_index::detail::sequenced_index::push_front(BOOST_RV_REF (value_type)x)
```

AST · строки 295–296

```
296 Возвращает insert(begin(),boost::move(x))
```

<a id="sym-1699657"></a>

## boost::multi_index::detail::sequenced_index::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 297 · function

```
void boost::multi_index::detail::sequenced_index::pop_front()
```

AST · строки 297–297

```
297 Вызывает erase(begin())
```

<a id="sym-1699658"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 299 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL(pair_return_type,emplace_back,emplace_back_impl)
```

Границы Ctags · строки 299–303

```
303 Возвращает insert(end(),x)
```

<a id="sym-1699659"></a>

## boost::multi_index::detail::sequenced_index::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 304 · function

```
std::pair<iterator,bool> boost::multi_index::detail::sequenced_index::push_back(BOOST_RV_REF (value_type)x)
```

AST · строки 304–305

```
305 Возвращает insert(end(),boost::move(x))
```

<a id="sym-1699660"></a>

## boost::multi_index::detail::sequenced_index::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 306 · function

```
void boost::multi_index::detail::sequenced_index::pop_back()
```

AST · строки 306–306

```
306 Вызывает erase(--end())
```

<a id="sym-1699661"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL_EXTRA_ARG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 308 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL_EXTRA_ARG(pair_return_type,emplace,emplace_impl,iterator,position)
```

Границы Ctags · строки 308–321

```
313 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
314 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
315 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
316 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_(x);
317 Если (p.second&&position.get_node()!=header())
318   Вызывает relink(position.get_node(),p.first)
320 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699662"></a>

## boost::multi_index::detail::sequenced_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 323 · function

```
std::pair<iterator,bool> boost::multi_index::detail::sequenced_index::insert(iterator position,BOOST_RV_REF (value_type)x)
```

AST · строки 323–333

```
325 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
326 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
327 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
328 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_rv_(x);
329 Если (p.second&&position.get_node()!=header())
330   Вызывает relink(position.get_node(),p.first)
332 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699663"></a>

## boost::multi_index::detail::sequenced_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 335 · function

```
void boost::multi_index::detail::sequenced_index::insert(iterator position,size_type n,value_param_type x)
```

AST · строки 335–341

```
337 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
338 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
339 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
340 Цикл — for(size_type i=0;i<n;++i)
340   Вызывает insert(position,x)
```

<a id="sym-1699664"></a>

## boost::multi_index::detail::sequenced_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 344 · function

```
void boost::multi_index::detail::sequenced_index::insert(iterator position,InputIterator first,InputIterator last)
```

AST · строки 344–347

```
346 Вызывает insert_iter(position,first,last,mpl::not_<is_integral<InputIterator> >())
```

<a id="sym-1699665"></a>

## boost::multi_index::detail::sequenced_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 350 · function

```
void boost::multi_index::detail::sequenced_index::insert(iterator position,std::initializer_list<value_type> list)
```

AST · строки 350–353

```
352 Вызывает insert(position,list.begin(),list.end())
```

<a id="sym-1699666"></a>

## boost::multi_index::detail::sequenced_index::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 356 · function

```
insert_return_type boost::multi_index::detail::sequenced_index::insert(const_iterator position,BOOST_RV_REF (node_type)nh)
```

AST · строки 356–367

```
358 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
359 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
360 Если (nh)
360   Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,nh)
361 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
362 Объявляет — std::pair<final_node_type*,bool> p=this->final_insert_nh_(nh);
363 Если (p.second&&position.get_node()!=header())
364   Вызывает relink(position.get_node(),p.first)
366 Возвращает insert_return_type(make_iterator(p.first),p.second,boost::move(nh))
```

<a id="sym-1699667"></a>

## boost::multi_index::detail::sequenced_index::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 369 · function

```
node_type boost::multi_index::detail::sequenced_index::extract(const_iterator position)
```

AST · строки 369–377

```
371 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
372 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
373 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
374 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
375 Возвращает this->final_extract_( static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699668"></a>

## boost::multi_index::detail::sequenced_index::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 379 · function

```
iterator boost::multi_index::detail::sequenced_index::erase(iterator position)
```

AST · строки 379–387

```
381 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
382 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
383 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
384 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
385 Вызывает this->final_erase_(static_cast<final_node_type*>(position++.get_node()))
386 Возвращает position
```

<a id="sym-1699669"></a>

## boost::multi_index::detail::sequenced_index::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 389 · function

```
iterator boost::multi_index::detail::sequenced_index::erase(iterator first,iterator last)
```

AST · строки 389–401

```
391 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
392 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
393 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,*this)
394 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,*this)
395 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
396 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
397 Цикл с условием — while(first!=last)
398   Записывает в first значение erase(first)
400 Возвращает first
```

<a id="sym-1699670"></a>

## boost::multi_index::detail::sequenced_index::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 403 · function

```
bool boost::multi_index::detail::sequenced_index::replace(iterator position,const value_type & x)
```

AST · строки 403–411

```
405 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
406 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
407 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
408 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
409 Возвращает this->final_replace_( x,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699671"></a>

## boost::multi_index::detail::sequenced_index::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 413 · function

```
bool boost::multi_index::detail::sequenced_index::replace(iterator position,BOOST_RV_REF (value_type)x)
```

AST · строки 413–421

```
415 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
416 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
417 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
418 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
419 Возвращает this->final_replace_rv_( x,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699672"></a>

## boost::multi_index::detail::sequenced_index::modify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 424 · function

```
bool boost::multi_index::detail::sequenced_index::modify(iterator position,Modifier mod)
```

AST · строки 424–442

```
426 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
427 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
428 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
429 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
431 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
437   Вызывает position.detach()
440 Возвращает this->final_modify_( mod,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699673"></a>

## boost::multi_index::detail::sequenced_index::modify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 445 · function

```
bool boost::multi_index::detail::sequenced_index::modify(iterator position,Modifier mod,Rollback back_)
```

AST · строки 445–463

```
447 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
448 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(position)
449 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
450 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
452 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
458   Вызывает position.detach()
461 Возвращает this->final_modify_( mod,back_,static_cast<final_node_type*>(position.get_node()))
```

<a id="sym-1699674"></a>

## boost::multi_index::detail::sequenced_index::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 465 · function

```
void boost::multi_index::detail::sequenced_index::swap(sequenced_index<SuperMeta,TagList> & x)
```

AST · строки 465–470

```
467 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
468 Вызывает BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT_OF(x)
469 Вызывает this->final_swap_(x.final())
```

<a id="sym-1699675"></a>

## boost::multi_index::detail::sequenced_index::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 472 · function

```
void boost::multi_index::detail::sequenced_index::clear()
```

Границы Ctags · строки 472–476

```
474 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
475 Вызывает this->final_clear_()
```

<a id="sym-1699676"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 481 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(sequenced_index,Index,void)
```

Границы Ctags · строки 481–496

```
484 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
485 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
486 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
487 Если (x.end().get_node()==this->header())
488   Вызывает BOOST_MULTI_INDEX_SAFE_MODE_ASSERT( position==end(),safe_mode::inside_range)
491 Иначе
492   Вызывает external_splice( position,x,x.begin(),x.end(), boost::is_copy_constructible<value_type>())
```

<a id="sym-1699677"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 499 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(sequenced_index,Index,void)
```

Границы Ctags · строки 499–503

```
502 Вызывает splice(position,static_cast<Index&>(x))
```

<a id="sym-1699678"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 506 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(sequenced_index,Index,pair_return_type)
```

Границы Ctags · строки 506–529

```
511 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
512 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
513 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(i)
514 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(i)
515 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(i,x)
516 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
517 Если (x.end().get_node()==this->header())
518   Объявляет — index_node_type* pn=position.get_node();
519   Объявляет — index_node_type* in=static_cast<index_node_type*>(i.get_node());
520   Если (pn!=in)
520     Вызывает relink(pn,in)
521   Возвращает std::pair<iterator,bool>(make_iterator(in),true)
523 Иначе
524   Объявляет — std::pair<final_node_type*,bool> p= external_splice( position,x,i,boost::is_copy_constructible<value_type>());
527   Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699679"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 532 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(sequenced_index,Index,pair_return_type)
```

Границы Ctags · строки 532–539

```
538 Возвращает splice(position,static_cast<Index&>(x),i)
```

<a id="sym-1699680"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 542 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(sequenced_index,Index,void)
```

Границы Ctags · строки 542–564

```
548 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
549 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
550 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
551 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
552 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,x)
553 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,x)
554 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
555 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
556 Если (x.end().get_node()==this->header())
557   Вызывает BOOST_MULTI_INDEX_CHECK_OUTSIDE_RANGE(position,first,last)
558   Вызывает internal_splice(position,first,last)
560 Иначе
561   Вызывает external_splice( position,x,first,last,boost::is_copy_constructible<value_type>())
```

<a id="sym-1699681"></a>

## boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 567 · function

```
boost::multi_index::detail::sequenced_index::BOOST_MULTI_INDEX_ENABLE_IF_MERGEABLE(sequenced_index,Index,void)
```

Границы Ctags · строки 567–574

```
573 Вызывает splice(position,static_cast<Index&>(x),first,last)
```

<a id="sym-1699682"></a>

## boost::multi_index::detail::sequenced_index::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 576 · function

```
void boost::multi_index::detail::sequenced_index::remove(value_param_type value)
```

AST · строки 576–582

```
578 Вызывает sequenced_index_remove( *this, ::boost::bind<bool>( std::equal_to<value_type>(),::boost::arg<1>(),value))
```

<a id="sym-1699683"></a>

## boost::multi_index::detail::sequenced_index::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 585 · function

```
void boost::multi_index::detail::sequenced_index::remove_if(Predicate pred)
```

Передаёт управление sequenced_index_remove с аргументами *this,pred. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает sequenced_index_remove(*this,pred)
```

<a id="sym-1699684"></a>

## boost::multi_index::detail::sequenced_index::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 590 · function

```
void boost::multi_index::detail::sequenced_index::unique()
```

AST · строки 590–593

```
592 Вызывает sequenced_index_unique(*this,std::equal_to<value_type>())
```

<a id="sym-1699685"></a>

## boost::multi_index::detail::sequenced_index::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 596 · function

```
void boost::multi_index::detail::sequenced_index::unique(BinaryPredicate binary_pred)
```

Передаёт управление sequenced_index_unique с аргументами *this,binary_pred. Сам вызов записан как отдельная инструкция.

AST · строки 596–599

```
598 Вызывает sequenced_index_unique(*this,binary_pred)
```

<a id="sym-1699686"></a>

## boost::multi_index::detail::sequenced_index::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 601 · function

```
void boost::multi_index::detail::sequenced_index::merge(sequenced_index<SuperMeta,TagList> & x)
```

AST · строки 601–604

```
603 Вызывает sequenced_index_merge(*this,x,std::less<value_type>())
```

<a id="sym-1699687"></a>

## boost::multi_index::detail::sequenced_index::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 607 · function

```
void boost::multi_index::detail::sequenced_index::merge(sequenced_index<SuperMeta,TagList> & x,Compare comp)
```

Передаёт управление sequenced_index_merge с аргументами *this,x,comp. Сам вызов записан как отдельная инструкция.

AST · строки 607–610

```
609 Вызывает sequenced_index_merge(*this,x,comp)
```

<a id="sym-1699688"></a>

## boost::multi_index::detail::sequenced_index::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 612 · function

```
void boost::multi_index::detail::sequenced_index::sort()
```

AST · строки 612–616

```
614 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
615 Вызывает sequenced_index_sort(header(),std::less<value_type>())
```

<a id="sym-1699689"></a>

## boost::multi_index::detail::sequenced_index::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 619 · function

```
void boost::multi_index::detail::sequenced_index::sort(Compare comp)
```

AST · строки 619–623

```
621 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
622 Вызывает sequenced_index_sort(header(),comp)
```

<a id="sym-1699690"></a>

## boost::multi_index::detail::sequenced_index::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 625 · function

```
void boost::multi_index::detail::sequenced_index::reverse()
```

Границы Ctags · строки 625–629

```
627 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
628 Вызывает node_impl_type::reverse(header()->impl())
```

<a id="sym-1699691"></a>

## boost::multi_index::detail::sequenced_index::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 633 · function

```
void boost::multi_index::detail::sequenced_index::relocate(iterator position,iterator i)
```

AST · строки 633–642

```
635 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
636 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
637 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(i)
638 Вызывает BOOST_MULTI_INDEX_CHECK_DEREFERENCEABLE_ITERATOR(i)
639 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(i,*this)
640 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
641 Если (position!=i)
641   Вызывает relink(position.get_node(),i.get_node())
```

<a id="sym-1699692"></a>

## boost::multi_index::detail::sequenced_index::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 644 · function

```
void boost::multi_index::detail::sequenced_index::relocate(iterator position,iterator first,iterator last)
```

AST · строки 644–657

```
646 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
647 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
648 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(first)
649 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(last)
650 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(first,*this)
651 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(last,*this)
652 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_RANGE(first,last)
653 Вызывает BOOST_MULTI_INDEX_CHECK_OUTSIDE_RANGE(position,first,last)
654 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
655 Если (position!=last)
655   Вызывает relink( position.get_node(),first.get_node(),last.get_node())
```

<a id="sym-1699693"></a>

## boost::multi_index::detail::sequenced_index::rearrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 660 · function

```
void boost::multi_index::detail::sequenced_index::rearrange(InputIterator first)
```

AST · строки 660–668

```
662 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
663 Объявляет — index_node_type* pos=header();
664 Цикл — for(size_type s=size();s--;)
665   Объявляет — const value_type& v=*first++;
666   Вызывает relink(pos,node_from_value<index_node_type>(&v))
```

<a id="sym-1699694"></a>

## boost::multi_index::detail::sequenced_index::empty_initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 679 · prototype

```
boost::multi_index::detail::sequenced_index::empty_initialize()
```

Вхождение вызова · строки 679–679

```
679 В теле другой функции вызывается empty_initialize(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1699695"></a>

## boost::multi_index::detail::sequenced_index::sequenced_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 682 · function

```
boost::multi_index::detail::sequenced_index::sequenced_index(const sequenced_index<SuperMeta,TagList> & x)
```

Границы Ctags · строки 682–691

```
689 Пустое тело функции.
```

<a id="sym-1699696"></a>

## boost::multi_index::detail::sequenced_index::sequenced_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 693 · function

```
boost::multi_index::detail::sequenced_index::sequenced_index(const sequenced_index<SuperMeta,TagList> & x,do_not_copy_elements_tag)
```

Передаёт управление empty_initialize без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 693–703

```
702 Вызывает empty_initialize()
```

<a id="sym-1699697"></a>

## boost::multi_index::detail::sequenced_index::~sequenced_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 705 · function

```
boost::multi_index::detail::sequenced_index::~sequenced_index()
```

AST · строки 705–708

```
706 Пустое тело функции.
```

<a id="sym-1699698"></a>

## boost::multi_index::detail::sequenced_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 711 · function

```
iterator boost::multi_index::detail::sequenced_index::make_iterator(index_node_type * node)
```

Возвращает результат iterator с аргументами node,&safe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–712

```
712 Возвращает iterator(node,&safe)
```

<a id="sym-1699699"></a>

## boost::multi_index::detail::sequenced_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 713 · function

```
const_iterator boost::multi_index::detail::sequenced_index::make_iterator(index_node_type * node) const
```

AST · строки 713–714

```
714 Возвращает const_iterator(node,const_cast<safe_container*>(&safe))
```

<a id="sym-1699700"></a>

## boost::multi_index::detail::sequenced_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 716 · function

```
iterator boost::multi_index::detail::sequenced_index::make_iterator(index_node_type * node)
```

Возвращает результат iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–716

```
716 Возвращает iterator(node)
```

<a id="sym-1699701"></a>

## boost::multi_index::detail::sequenced_index::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 717 · function

```
const_iterator boost::multi_index::detail::sequenced_index::make_iterator(index_node_type * node) const
```

Возвращает результат const_iterator с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–718

```
718 Возвращает const_iterator(node)
```

<a id="sym-1699702"></a>

## boost::multi_index::detail::sequenced_index::copy_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 721 · function

```
void boost::multi_index::detail::sequenced_index::copy_(const sequenced_index<SuperMeta,TagList> & x,const copy_map_type & map)
```

AST · строки 721–737

```
724 Объявляет — index_node_type* org=x.header();
725 Объявляет — index_node_type* cpy=header();
726 Тело цикла — do
727   Объявляет — index_node_type* next_org=index_node_type::from_impl(org->next());
728   Объявляет — index_node_type* next_cpy=map.find( static_cast<final_node_type*>(next_org));
730   Записывает в cpy->next() значение next_cpy->impl()
731   Записывает в next_cpy->prior() значение cpy->impl()
732   Записывает в org значение next_org
733   Записывает в cpy значение next_cpy
726 Условие продолжения — (org!=x.header())
736 Вызывает super::copy_(x,map)
```

<a id="sym-1699703"></a>

## boost::multi_index::detail::sequenced_index::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 740 · function

```
final_node_type * boost::multi_index::detail::sequenced_index::insert_(value_param_type v,final_node_type * & x,Variant variant)
```

AST · строки 740–746

```
743 Объявляет — final_node_type* res=super::insert_(v,x,variant);
744 Если (res==x)
744   Вызывает link(static_cast<index_node_type*>(x))
745 Возвращает res
```

<a id="sym-1699704"></a>

## boost::multi_index::detail::sequenced_index::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 749 · function

```
final_node_type * boost::multi_index::detail::sequenced_index::insert_(value_param_type v,index_node_type * position,final_node_type * & x,Variant variant)
```

AST · строки 749–756

```
753 Объявляет — final_node_type* res=super::insert_(v,position,x,variant);
754 Если (res==x)
754   Вызывает link(static_cast<index_node_type*>(x))
755 Возвращает res
```

<a id="sym-1699705"></a>

## boost::multi_index::detail::sequenced_index::extract_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 759 · function

```
void boost::multi_index::detail::sequenced_index::extract_(index_node_type * x,Dst dst)
```

AST · строки 759–767

```
761 Вызывает unlink(x)
762 Вызывает super::extract_(x,dst.next())
764 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
765   Вызывает transfer_iterators(dst.get(),x)
```

<a id="sym-1699706"></a>

## boost::multi_index::detail::sequenced_index::delete_all_nodes_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 769 · function

```
void boost::multi_index::detail::sequenced_index::delete_all_nodes_()
```

AST · строки 769–777

```
771 Цикл — for(index_node_type* x=index_node_type::from_impl(header()->next()); x!=header();)
773   Объявляет — index_node_type* y=index_node_type::from_impl(x->next());
774   Вызывает this->final_delete_node_(static_cast<final_node_type*>(x))
775   Записывает в x значение y
```

<a id="sym-1699707"></a>

## boost::multi_index::detail::sequenced_index::clear_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 779 · function

```
void boost::multi_index::detail::sequenced_index::clear_()
```

AST · строки 779–787

```
781 Вызывает super::clear_()
782 Вызывает empty_initialize()
784 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
785   Вызывает safe.detach_dereferenceable_iterators()
```

<a id="sym-1699708"></a>

## boost::multi_index::detail::sequenced_index::swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 790 · function

```
void boost::multi_index::detail::sequenced_index::swap_(sequenced_index<SuperMeta,TagList> & x,BoolConstant swap_allocators)
```

AST · строки 790–798

```
793 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
794   Вызывает safe.swap(x.safe)
797 Вызывает super::swap_(x,swap_allocators)
```

<a id="sym-1699709"></a>

## boost::multi_index::detail::sequenced_index::swap_elements_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 800 · function

```
void boost::multi_index::detail::sequenced_index::swap_elements_(sequenced_index<SuperMeta,TagList> & x)
```

AST · строки 800–807

```
802 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
803   Вызывает safe.swap(x.safe)
806 Вызывает super::swap_elements_(x)
```

<a id="sym-1699710"></a>

## boost::multi_index::detail::sequenced_index::replace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 810 · function

```
bool boost::multi_index::detail::sequenced_index::replace_(value_param_type v,index_node_type * x,Variant variant)
```

Возвращает результат super::replace_ с аргументами v,x,variant. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–813

```
812 Возвращает super::replace_(v,x,variant)
```

<a id="sym-1699711"></a>

## boost::multi_index::detail::sequenced_index::modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 815 · function

```
bool boost::multi_index::detail::sequenced_index::modify_(index_node_type * x)
```

AST с фрагментами · строки 815–839

```
817 Фрагмент с неоднозначным синтаксисом — BOOST_TRY{ if(!super::modify_(x)){ unlink(x)
819 Операция — ;
821 Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SAFE_MODE)
822   Вызывает detach_iterators(x)
825 Возвращает false
```

<a id="sym-1699712"></a>

## boost::multi_index::detail::sequenced_index::modify_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 841 · function

```
bool boost::multi_index::detail::sequenced_index::modify_rollback_(index_node_type * x)
```

Возвращает результат super::modify_rollback_ с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–844

```
843 Возвращает super::modify_rollback_(x)
```

<a id="sym-1699713"></a>

## boost::multi_index::detail::sequenced_index::check_rollback_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 846 · function

```
bool boost::multi_index::detail::sequenced_index::check_rollback_(index_node_type * x) const
```

Возвращает результат super::check_rollback_ с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–849

```
848 Возвращает super::check_rollback_(x)
```

<a id="sym-1699714"></a>

## boost::multi_index::detail::sequenced_index::save_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 855 · function

```
void boost::multi_index::detail::sequenced_index::save_(Archive & ar,const unsigned int version,const index_saver_type & sm) const
```

AST · строки 855–860

```
858 Вызывает sm.save(begin(),end(),ar,version)
859 Вызывает super::save_(ar,version,sm)
```

<a id="sym-1699715"></a>

## boost::multi_index::detail::sequenced_index::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 863 · function

```
void boost::multi_index::detail::sequenced_index::load_(Archive & ar,const unsigned int version,const index_loader_type & lm)
```

AST · строки 863–871

```
866 Вызывает lm.load( ::boost::bind( &sequenced_index::rearranger,this,::boost::arg<1>(),::boost::arg<2>()), ar,version)
870 Вызывает super::load_(ar,version,lm)
```

<a id="sym-1699716"></a>

## boost::multi_index::detail::sequenced_index::invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 877 · function

```
bool boost::multi_index::detail::sequenced_index::invariant_() const
```

AST · строки 877–894

```
879 Если (size()==0||begin()==end())
880   Если (size()!=0||begin()!=end()|| header()->next()!=header()->impl()|| header()->prior()!=header()->impl())
882     Возвращает false
884 Иначе
885   Объявляет — size_type s=0;
886   Цикл — for(const_iterator it=begin(),it_end=end();it!=it_end;++it,++s)
887     Если (it.get_node()->next()->prior()!=it.get_node()->impl())
887       Возвращает false
888     Если (it.get_node()->prior()->next()!=it.get_node()->impl())
888       Возвращает false
890   Если (s!=size())
890     Возвращает false
893 Возвращает super::invariant_()
```

<a id="sym-1699717"></a>

## boost::multi_index::detail::sequenced_index::check_invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 900 · function

```
void boost::multi_index::detail::sequenced_index::check_invariant_() const
```

Передаёт управление this->final_check_invariant_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 900–900

```
900 Вызывает this->final_check_invariant_()
```

<a id="sym-1699718"></a>

## boost::multi_index::detail::sequenced_index::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 904 · function

```
index_node_type * boost::multi_index::detail::sequenced_index::header() const
```

Возвращает результат this->final_header без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–904

```
904 Возвращает this->final_header()
```

<a id="sym-1699719"></a>

## boost::multi_index::detail::sequenced_index::empty_initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 906 · function

```
void boost::multi_index::detail::sequenced_index::empty_initialize()
```

AST · строки 906–909

```
908 Записывает в header()->prior() значение header()->next()=header()->impl()
```

<a id="sym-1699720"></a>

## boost::multi_index::detail::sequenced_index::link

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 911 · function

```
void boost::multi_index::detail::sequenced_index::link(index_node_type * x)
```

AST · строки 911–914

```
913 Вызывает node_impl_type::link(x->impl(),header()->impl())
```

<a id="sym-1699721"></a>

## boost::multi_index::detail::sequenced_index::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 916 · function

```
void boost::multi_index::detail::sequenced_index::unlink(index_node_type * x)
```

AST · строки 916–919

```
918 Вызывает node_impl_type::unlink(x->impl())
```

<a id="sym-1699722"></a>

## boost::multi_index::detail::sequenced_index::relink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 921 · function

```
void boost::multi_index::detail::sequenced_index::relink(index_node_type * position,index_node_type * x)
```

AST · строки 921–924

```
923 Вызывает node_impl_type::relink(position->impl(),x->impl())
```

<a id="sym-1699723"></a>

## boost::multi_index::detail::sequenced_index::relink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 926 · function

```
void boost::multi_index::detail::sequenced_index::relink(index_node_type * position,index_node_type * first,index_node_type * last)
```

AST · строки 926–931

```
929 Вызывает node_impl_type::relink( position->impl(),first->impl(),last->impl())
```

<a id="sym-1699724"></a>

## boost::multi_index::detail::sequenced_index::rearranger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 934 · function

```
void boost::multi_index::detail::sequenced_index::rearranger(index_node_type * position,index_node_type * x)
```

AST · строки 934–939

```
936 Если (!position)
936   Записывает в position значение header()
937 Вызывает index_node_type::increment(position)
938 Если (position!=x)
938   Вызывает relink(position,x)
```

<a id="sym-1699725"></a>

## boost::multi_index::detail::sequenced_index::detach_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 943 · function

```
void boost::multi_index::detail::sequenced_index::detach_iterators(index_node_type * x)
```

AST · строки 943–947

```
945 Объявляет — iterator it=make_iterator(x);
946 Вызывает safe_mode::detach_equivalent_iterators(it)
```

<a id="sym-1699726"></a>

## boost::multi_index::detail::sequenced_index::transfer_iterators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 950 · function

```
void boost::multi_index::detail::sequenced_index::transfer_iterators(Dst & dst,index_node_type * x)
```

AST · строки 950–954

```
952 Объявляет — iterator it=make_iterator(x);
953 Вызывает safe_mode::transfer_equivalent_iterators(dst,it)
```

<a id="sym-1699727"></a>

## boost::multi_index::detail::sequenced_index::assign_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 958 · function

```
void boost::multi_index::detail::sequenced_index::assign_iter(InputIterator first,InputIterator last,mpl::true_)
```

AST · строки 958–963

```
960 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
961 Вызывает clear()
962 Цикл — for(;first!=last;++first)
962   Вызывает this->final_insert_ref_(*first)
```

<a id="sym-1699728"></a>

## boost::multi_index::detail::sequenced_index::assign_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 965 · function

```
void boost::multi_index::detail::sequenced_index::assign_iter(size_type n,value_param_type value,mpl::false_)
```

AST · строки 965–970

```
967 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
968 Вызывает clear()
969 Цикл — for(size_type i=0;i<n;++i)
969   Вызывает push_back(value)
```

<a id="sym-1699729"></a>

## boost::multi_index::detail::sequenced_index::insert_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 973 · function

```
void boost::multi_index::detail::sequenced_index::insert_iter(iterator position,InputIterator first,InputIterator last,mpl::true_)
```

AST · строки 973–984

```
976 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
977 Цикл — for(;first!=last;++first)
978   Объявляет — std::pair<final_node_type*,bool> p= this->final_insert_ref_(*first);
980   Если (p.second&&position.get_node()!=header())
981     Вызывает relink(position.get_node(),p.first)
```

<a id="sym-1699730"></a>

## boost::multi_index::detail::sequenced_index::insert_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 986 · function

```
void boost::multi_index::detail::sequenced_index::insert_iter(iterator position,size_type n,value_param_type x,mpl::false_)
```

AST · строки 986–993

```
989 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
990 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
991 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
992 Цикл — for(size_type i=0;i<n;++i)
992   Вызывает insert(position,x)
```

<a id="sym-1699731"></a>

## boost::multi_index::detail::sequenced_index::emplace_front_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 996 · function

```
std::pair<iterator,bool> boost::multi_index::detail::sequenced_index::emplace_front_impl(BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 996–1000

```
999 Возвращает emplace_impl(begin(),BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
```

<a id="sym-1699732"></a>

## boost::multi_index::detail::sequenced_index::emplace_back_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1003 · function

```
std::pair<iterator,bool> boost::multi_index::detail::sequenced_index::emplace_back_impl(BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1003–1007

```
1006 Возвращает emplace_impl(end(),BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
```

<a id="sym-1699733"></a>

## boost::multi_index::detail::sequenced_index::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1010 · function

```
std::pair<iterator,bool> boost::multi_index::detail::sequenced_index::emplace_impl(iterator position,BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1010–1022

```
1013 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(position)
1014 Вызывает BOOST_MULTI_INDEX_CHECK_IS_OWNER(position,*this)
1015 Операция — BOOST_MULTI_INDEX_SEQ_INDEX_CHECK_INVARIANT
1016 Объявляет — std::pair<final_node_type*,bool> p= this->final_emplace_(BOOST_MULTI_INDEX_FORWARD_PARAM_PACK);
1018 Если (p.second&&position.get_node()!=header())
1019   Вызывает relink(position.get_node(),p.first)
1021 Возвращает std::pair<iterator,bool>(make_iterator(p.first),p.second)
```

<a id="sym-1699734"></a>

## boost::multi_index::detail::sequenced_index::external_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1025 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::sequenced_index::external_splice(iterator position,Index & x,BOOST_DEDUCED_TYPENAME Index::iterator i,boost::true_type)
```

AST · строки 1025–1040

```
1029 Если (get_allocator()==x.get_allocator())
1030   Возвращает external_splice(position,x,i,boost::false_type())
1032 Иначе
1035   Объявляет — std::pair<iterator,bool> p=insert(position,*i);
1036   Если (p.second)
1036     Вызывает x.erase(i)
1037   Возвращает std::pair<final_node_type*,bool>( static_cast<final_node_type*>(p.first.get_node()),p.second)
```

<a id="sym-1699735"></a>

## boost::multi_index::detail::sequenced_index::external_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1043 · function

```
std::pair<final_node_type *,bool> boost::multi_index::detail::sequenced_index::external_splice(iterator position,Index & x,BOOST_DEDUCED_TYPENAME Index::iterator i,boost::false_type)
```

AST · строки 1043–1054

```
1047 Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,x)
1048 Объявляет — std::pair<final_node_type*,bool> p=this->final_transfer_( x,static_cast<final_node_type*>(i.get_node()));
1050 Если (p.second&&position.get_node()!=header())
1051   Вызывает relink(position.get_node(),p.first)
1053 Возвращает p
```

<a id="sym-1699736"></a>

## boost::multi_index::detail::sequenced_index::internal_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1057 · function

```
void boost::multi_index::detail::sequenced_index::internal_splice(iterator position,Iterator first,Iterator last)
```

AST · строки 1057–1063

```
1059 Объявляет — index_node_type* pn=position.get_node();
1060 Цикл с условием — while(first!=last)
1061   Вызывает relink(pn,static_cast<index_node_type*>((first++).get_node()))
```

<a id="sym-1699737"></a>

## boost::multi_index::detail::sequenced_index::internal_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1065 · function

```
void boost::multi_index::detail::sequenced_index::internal_splice(iterator position,iterator first,iterator last)
```

AST · строки 1065–1071

```
1067 Объявляет — index_node_type* pn=position.get_node();
1068 Объявляет — index_node_type* fn=static_cast<index_node_type*>(first.get_node());
1069 Объявляет — index_node_type* ln=static_cast<index_node_type*>(last.get_node());
1070 Если (pn!=ln)
1070   Вызывает relink(pn,fn,ln)
```

<a id="sym-1699738"></a>

## boost::multi_index::detail::sequenced_index::external_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1074 · function

```
void boost::multi_index::detail::sequenced_index::external_splice(iterator position,Index & x,BOOST_DEDUCED_TYPENAME Index::iterator first,BOOST_DEDUCED_TYPENAME Index::iterator last,boost::true_type)
```

AST · строки 1074–1091

```
1080 Если (get_allocator()==x.get_allocator())
1081   Вызывает external_splice(position,x,first,last,boost::false_type())
1083 Иначе
1086   Цикл с условием — while(first!=last)
1087     Если (insert(position,*first).second)
1087       Записывает в first значение x.erase(first)
1088     Иначе
1088       Операция — ++first
```

<a id="sym-1699739"></a>

## boost::multi_index::detail::sequenced_index::external_splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1094 · function

```
void boost::multi_index::detail::sequenced_index::external_splice(iterator position,Index & x,BOOST_DEDUCED_TYPENAME Index::iterator first,BOOST_DEDUCED_TYPENAME Index::iterator last,boost::false_type)
```

AST с фрагментами · строки 1094–1118

```
1100 Вызывает BOOST_MULTI_INDEX_CHECK_EQUAL_ALLOCATORS(*this,x)
1101 Если (position==end())
1102   Вызывает this->final_transfer_range_(x,first,last)
1104 Иначе
1105   Объявляет — iterator first_to_relink=end();
1106   Операция — --first_to_relink
1107   Операция — BOOST_TRY{ this->final_transfer_range_(x,first,last)
1110 Вложенное определение — BOOST_CATCH(...){
1114 Операция — BOOST_CATCH_END ++
1115 Операция — first_to_relink
1116 Вызывает relink(position.get_node(),first_to_relink.get_node(),header())
```

<a id="sym-1699740"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1140 · function

```
bool boost::multi_index::detail::operator ==(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

AST · строки 1140–1145

```
1144 Возвращает x.size()==y.size()&&std::equal(x.begin(),x.end(),y.begin())
```

<a id="sym-1699741"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1151 · function

```
bool boost::multi_index::detail::operator <(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

AST · строки 1151–1156

```
1155 Возвращает std::lexicographical_compare(x.begin(),x.end(),y.begin(),y.end())
```

<a id="sym-1699742"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1162 · function

```
bool boost::multi_index::detail::operator !=(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

AST · строки 1162–1167

```
1166 Возвращает !(x==y)
```

<a id="sym-1699743"></a>

## boost::multi_index::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1173 · function

```
bool boost::multi_index::detail::operator >(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1173–1178

```
1177 Возвращает y<x
```

<a id="sym-1699744"></a>

## boost::multi_index::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1184 · function

```
bool boost::multi_index::detail::operator >=(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

AST · строки 1184–1189

```
1188 Возвращает !(x<y)
```

<a id="sym-1699745"></a>

## boost::multi_index::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1195 · function

```
bool boost::multi_index::detail::operator <=(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

AST · строки 1195–1200

```
1199 Возвращает !(x>y)
```

<a id="sym-1699746"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1205 · function

```
void boost::multi_index::detail::swap(sequenced_index<SuperMeta,TagList> & x,sequenced_index<SuperMeta,TagList> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1205–1210

```
1209 Вызывает x.swap(y)
```

<a id="sym-1699747"></a>

## boost::multi_index::sequenced::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index.hpp, строка 1219 · prototype

```
boost::multi_index::sequenced::BOOST_STATIC_ASSERT(detail::is_tag<TagList>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1699748"></a>

## boost::multi_index::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index_fwd.hpp, строка 31 · prototype

```
bool boost::multi_index::detail::operator ==(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699740)

<a id="sym-1699749"></a>

## boost::multi_index::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index_fwd.hpp, строка 39 · prototype

```
bool boost::multi_index::detail::operator <(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699741)

<a id="sym-1699750"></a>

## boost::multi_index::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index_fwd.hpp, строка 47 · prototype

```
bool boost::multi_index::detail::operator !=(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699742)

<a id="sym-1699751"></a>

## boost::multi_index::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index_fwd.hpp, строка 55 · prototype

```
bool boost::multi_index::detail::operator >(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699743)

<a id="sym-1699752"></a>

## boost::multi_index::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index_fwd.hpp, строка 63 · prototype

```
bool boost::multi_index::detail::operator >=(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699744)

<a id="sym-1699753"></a>

## boost::multi_index::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index_fwd.hpp, строка 71 · prototype

```
bool boost::multi_index::detail::operator <=(const sequenced_index<SuperMeta1,TagList1> & x,const sequenced_index<SuperMeta2,TagList2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699745)

<a id="sym-1699754"></a>

## boost::multi_index::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/sequenced_index_fwd.hpp, строка 76 · prototype

```
void boost::multi_index::detail::swap(sequenced_index<SuperMeta,TagList> & x,sequenced_index<SuperMeta,TagList> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699746)

<a id="sym-1699755"></a>

## boost::multi_index::detail::is_tag::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/tag.hpp, строка 57 · prototype

```
boost::multi_index::detail::is_tag::BOOST_STATIC_CONSTANT(bool,value=(is_base_and_derived<tag_marker,T>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699756"></a>

## boost::multi_index::tag::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index/tag.hpp, строка 79 · prototype

```
boost::multi_index::tag::BOOST_STATIC_ASSERT(detail::no_duplicate_tags<type>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1699757"></a>

## boost::multi_index::multi_index_container::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 170 · prototype

```
boost::multi_index::multi_index_container::BOOST_STATIC_ASSERT(detail::no_duplicate_tags_in_index_list<index_type_list>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Употребления имени в той же области · [строка 429](symbols-1700.md#sym-1699773) · [строка 436](symbols-1700.md#sym-1699774) · [строка 493](symbols-1700.md#sym-1699779) · [строка 509](symbols-1700.md#sym-1699780)

<a id="sym-1699758"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 179 · function

```
boost::multi_index::multi_index_container::multi_index_container()
```

AST · строки 179–185

```
179 Инициализирует — : bfm_allocator(allocator_type()), super(ctor_args_list(),bfm_allocator::member), node_count(0)
184 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
```

<a id="sym-1699759"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 187 · function

```
boost::multi_index::multi_index_container::multi_index_container(const ctor_args_list & args_list,const allocator_type & al=typename mpl::identity<multi_index_container>::type::allocator_type ())
```

AST · строки 187–207

```
197 Инициализирует — : #else const allocator_type& al=allocator_type()): #endif bfm_allocator(al), super(args_list,bfm_allocator::member), node_count(0)
206 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
```

<a id="sym-1699760"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 209 · function

```
boost::multi_index::multi_index_container::multi_index_container(const allocator_type & al)
```

AST · строки 209–215

```
209 Инициализирует — : bfm_allocator(al), super(ctor_args_list(),bfm_allocator::member), node_count(0)
214 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
```

<a id="sym-1699761"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 218 · function

```
boost::multi_index::multi_index_container::multi_index_container(InputIterator first,InputIterator last,const ctor_args_list & args_list=typename mpl::identity<multi_index_container>::type::ctor_args_list (),const allocator_type & al=typename mpl::identity<multi_index_container>::type::allocator_type ())
```

AST с фрагментами · строки 218–255

```
231 Инициализирует — : #else const ctor_args_list& args_list=ctor_args_list(), const allocator_type& al=allocator_type()): #endif bfm_allocator(al), super(args_list,bfm_allocator::member), node_count(0)
241 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
242 Операция — BOOST_TRY{ iterator hint=super::end()
244 Цикл — for(;first!=last;++first)
245   Записывает в hint значение super::make_iterator( insert_ref_(*first,hint.get_node()).first)
247   Операция — ++hint
```

<a id="sym-1699762"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 258 · function

```
boost::multi_index::multi_index_container::multi_index_container(std::initializer_list<Value> list,const ctor_args_list & args_list=ctor_args_list (),const allocator_type & al=allocator_type ())
```

AST с фрагментами · строки 258–282

```
261 Инициализирует — : bfm_allocator(al), super(args_list,bfm_allocator::member), node_count(0)
266 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
267 Операция — BOOST_TRY{ typedef const Value* init_iterator
270 Объявляет — iterator hint=super::end();
271 Цикл — for(init_iterator first=list.begin(),last=list.end(); first!=last;++first)
273   Записывает в hint значение super::make_iterator(insert_(*first,hint.get_node()).first)
274   Операция — ++hint
```

<a id="sym-1699763"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 285 · function

```
boost::multi_index::multi_index_container::multi_index_container(const multi_index_container<Value,IndexSpecifierList,Allocator> & x)
```

AST · строки 285–295

```
286 Инициализирует — : bfm_allocator( node_alloc_traits::select_on_container_copy_construction( x.bfm_allocator::member)), bfm_header(), super(x), node_count(0)
294 Вызывает copy_construct_from(x)
```

<a id="sym-1699764"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 297 · function

```
boost::multi_index::multi_index_container::multi_index_container(BOOST_RV_REF (multi_index_container)x)
```

Границы Ctags · строки 297–306

```
303 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
304 Вызывает BOOST_MULTI_INDEX_CHECK_INVARIANT_OF(x)
305 Вызывает swap_elements_(x)
```

<a id="sym-1699765"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 308 · function

```
boost::multi_index::multi_index_container::multi_index_container(const multi_index_container<Value,IndexSpecifierList,Allocator> & x,const allocator_type & al)
```

AST · строки 308–317

```
310 Инициализирует — : bfm_allocator(al), bfm_header(), super(x), node_count(0)
316 Вызывает copy_construct_from(x)
```

<a id="sym-1699766"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 319 · function

```
boost::multi_index::multi_index_container::multi_index_container(BOOST_RV_REF (multi_index_container)x,const allocator_type & al)
```

Границы Ctags · строки 319–336

```
326 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
327 Вызывает BOOST_MULTI_INDEX_CHECK_INVARIANT_OF(x)
329 Если (al==x.get_allocator())
330   Вызывает swap_elements_(x)
332 Иначе
333   Объявляет — multi_index_container y(x,al,detail::unequal_alloc_move_ctor_tag());
334   Вызывает swap_elements_(y)
```

<a id="sym-1699767"></a>

## boost::multi_index::multi_index_container::~multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 338 · function

```
boost::multi_index::multi_index_container::~multi_index_container()
```

Передаёт управление delete_all_nodes_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает delete_all_nodes_()
```

<a id="sym-1699768"></a>

## boost::multi_index::multi_index_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 348 · function

```
multi_index_container<Value,IndexSpecifierList,Allocator> & boost::multi_index::multi_index_container::operator =(const multi_index_container<Value,IndexSpecifierList,Allocator> & x)
```

Границы Ctags · строки 348–357

```
351 Объявляет — multi_index_container y( x, node_alloc_traits::propagate_on_container_copy_assignment::value? x.get_allocator():this->get_allocator());
355 Вызывает swap_(y,boost::true_type() /* swap_allocators */)
356 Возвращает *this
```

<a id="sym-1699769"></a>

## boost::multi_index::multi_index_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 360 · function

```
multi_index_container<Value,IndexSpecifierList,Allocator> & boost::multi_index::multi_index_container::operator =(BOOST_COPY_ASSIGN_REF (multi_index_container)x)
```

Границы Ctags · строки 360–369

```
363 Объявляет — multi_index_container y( x, node_alloc_traits::propagate_on_container_copy_assignment::value? x.get_allocator():this->get_allocator());
367 Вызывает swap_(y,boost::true_type() /* swap_allocators */)
368 Возвращает *this
```

<a id="sym-1699770"></a>

## boost::multi_index::multi_index_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 371 · function

```
multi_index_container<Value,IndexSpecifierList,Allocator> & boost::multi_index::multi_index_container::operator =(BOOST_RV_REF (multi_index_container)x)
```

Границы Ctags с фрагментами · строки 371–390

```
374 Операция — #include <boost/multi_index/detail/define_if_constexpr_macro.hpp>
376 Вложенное определение — BOOST_MULTI_INDEX_IF_CONSTEXPR(
380 Объявляет — else if(this->get_allocator()==x.get_allocator())
381 Вызывает swap_(x,boost::false_type() /* swap_allocators */)
383 Операция — else{ multi_index_container y(boost::move(x),this->get_allocator())
385 Вызывает swap_(y,boost::false_type() /* swap_allocators */)
```

<a id="sym-1699771"></a>

## boost::multi_index::multi_index_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 393 · function

```
multi_index_container<Value,IndexSpecifierList,Allocator> & boost::multi_index::multi_index_container::operator =(std::initializer_list<Value> list)
```

Границы Ctags · строки 393–408

```
396 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
397 Операция — typedef const Value* init_iterator;
399 Объявляет — multi_index_container x(*this,detail::do_not_copy_elements_tag());
400 Объявляет — iterator hint=x.end();
401 Цикл — for(init_iterator first=list.begin(),last=list.end(); first!=last;++first)
403   Записывает в hint значение x.make_iterator(x.insert_(*first,hint.get_node()).first)
404   Операция — ++hint
406 Вызывает x.swap_elements_(*this)
407 Возвращает *this
```

<a id="sym-1699772"></a>

## boost::multi_index::multi_index_container::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 411 · function

```
allocator_type boost::multi_index::multi_index_container::get_allocator() const
```

Возвращает результат allocator_type с аргументами bfm_allocator::member. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает allocator_type(bfm_allocator::member)
```

<a id="sym-1699773"></a>

## boost::multi_index::multi_index_container::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 427 · function

```
nth_index<N>::type & boost::multi_index::multi_index_container::get()
```

Границы Ctags · строки 427–431

```
429 Вызывает BOOST_STATIC_ASSERT(N>=0&&N<mpl::size<index_type_list>::type::value)
430 Возвращает *this
```

<a id="sym-1699774"></a>

## boost::multi_index::multi_index_container::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 434 · function

```
const typename nth_index<N>::type & boost::multi_index::multi_index_container::get() const
```

Границы Ctags · строки 434–438

```
436 Вызывает BOOST_STATIC_ASSERT(N>=0&&N<mpl::size<index_type_list>::type::value)
437 Возвращает *this
```

<a id="sym-1699775"></a>

## boost::multi_index::multi_index_container::index::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 452 · prototype

```
boost::multi_index::multi_index_container::index::BOOST_STATIC_CONSTANT(bool,index_found=!(is_same<iter,typename mpl::end<index_type_list>::type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699776"></a>

## boost::multi_index::multi_index_container::index::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 454 · prototype

```
boost::multi_index::multi_index_container::index::BOOST_STATIC_ASSERT(index_found)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1699777"></a>

## boost::multi_index::multi_index_container::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 460 · function

```
index<Tag>::type & boost::multi_index::multi_index_container::get()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 460–463

```
462 Возвращает *this
```

<a id="sym-1699778"></a>

## boost::multi_index::multi_index_container::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 466 · function

```
const typename index<Tag>::type & boost::multi_index::multi_index_container::get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 466–469

```
468 Возвращает *this
```

<a id="sym-1699779"></a>

## boost::multi_index::multi_index_container::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 488 · function

```
nth_index_iterator<N>::type boost::multi_index::multi_index_container::project(IteratorType it)
```

AST · строки 488–501

```
490 Операция — typedef typename nth_index<N>::type index_type;
492 Ветка препроцессора — #if !defined(__SUNPRO_CC)||!(__SUNPRO_CC<0x580) /* fails in Sun C++ 5.7 */
493   Вызывает BOOST_STATIC_ASSERT( (mpl::contains<iterator_type_list,IteratorType>::value))
497 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(it)
498 Вызывает BOOST_MULTI_INDEX_CHECK_BELONGS_IN_SOME_INDEX(it,*this)
499 Возвращает index_type::make_iterator( static_cast<final_node_type*>(it.get_node()))
```

<a id="sym-1699780"></a>

## boost::multi_index::multi_index_container::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 504 · function

```
nth_index_const_iterator<N>::type boost::multi_index::multi_index_container::project(IteratorType it) const
```

AST · строки 504–518

```
506 Операция — typedef typename nth_index<N>::type index_type;
508 Ветка препроцессора — #if !defined(__SUNPRO_CC)||!(__SUNPRO_CC<0x580) /* fails in Sun C++ 5.7 */
509   Вызывает BOOST_STATIC_ASSERT(( mpl::contains<iterator_type_list,IteratorType>::value|| mpl::contains<const_iterator_type_list,IteratorType>::value))
514 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(it)
515 Вызывает BOOST_MULTI_INDEX_CHECK_BELONGS_IN_SOME_INDEX(it,*this)
516 Возвращает index_type::make_iterator( static_cast<final_node_type*>(it.get_node()))
```

<a id="sym-1699781"></a>

## boost::multi_index::multi_index_container::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 537 · function

```
index_iterator<Tag>::type boost::multi_index::multi_index_container::project(IteratorType it)
```

AST · строки 537–550

```
539 Операция — typedef typename index<Tag>::type index_type;
541 Ветка препроцессора — #if !defined(__SUNPRO_CC)||!(__SUNPRO_CC<0x580) /* fails in Sun C++ 5.7 */
542   Вызывает BOOST_STATIC_ASSERT( (mpl::contains<iterator_type_list,IteratorType>::value))
546 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(it)
547 Вызывает BOOST_MULTI_INDEX_CHECK_BELONGS_IN_SOME_INDEX(it,*this)
548 Возвращает index_type::make_iterator( static_cast<final_node_type*>(it.get_node()))
```

<a id="sym-1699782"></a>

## boost::multi_index::multi_index_container::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 553 · function

```
index_const_iterator<Tag>::type boost::multi_index::multi_index_container::project(IteratorType it) const
```

AST · строки 553–567

```
555 Операция — typedef typename index<Tag>::type index_type;
557 Ветка препроцессора — #if !defined(__SUNPRO_CC)||!(__SUNPRO_CC<0x580) /* fails in Sun C++ 5.7 */
558   Вызывает BOOST_STATIC_ASSERT(( mpl::contains<iterator_type_list,IteratorType>::value|| mpl::contains<const_iterator_type_list,IteratorType>::value))
563 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(it)
564 Вызывает BOOST_MULTI_INDEX_CHECK_BELONGS_IN_SOME_INDEX(it,*this)
565 Возвращает index_type::make_iterator( static_cast<final_node_type*>(it.get_node()))
```

<a id="sym-1699783"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 574 · function

```
boost::multi_index::multi_index_container::multi_index_container(multi_index_container<Value,IndexSpecifierList,Allocator> & x,const allocator_type & al,detail::unequal_alloc_move_ctor_tag)
```

AST с фрагментами · строки 574–605

```
577 Инициализирует — : bfm_allocator(al), bfm_header(), super(x), node_count(0)
583 Вызывает BOOST_MULTI_INDEX_CHECK_INVARIANT_OF(x)
584 Операция — BOOST_TRY{ copy_map_type map(bfm_allocator::member,x.size(),x.header(),header())
586 Цикл — for(const_iterator it=x.begin(),it_end=x.end();it!=it_end;++it)
587   Вызывает map.move_clone(it.get_node())
589 Вызывает super::copy_(x,map)
590 Вызывает map.release()
591 Записывает в node_count значение x.size()
592 Вызывает x.clear()
```

<a id="sym-1699784"></a>

## boost::multi_index::multi_index_container::multi_index_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 608 · function

```
boost::multi_index::multi_index_container::multi_index_container(const multi_index_container<Value,IndexSpecifierList,Allocator> & x,detail::do_not_copy_elements_tag)
```

AST · строки 608–617

```
610 Инициализирует — : bfm_allocator(x.bfm_allocator::member), bfm_header(), super(x,detail::do_not_copy_elements_tag()), node_count(0)
616 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
```

<a id="sym-1699785"></a>

## boost::multi_index::multi_index_container::copy_construct_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 620 · function

```
void boost::multi_index::multi_index_container::copy_construct_from(const multi_index_container<Value,IndexSpecifierList,Allocator> & x)
```

AST · строки 620–636

```
623 Объявляет — copy_map_type map(bfm_allocator::member,x.size(),x.header(),header());
624 Цикл — for(const_iterator it=x.begin(),it_end=x.end();it!=it_end;++it)
625   Вызывает map.copy_clone(it.get_node())
627 Вызывает super::copy_(x,map)
628 Вызывает map.release()
629 Записывает в node_count значение x.size()
635 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
```

<a id="sym-1699786"></a>

## boost::multi_index::multi_index_container::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 638 · function

```
final_node_type * boost::multi_index::multi_index_container::header() const
```

AST · строки 638–641

```
640 Возвращает &*bfm_header::member
```

<a id="sym-1699787"></a>

## boost::multi_index::multi_index_container::allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 643 · function

```
final_node_type * boost::multi_index::multi_index_container::allocate_node()
```

AST · строки 643–646

```
645 Возвращает &*node_alloc_traits::allocate(bfm_allocator::member,1)
```

<a id="sym-1699788"></a>

## boost::multi_index::multi_index_container::deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 648 · function

```
void boost::multi_index::multi_index_container::deallocate_node(final_node_type * x)
```

AST · строки 648–652

```
650 Вызывает node_alloc_traits::deallocate( bfm_allocator::member,static_cast<node_pointer>(x),1)
```

<a id="sym-1699789"></a>

## boost::multi_index::multi_index_container::construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 654 · function

```
void boost::multi_index::multi_index_container::construct_value(final_node_type * x,const Value & v)
```

AST · строки 654–658

```
656 Вызывает node_alloc_traits::construct( bfm_allocator::member,boost::addressof(x->value()),v)
```

<a id="sym-1699790"></a>

## boost::multi_index::multi_index_container::construct_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 660 · function

```
void boost::multi_index::multi_index_container::construct_value(final_node_type * x,BOOST_RV_REF (Value)v)
```

AST · строки 660–664

```
662 Вызывает node_alloc_traits::construct( bfm_allocator::member,boost::addressof(x->value()),boost::move(v))
```

<a id="sym-1699791"></a>

## boost::multi_index::multi_index_container::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL_EXTRA_ARG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 666 · function

```
boost::multi_index::multi_index_container::BOOST_MULTI_INDEX_OVERLOADS_TO_VARTEMPL_EXTRA_ARG(void,construct_value,vartempl_construct_value_impl,final_node_type *,x)
```

Границы Ctags · строки 666–673

```
671 Вызывает node_alloc_traits::destroy( bfm_allocator::member,boost::addressof(x->value()))
```

<a id="sym-1699792"></a>

## boost::multi_index::multi_index_container::empty_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 675 · function

```
bool boost::multi_index::multi_index_container::empty_() const
```

Результат определяет оператор == для левого операнда node_count и правого операнда 0.

AST · строки 675–678

```
677 Возвращает node_count==0
```

<a id="sym-1699793"></a>

## boost::multi_index::multi_index_container::size_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 680 · function

```
size_type boost::multi_index::multi_index_container::size_() const
```

AST · строки 680–683

```
682 Возвращает node_count
```

<a id="sym-1699794"></a>

## boost::multi_index::multi_index_container::max_size_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 685 · function

```
size_type boost::multi_index::multi_index_container::max_size_() const
```

AST · строки 685–688

```
687 Возвращает static_cast<size_type>(-1)
```

<a id="sym-1699795"></a>

## boost::multi_index::multi_index_container::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 691 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_(const Value & v,Variant variant)
```

AST · строки 691–702

```
693 Объявляет — final_node_type* x=0;
694 Объявляет — final_node_type* res=super::insert_(v,x,variant);
695 Если (res==x)
696   Операция — ++node_count
697   Возвращает std::pair<final_node_type*,bool>(res,true)
699 Иначе
700   Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699796"></a>

## boost::multi_index::multi_index_container::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 704 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_(const Value & v)
```

AST · строки 704–707

```
706 Возвращает insert_(v,detail::lvalue_tag())
```

<a id="sym-1699797"></a>

## boost::multi_index::multi_index_container::insert_rv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 709 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_rv_(const Value & v)
```

AST · строки 709–712

```
711 Возвращает insert_(v,detail::rvalue_tag())
```

<a id="sym-1699798"></a>

## boost::multi_index::multi_index_container::insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 715 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_ref_(T & t)
```

AST с фрагментами · строки 715–743

```
717 Объявляет — final_node_type* x=allocate_node();
718 Операция — BOOST_TRY{ construct_value(x,t)
720 Операция — BOOST_TRY{ final_node_type* res=super::insert_( x->value(),x,detail::emplaced_tag())
723 Если (res==x)
724   Операция — ++node_count
725   Возвращает std::pair<final_node_type*,bool>(res,true)
727 Иначе
728   Вызывает delete_node_(x)
729   Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699799"></a>

## boost::multi_index::multi_index_container::insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 745 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_ref_(const value_type & x)
```

Возвращает результат insert_ с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает insert_(x)
```

<a id="sym-1699800"></a>

## boost::multi_index::multi_index_container::insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 750 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_ref_(value_type & x)
```

Возвращает результат insert_ с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает insert_(x)
```

<a id="sym-1699801"></a>

## boost::multi_index::multi_index_container::insert_nh_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 755 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_nh_(final_node_handle_type & nh)
```

AST · строки 755–769

```
757 Если (!nh)
757   Возвращает std::pair<final_node_type*,bool>(header(),false)
758 Иначе
759   Объявляет — final_node_type* x=nh.node;
760   Объявляет — final_node_type* res=super::insert_( x->value(),x,detail::emplaced_tag());
762   Если (res==x)
763     Вызывает nh.release_node()
764     Операция — ++node_count
765     Возвращает std::pair<final_node_type*,bool>(res,true)
767   Иначе
767     Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699802"></a>

## boost::multi_index::multi_index_container::transfer_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 772 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::transfer_(Index & x,final_node_type * n)
```

AST · строки 772–782

```
774 Объявляет — final_node_type* res=super::insert_(n->value(),n,&super::final(x));
775 Если (res==n)
776   Операция — ++node_count
777   Возвращает std::pair<final_node_type*,bool>(res,true)
779 Иначе
780   Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699803"></a>

## boost::multi_index::multi_index_container::emplace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 785 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::emplace_(BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST с фрагментами · строки 785–814

```
788 Объявляет — final_node_type* x=allocate_node();
789 Операция — BOOST_TRY{ construct_value(x,BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
791 Операция — BOOST_TRY{ final_node_type* res=super::insert_( x->value(),x,detail::emplaced_tag())
794 Если (res==x)
795   Операция — ++node_count
796   Возвращает std::pair<final_node_type*,bool>(res,true)
798 Иначе
799   Вызывает delete_node_(x)
800   Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699804"></a>

## boost::multi_index::multi_index_container::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 817 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_(const Value & v,final_node_type * position,Variant variant)
```

AST · строки 817–829

```
820 Объявляет — final_node_type* x=0;
821 Объявляет — final_node_type* res=super::insert_(v,position,x,variant);
822 Если (res==x)
823   Операция — ++node_count
824   Возвращает std::pair<final_node_type*,bool>(res,true)
826 Иначе
827   Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699805"></a>

## boost::multi_index::multi_index_container::insert_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 831 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_(const Value & v,final_node_type * position)
```

AST · строки 831–835

```
834 Возвращает insert_(v,position,detail::lvalue_tag())
```

<a id="sym-1699806"></a>

## boost::multi_index::multi_index_container::insert_rv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 837 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_rv_(const Value & v,final_node_type * position)
```

AST · строки 837–841

```
840 Возвращает insert_(v,position,detail::rvalue_tag())
```

<a id="sym-1699807"></a>

## boost::multi_index::multi_index_container::insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 844 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_ref_(T & t,final_node_type * position)
```

AST с фрагментами · строки 844–873

```
847 Объявляет — final_node_type* x=allocate_node();
848 Операция — BOOST_TRY{ construct_value(x,t)
850 Операция — BOOST_TRY{ final_node_type* res=super::insert_( x->value(),position,x,detail::emplaced_tag())
853 Если (res==x)
854   Операция — ++node_count
855   Возвращает std::pair<final_node_type*,bool>(res,true)
857 Иначе
858   Вызывает delete_node_(x)
859   Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699808"></a>

## boost::multi_index::multi_index_container::insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 875 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_ref_(const value_type & x,final_node_type * position)
```

Возвращает результат insert_ с аргументами x,position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–879

```
878 Возвращает insert_(x,position)
```

<a id="sym-1699809"></a>

## boost::multi_index::multi_index_container::insert_ref_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 881 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_ref_(value_type & x,final_node_type * position)
```

Возвращает результат insert_ с аргументами x,position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–885

```
884 Возвращает insert_(x,position)
```

<a id="sym-1699810"></a>

## boost::multi_index::multi_index_container::insert_nh_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 887 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::insert_nh_(final_node_handle_type & nh,final_node_type * position)
```

AST · строки 887–902

```
890 Если (!nh)
890   Возвращает std::pair<final_node_type*,bool>(header(),false)
891 Иначе
892   Объявляет — final_node_type* x=nh.node;
893   Объявляет — final_node_type* res=super::insert_( x->value(),position,x,detail::emplaced_tag());
895   Если (res==x)
896     Вызывает nh.release_node()
897     Операция — ++node_count
898     Возвращает std::pair<final_node_type*,bool>(res,true)
900   Иначе
900     Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699811"></a>

## boost::multi_index::multi_index_container::emplace_hint_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 905 · function

```
std::pair<final_node_type *,bool> boost::multi_index::multi_index_container::emplace_hint_(final_node_type * position,BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST с фрагментами · строки 905–935

```
909 Объявляет — final_node_type* x=allocate_node();
910 Операция — BOOST_TRY{ construct_value(x,BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
912 Операция — BOOST_TRY{ final_node_type* res=super::insert_( x->value(),position,x,detail::emplaced_tag())
915 Если (res==x)
916   Операция — ++node_count
917   Возвращает std::pair<final_node_type*,bool>(res,true)
919 Иначе
920   Вызывает delete_node_(x)
921   Возвращает std::pair<final_node_type*,bool>(res,false)
```

<a id="sym-1699812"></a>

## boost::multi_index::multi_index_container::extract_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 937 · function

```
final_node_handle_type boost::multi_index::multi_index_container::extract_(final_node_type * x)
```

AST · строки 937–942

```
939 Операция — --node_count
940 Вызывает super::extract_(x,detail::invalidate_iterators())
941 Возвращает final_node_handle_type(x,get_allocator())
```

<a id="sym-1699813"></a>

## boost::multi_index::multi_index_container::extract_for_transfer_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 945 · function

```
void boost::multi_index::multi_index_container::extract_for_transfer_(final_node_type * x,Dst dst)
```

AST · строки 945–949

```
947 Операция — --node_count
948 Вызывает super::extract_(x,dst)
```

<a id="sym-1699814"></a>

## boost::multi_index::multi_index_container::erase_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 951 · function

```
void boost::multi_index::multi_index_container::erase_(final_node_type * x)
```

AST · строки 951–956

```
953 Операция — --node_count
954 Вызывает super::extract_(x,detail::invalidate_iterators())
955 Вызывает delete_node_(x)
```

<a id="sym-1699815"></a>

## boost::multi_index::multi_index_container::delete_node_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 958 · function

```
void boost::multi_index::multi_index_container::delete_node_(final_node_type * x)
```

AST · строки 958–962

```
960 Вызывает destroy_value(x)
961 Вызывает deallocate_node(x)
```

<a id="sym-1699816"></a>

## boost::multi_index::multi_index_container::delete_all_nodes_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 964 · function

```
void boost::multi_index::multi_index_container::delete_all_nodes_()
```

Передаёт управление super::delete_all_nodes_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 964–967

```
966 Вызывает super::delete_all_nodes_()
```

<a id="sym-1699817"></a>

## boost::multi_index::multi_index_container::clear_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 969 · function

```
void boost::multi_index::multi_index_container::clear_()
```

AST · строки 969–974

```
971 Вызывает delete_all_nodes_()
972 Вызывает super::clear_()
973 Записывает в node_count значение 0
```

<a id="sym-1699818"></a>

## boost::multi_index::multi_index_container::transfer_range_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 977 · function

```
void boost::multi_index::multi_index_container::transfer_range_(Index & x,BOOST_DEDUCED_TYPENAME Index::iterator first,BOOST_DEDUCED_TYPENAME Index::iterator last)
```

AST · строки 977–985

```
982 Цикл с условием — while(first!=last)
983   Вызывает transfer_(x,static_cast<final_node_type*>((first++).get_node()))
```

<a id="sym-1699819"></a>

## boost::multi_index::multi_index_container::swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 987 · function

```
void boost::multi_index::multi_index_container::swap_(multi_index_container<Value,IndexSpecifierList,Allocator> & x)
```

AST · строки 987–993

```
989 Вызывает swap_( x, boost::integral_constant< bool,node_alloc_traits::propagate_on_container_swap::value>())
```

<a id="sym-1699820"></a>

## boost::multi_index::multi_index_container::swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 995 · function

```
void boost::multi_index::multi_index_container::swap_(multi_index_container<Value,IndexSpecifierList,Allocator> & x,boost::true_type swap_allocators)
```

AST · строки 995–1003

```
999 Вызывает detail::adl_swap(bfm_allocator::member,x.bfm_allocator::member)
1000 Вызывает std::swap(bfm_header::member,x.bfm_header::member)
1001 Вызывает super::swap_(x,swap_allocators)
1002 Вызывает std::swap(node_count,x.node_count)
```

<a id="sym-1699821"></a>

## boost::multi_index::multi_index_container::swap_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1005 · function

```
void boost::multi_index::multi_index_container::swap_(multi_index_container<Value,IndexSpecifierList,Allocator> & x,boost::false_type swap_allocators)
```

AST · строки 1005–1012

```
1009 Вызывает std::swap(bfm_header::member,x.bfm_header::member)
1010 Вызывает super::swap_(x,swap_allocators)
1011 Вызывает std::swap(node_count,x.node_count)
```

<a id="sym-1699822"></a>

## boost::multi_index::multi_index_container::swap_elements_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1014 · function

```
void boost::multi_index::multi_index_container::swap_elements_(multi_index_container<Value,IndexSpecifierList,Allocator> & x)
```

AST · строки 1014–1020

```
1017 Вызывает std::swap(bfm_header::member,x.bfm_header::member)
1018 Вызывает super::swap_elements_(x)
1019 Вызывает std::swap(node_count,x.node_count)
```

<a id="sym-1699823"></a>

## boost::multi_index::multi_index_container::replace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1022 · function

```
bool boost::multi_index::multi_index_container::replace_(const Value & k,final_node_type * x)
```

AST · строки 1022–1025

```
1024 Возвращает super::replace_(k,x,detail::lvalue_tag())
```

<a id="sym-1699824"></a>

## boost::multi_index::multi_index_container::replace_rv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1027 · function

```
bool boost::multi_index::multi_index_container::replace_rv_(const Value & k,final_node_type * x)
```

AST · строки 1027–1030

```
1029 Возвращает super::replace_(k,x,detail::rvalue_tag())
```

<a id="sym-1699825"></a>

## boost::multi_index::multi_index_container::modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1033 · function

```
bool boost::multi_index::multi_index_container::modify_(Modifier & mod,final_node_type * x)
```

AST с фрагментами · строки 1033–1058

```
1035 Операция — BOOST_TRY{ mod(const_cast<value_type&>(x->value()))
```

<a id="sym-1699826"></a>

## boost::multi_index::multi_index_container::modify_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1061 · function

```
bool boost::multi_index::multi_index_container::modify_(Modifier & mod,Rollback & back_,final_node_type * x)
```

AST с фрагментами · строки 1061–1103

```
1063 Операция — BOOST_TRY{ mod(const_cast<value_type&>(x->value()))
```

<a id="sym-1699827"></a>

## boost::multi_index::multi_index_container::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1111 · function

```
void boost::multi_index::multi_index_container::serialize(Archive & ar,const unsigned int version)
```

Передаёт управление core::split_member с аргументами ar,*this,version. Сам вызов записан как отдельная инструкция.

AST · строки 1111–1114

```
1113 Вызывает core::split_member(ar,*this,version)
```

<a id="sym-1699828"></a>

## boost::multi_index::multi_index_container::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1120 · function

```
void boost::multi_index::multi_index_container::save(Archive & ar,const unsigned int version) const
```

AST · строки 1120–1138

```
1122 Объявляет — const std::size_t s(size_());
1123 Объявляет — const detail::serialization_version<value_type> value_version;
1124 Операция — ar<<core::make_nvp("count",s)
1125 Операция — ar<<core::make_nvp("value_version",value_version)
1127 Объявляет — index_saver_type sm(bfm_allocator::member,s);
1129 Цикл — for(iterator it=super::begin(),it_end=super::end();it!=it_end;++it)
1130   Вызывает core::save_construct_data_adl( ar,boost::addressof(*it),value_version)
1132   Операция — ar<<serialization::make_nvp("item",*it)
1133   Вызывает sm.add(it.get_node(),ar,version)
1135 Вызывает sm.add_track(header(),ar,version)
1137 Вызывает super::save_(ar,version,sm)
```

<a id="sym-1699829"></a>

## boost::multi_index::multi_index_container::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1141 · function

```
void boost::multi_index::multi_index_container::load(Archive & ar,const unsigned int version)
```

AST · строки 1141–1192

```
1143 Операция — BOOST_MULTI_INDEX_CHECK_INVARIANT
1145 Вызывает clear_()
1146 Объявляет — std::size_t s;
1147 Объявляет — detail::serialization_version<value_type> value_version;
1148 Если (version<1)
1149   Объявляет — std::size_t sz;
1150   Операция — ar>>core::make_nvp("count",sz)
1151   Записывает в s значение static_cast<std::size_t>(sz)
1153 Иначе
1153   Если (version<3)
1154     Ветка препроцессора — #if defined(BOOST_MULTI_INDEX_ENABLE_SERIALIZATION_COMPATIBILITY_V2)
1155       Объявляет — serialization::collection_size_type csz;
1156       Операция — ar>>core::make_nvp("count",csz)
1157       Записывает в s значение static_cast<std::size_t>(csz)
1158       Ветка препроцессора — #else
1159         Операция — ar>>core::make_nvp("count",s)
1162   Иначе
1162     Если (version<4)
1163       Объявляет — unsigned long ul;
1164       Операция — ar>>core::make_nvp("count",ul)
1165       Записывает в s значение static_cast<std::size_t>(ul)
1167     Иначе
1168       Операция — ar>>core::make_nvp("count",s)
1171 Если (version<2)
1172   Записывает в value_version значение 0
1174 Иначе
1175   Операция — ar>>core::make_nvp("value_version",value_version)
1178 Объявляет — index_loader_type lm(bfm_allocator::member,s);
1180 Цикл — for(std::size_t n=0;n<s;++n)
1181   Объявляет — detail::archive_constructed<Value> value("item",ar,value_version);
1182   Объявляет — std::pair<final_node_type*,bool> p=insert_rv_( value.get(),super::end().get_node());
1184   Если (!p.second)
1184     Вызывает throw_exception(detail::bad_archive_exception())
1185   Вызывает ar.reset_object_address( boost::addressof(p.first->value()),boost::addressof(value.get()))
1187   Вызывает lm.add(p.first,ar,version)
1189 Вызывает lm.add_track(header(),ar,version)
1191 Вызывает super::load_(ar,version,lm)
```

<a id="sym-1699830"></a>

## boost::multi_index::multi_index_container::invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1198 · function

```
bool boost::multi_index::multi_index_container::invariant_() const
```

Возвращает результат super::invariant_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1201

```
1200 Возвращает super::invariant_()
```

<a id="sym-1699831"></a>

## boost::multi_index::multi_index_container::check_invariant_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1203 · function

```
void boost::multi_index::multi_index_container::check_invariant_() const
```

AST · строки 1203–1206

```
1205 Вызывает BOOST_MULTI_INDEX_INVARIANT_ASSERT(invariant_())
```

<a id="sym-1699832"></a>

## boost::multi_index::multi_index_container::vartempl_construct_value_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1211 · function

```
void boost::multi_index::multi_index_container::vartempl_construct_value_impl(final_node_type * x,BOOST_MULTI_INDEX_FUNCTION_PARAM_PACK)
```

AST · строки 1211–1217

```
1214 Вызывает node_alloc_traits::construct( bfm_allocator::member,boost::addressof(x->value()), BOOST_MULTI_INDEX_FORWARD_PARAM_PACK)
```

<a id="sym-1699833"></a>

## boost::multi_index::nth_index::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1236 · prototype

```
boost::multi_index::nth_index::BOOST_STATIC_CONSTANT(int,M=mpl::size<typename MultiIndexContainer::index_type_list>::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699834"></a>

## boost::multi_index::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1247 · function

```
nth_index<multi_index_container<Value,IndexSpecifierList,Allocator>,N>::type & boost::multi_index::get(multi_index_container<Value,IndexSpecifierList,Allocator> & m)
```

AST с фрагментами · строки 1247–1265

```
1250 Операция — typedef multi_index_container< Value,IndexSpecifierList,Allocator> multi_index_type;
1252 Операция — typedef typename nth_index< multi_index_container< Value,IndexSpecifierList,Allocator>, N >::type index_type;
1258 Вызывает BOOST_STATIC_ASSERT(N>=0&& N< mpl::size< BOOST_DEDUCED_TYPENAME multi_index_type::index_type_list >::type::value)
1264 Возвращает detail::converter<multi_index_type,index_type>::index(m)
```

<a id="sym-1699835"></a>

## boost::multi_index::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1270 · function

```
const typename nth_index<multi_index_container<Value,IndexSpecifierList,Allocator>,N>::type & boost::multi_index::get(const multi_index_container<Value,IndexSpecifierList,Allocator> & m)
```

AST с фрагментами · строки 1270–1289

```
1274 Операция — typedef multi_index_container< Value,IndexSpecifierList,Allocator> multi_index_type;
1276 Операция — typedef typename nth_index< multi_index_container< Value,IndexSpecifierList,Allocator>, N >::type index_type;
1282 Вызывает BOOST_STATIC_ASSERT(N>=0&& N< mpl::size< BOOST_DEDUCED_TYPENAME multi_index_type::index_type_list >::type::value)
1288 Возвращает detail::converter<multi_index_type,index_type>::index(m)
```

<a id="sym-1699836"></a>

## boost::multi_index::index::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1303 · prototype

```
boost::multi_index::index::BOOST_STATIC_CONSTANT(bool,index_found=!(is_same<iter,typename mpl::end<index_type_list>::type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699837"></a>

## boost::multi_index::index::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1305 · prototype

```
boost::multi_index::index::BOOST_STATIC_ASSERT(index_found)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1699838"></a>

## boost::multi_index::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1315 · function

```
::boost::multi_index::index<multi_index_container<Value,IndexSpecifierList,Allocator>,Tag>::type & boost::multi_index::get(multi_index_container<Value,IndexSpecifierList,Allocator> & m)
```

AST · строки 1315–1327

```
1318 Операция — typedef multi_index_container< Value,IndexSpecifierList,Allocator> multi_index_type;
1320 Операция — typedef typename ::boost::multi_index::index< multi_index_container< Value,IndexSpecifierList,Allocator>, Tag >::type index_type;
1326 Возвращает detail::converter<multi_index_type,index_type>::index(m)
```

<a id="sym-1699839"></a>

## boost::multi_index::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1334 · function

```
const typename::boost::multi_index::index<multi_index_container<Value,IndexSpecifierList,Allocator>,Tag>::type & boost::multi_index::get(const multi_index_container<Value,IndexSpecifierList,Allocator> & m)
```

AST · строки 1334–1347

```
1338 Операция — typedef multi_index_container< Value,IndexSpecifierList,Allocator> multi_index_type;
1340 Операция — typedef typename ::boost::multi_index::index< multi_index_container< Value,IndexSpecifierList,Allocator>, Tag >::type index_type;
1346 Возвращает detail::converter<multi_index_type,index_type>::index(m)
```

<a id="sym-1699840"></a>

## boost::multi_index::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1368 · function

```
nth_index_iterator<multi_index_container<Value,IndexSpecifierList,Allocator>,N>::type boost::multi_index::project(multi_index_container<Value,IndexSpecifierList,Allocator> & m,IteratorType it)
```

AST с фрагментами · строки 1368–1387

```
1372 Операция — typedef multi_index_container< Value,IndexSpecifierList,Allocator> multi_index_type;
1374 Операция — typedef typename nth_index<multi_index_type,N>::type index_type;
1376 Ветка препроцессора — #if !defined(__SUNPRO_CC)||!(__SUNPRO_CC<0x580) /* Sun C++ 5.7 fails */
1377   Вызывает BOOST_STATIC_ASSERT(( mpl::contains< BOOST_DEDUCED_TYPENAME multi_index_type::iterator_type_list, IteratorType>::value))
1383 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(it)
1384 Вызывает BOOST_MULTI_INDEX_CHECK_BELONGS_IN_SOME_INDEX(it,m)
1385 Возвращает detail::converter<multi_index_type,index_type>::iterator( m,static_cast<typename multi_index_type::final_node_type*>(it.get_node()))
```

<a id="sym-1699841"></a>

## boost::multi_index::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1394 · function

```
nth_index_const_iterator<multi_index_container<Value,IndexSpecifierList,Allocator>,N>::type boost::multi_index::project(const multi_index_container<Value,IndexSpecifierList,Allocator> & m,IteratorType it)
```

AST с фрагментами · строки 1394–1416

```
1398 Операция — typedef multi_index_container< Value,IndexSpecifierList,Allocator> multi_index_type;
1400 Операция — typedef typename nth_index<multi_index_type,N>::type index_type;
1402 Ветка препроцессора — #if !defined(__SUNPRO_CC)||!(__SUNPRO_CC<0x580) /* Sun C++ 5.7 fails */
1403   Вызывает BOOST_STATIC_ASSERT(( mpl::contains< BOOST_DEDUCED_TYPENAME multi_index_type::iterator_type_list, IteratorType>::value|| mpl::contains< BOOST_DEDUCED_TYPENAME multi_index_type::const_iterator_type_list, IteratorType>::value))
1412 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(it)
1413 Вызывает BOOST_MULTI_INDEX_CHECK_BELONGS_IN_SOME_INDEX(it,m)
1414 Возвращает detail::converter<multi_index_type,index_type>::const_iterator( m,static_cast<typename multi_index_type::final_node_type*>(it.get_node()))
```

<a id="sym-1699842"></a>

## boost::multi_index::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1439 · function

```
index_iterator<multi_index_container<Value,IndexSpecifierList,Allocator>,Tag>::type boost::multi_index::project(multi_index_container<Value,IndexSpecifierList,Allocator> & m,IteratorType it)
```

AST с фрагментами · строки 1439–1459

```
1443 Операция — typedef multi_index_container< Value,IndexSpecifierList,Allocator> multi_index_type;
1445 Операция — typedef typename ::boost::multi_index::index< multi_index_type,Tag>::type index_type;
1448 Ветка препроцессора — #if !defined(__SUNPRO_CC)||!(__SUNPRO_CC<0x580) /* Sun C++ 5.7 fails */
1449   Вызывает BOOST_STATIC_ASSERT(( mpl::contains< BOOST_DEDUCED_TYPENAME multi_index_type::iterator_type_list, IteratorType>::value))
1455 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(it)
1456 Вызывает BOOST_MULTI_INDEX_CHECK_BELONGS_IN_SOME_INDEX(it,m)
1457 Возвращает detail::converter<multi_index_type,index_type>::iterator( m,static_cast<typename multi_index_type::final_node_type*>(it.get_node()))
```

<a id="sym-1699843"></a>

## boost::multi_index::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1466 · function

```
index_const_iterator<multi_index_container<Value,IndexSpecifierList,Allocator>,Tag>::type boost::multi_index::project(const multi_index_container<Value,IndexSpecifierList,Allocator> & m,IteratorType it)
```

AST с фрагментами · строки 1466–1489

```
1470 Операция — typedef multi_index_container< Value,IndexSpecifierList,Allocator> multi_index_type;
1472 Операция — typedef typename ::boost::multi_index::index< multi_index_type,Tag>::type index_type;
1475 Ветка препроцессора — #if !defined(__SUNPRO_CC)||!(__SUNPRO_CC<0x580) /* Sun C++ 5.7 fails */
1476   Вызывает BOOST_STATIC_ASSERT(( mpl::contains< BOOST_DEDUCED_TYPENAME multi_index_type::iterator_type_list, IteratorType>::value|| mpl::contains< BOOST_DEDUCED_TYPENAME multi_index_type::const_iterator_type_list, IteratorType>::value))
1485 Вызывает BOOST_MULTI_INDEX_CHECK_VALID_ITERATOR(it)
1486 Вызывает BOOST_MULTI_INDEX_CHECK_BELONGS_IN_SOME_INDEX(it,m)
1487 Возвращает detail::converter<multi_index_type,index_type>::const_iterator( m,static_cast<typename multi_index_type::final_node_type*>(it.get_node()))
```

<a id="sym-1699844"></a>

## boost::multi_index::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1497 · function

```
bool boost::multi_index::operator ==(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

AST · строки 1497–1502

```
1501 Возвращает get<0>(x)==get<0>(y)
```

<a id="sym-1699845"></a>

## boost::multi_index::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1508 · function

```
bool boost::multi_index::operator <(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

AST · строки 1508–1513

```
1512 Возвращает get<0>(x)<get<0>(y)
```

<a id="sym-1699846"></a>

## boost::multi_index::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1519 · function

```
bool boost::multi_index::operator !=(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

AST · строки 1519–1524

```
1523 Возвращает get<0>(x)!=get<0>(y)
```

<a id="sym-1699847"></a>

## boost::multi_index::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1530 · function

```
bool boost::multi_index::operator >(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

AST · строки 1530–1535

```
1534 Возвращает get<0>(x)>get<0>(y)
```

<a id="sym-1699848"></a>

## boost::multi_index::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1541 · function

```
bool boost::multi_index::operator >=(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

AST · строки 1541–1546

```
1545 Возвращает get<0>(x)>=get<0>(y)
```

<a id="sym-1699849"></a>

## boost::multi_index::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1552 · function

```
bool boost::multi_index::operator <=(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

AST · строки 1552–1557

```
1556 Возвращает get<0>(x)<=get<0>(y)
```

<a id="sym-1699850"></a>

## boost::multi_index::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1562 · function

```
void boost::multi_index::swap(multi_index_container<Value,IndexSpecifierList,Allocator> & x,multi_index_container<Value,IndexSpecifierList,Allocator> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1562–1567

```
1566 Вызывает x.swap(y)
```

<a id="sym-1699851"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container.hpp, строка 1588 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=4)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1699852"></a>

## boost::multi_index::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container_fwd.hpp, строка 62 · prototype

```
bool boost::multi_index::operator ==(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699844)

<a id="sym-1699853"></a>

## boost::multi_index::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container_fwd.hpp, строка 70 · prototype

```
bool boost::multi_index::operator <(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699845)

<a id="sym-1699854"></a>

## boost::multi_index::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container_fwd.hpp, строка 78 · prototype

```
bool boost::multi_index::operator !=(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699846)

<a id="sym-1699855"></a>

## boost::multi_index::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container_fwd.hpp, строка 86 · prototype

```
bool boost::multi_index::operator >(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699847)

<a id="sym-1699856"></a>

## boost::multi_index::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container_fwd.hpp, строка 94 · prototype

```
bool boost::multi_index::operator >=(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699848)

<a id="sym-1699857"></a>

## boost::multi_index::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container_fwd.hpp, строка 102 · prototype

```
bool boost::multi_index::operator <=(const multi_index_container<Value1,IndexSpecifierList1,Allocator1> & x,const multi_index_container<Value2,IndexSpecifierList2,Allocator2> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699849)

<a id="sym-1699858"></a>

## boost::multi_index::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multi_index_container_fwd.hpp, строка 107 · prototype

```
void boost::multi_index::swap(multi_index_container<Value,IndexSpecifierList,Allocator> & x,multi_index_container<Value,IndexSpecifierList,Allocator> & y)
```

[Разбор связанной реализации](symbols-1700.md#sym-1699850)

<a id="sym-1699859"></a>

## boost::multiprecision::backends::complex_adaptor::real_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 29 · function

```
Backend & boost::multiprecision::backends::complex_adaptor::real_data()
```

Границы Ctags · строки 29–32

```
31 Возвращает m_real
```

<a id="sym-1699860"></a>

## boost::multiprecision::backends::complex_adaptor::real_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 33 · function

```
const Backend & boost::multiprecision::backends::complex_adaptor::real_data() const
```

Границы Ctags · строки 33–36

```
35 Возвращает m_real
```

<a id="sym-1699861"></a>

## boost::multiprecision::backends::complex_adaptor::imag_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 37 · function

```
Backend & boost::multiprecision::backends::complex_adaptor::imag_data()
```

Границы Ctags · строки 37–40

```
39 Возвращает m_imag
```

<a id="sym-1699862"></a>

## boost::multiprecision::backends::complex_adaptor::imag_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 41 · function

```
const Backend & boost::multiprecision::backends::complex_adaptor::imag_data() const
```

Границы Ctags · строки 41–44

```
43 Возвращает m_imag
```

<a id="sym-1699863"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 51 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1699864"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 52 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(const complex_adaptor & o)
```

AST · строки 52–52

```
52 Инициализирует — : m_real(o.real_data()), m_imag(o.imag_data())
52 Пустое тело функции.
```

<a id="sym-1699865"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 54 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(complex_adaptor && o)
```

AST · строки 54–55

```
54 Инициализирует — : m_real(std::move(o.real_data())), m_imag(std::move(o.imag_data()))
55 Пустое тело функции.
```

<a id="sym-1699866"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 56 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(const Backend & val)
```

AST · строки 56–58

```
57 Инициализирует — : m_real(val)
58 Пустое тело функции.
```

<a id="sym-1699867"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 61 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(const T & val,const typename std::enable_if<std::is_convertible<T,Backend>::value>::type * =nullptr)
```

AST · строки 61–63

```
62 Инициализирует — : m_real(val)
63 Пустое тело функции.
```

<a id="sym-1699868"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 65 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(const std::complex<float> & val)
```

AST · строки 65–69

```
67 Записывает в m_real значение (long double)val.real()
68 Записывает в m_imag значение (long double)val.imag()
```

<a id="sym-1699869"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 70 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(const std::complex<double> & val)
```

AST · строки 70–74

```
72 Записывает в m_real значение (long double)val.real()
73 Записывает в m_imag значение (long double)val.imag()
```

<a id="sym-1699870"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 75 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(const std::complex<long double> & val)
```

AST · строки 75–79

```
77 Записывает в m_real значение val.real()
78 Записывает в m_imag значение val.imag()
```

<a id="sym-1699871"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 81 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(const T & a,const U & b,typename std::enable_if<std::is_constructible<Backend,T const &>::value && std::is_constructible<Backend,U const &>::value>::type const * =nullptr)
```

AST · строки 81–82

```
82 Инициализирует — : m_real(a), m_imag(b)
82 Пустое тело функции.
```

<a id="sym-1699872"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 84 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(T && a,const U & b,typename std::enable_if<std::is_constructible<Backend,T>::value && std::is_constructible<Backend,U>::value>::type const * =nullptr)
```

AST · строки 84–85

```
85 Инициализирует — : m_real(static_cast<T&&>(a)), m_imag(b)
85 Пустое тело функции.
```

<a id="sym-1699873"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 87 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(T && a,U && b,typename std::enable_if<std::is_constructible<Backend,T>::value && std::is_constructible<Backend,U>::value>::type const * =nullptr)
```

AST · строки 87–88

```
88 Инициализирует — : m_real(static_cast<T&&>(a)), m_imag(static_cast<U&&>(b))
88 Пустое тело функции.
```

<a id="sym-1699874"></a>

## boost::multiprecision::backends::complex_adaptor::complex_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 90 · function

```
boost::multiprecision::backends::complex_adaptor::complex_adaptor(const T & a,U && b,typename std::enable_if<std::is_constructible<Backend,T>::value && std::is_constructible<Backend,U>::value>::type const * =nullptr)
```

AST · строки 90–91

```
91 Инициализирует — : m_real(a), m_imag(static_cast<U&&>(b))
91 Пустое тело функции.
```

<a id="sym-1699875"></a>

## boost::multiprecision::backends::complex_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 93 · function

```
complex_adaptor & boost::multiprecision::backends::complex_adaptor::operator =(const complex_adaptor & o)
```

Границы Ctags · строки 93–98

```
95 Записывает в m_real значение o.real_data()
96 Записывает в m_imag значение o.imag_data()
97 Возвращает *this
```

<a id="sym-1699876"></a>

## boost::multiprecision::backends::complex_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 100 · function

```
complex_adaptor & boost::multiprecision::backends::complex_adaptor::operator =(complex_adaptor && o)
```

Границы Ctags · строки 100–105

```
102 Записывает в m_real значение std::move(o.real_data())
103 Записывает в m_imag значение std::move(o.imag_data())
104 Возвращает *this
```

<a id="sym-1699877"></a>

## boost::multiprecision::backends::complex_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 107 · function

```
std::enable_if<std::is_assignable<Backend,V>::value,complex_adaptor &>::type boost::multiprecision::backends::complex_adaptor::operator =(const V & v)
```

AST · строки 107–113

```
109 Операция — using ui_type = typename std::tuple_element<0, unsigned_types>::type;
110 Записывает в m_real значение v
111 Записывает в m_imag значение ui_type(0u)
112 Возвращает *this
```

<a id="sym-1699878"></a>

## boost::multiprecision::backends::complex_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 115 · function

```
complex_adaptor & boost::multiprecision::backends::complex_adaptor::operator =(const std::complex<T> & val)
```

Границы Ctags · строки 115–120

```
117 Записывает в m_real значение (long double)val.real()
118 Записывает в m_imag значение (long double)val.imag()
119 Возвращает *this
```

<a id="sym-1699879"></a>

## boost::multiprecision::backends::complex_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 121 · function

```
complex_adaptor & boost::multiprecision::backends::complex_adaptor::operator =(const char * s)
```

Границы Ctags · строки 121–165

```
123 Операция — using ui_type = typename std::tuple_element<0, unsigned_types>::type;
124 Объявляет — ui_type zero = 0u;
126 Объявляет — using default_ops::eval_fpclassify;
128 Если (s && (*s == '('))
130   Объявляет — std::string part;
131   Объявляет — const char* p = ++s;
132   Цикл с условием — while (*p && (*p != ',') && (*p != ')'))
133     Операция — ++p
134   Вызывает part.assign(s, p)
135   Если (part.size())
136     Записывает в real_data() значение part.c_str()
137   Иначе
138     Записывает в real_data() значение zero
139   Записывает в s значение p
140   Если (*p && (*p != ')'))
142     Операция — ++p
143     Цикл с условием — while (*p && (*p != ')'))
144       Операция — ++p
145     Вызывает part.assign(s + 1, p)
147   Иначе
148     Вызывает part.erase()
149   Если (part.size())
150     Записывает в imag_data() значение part.c_str()
151   Иначе
152     Записывает в imag_data() значение zero
154   Если (eval_fpclassify(imag_data()) == static_cast<int>(FP_NAN))
156     Записывает в real_data() значение imag_data()
159 Иначе
161   Записывает в real_data() значение s
162   Записывает в imag_data() значение zero
164 Возвращает *this
```

<a id="sym-1699880"></a>

## boost::multiprecision::backends::complex_adaptor::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 167 · function

```
int boost::multiprecision::backends::complex_adaptor::compare(const complex_adaptor & o) const
```

AST · строки 167–171

```
170 Возвращает (m_real.compare(o.real_data()) == 0) && (m_imag.compare(o.imag_data()) == 0) ? 0 : 1
```

<a id="sym-1699881"></a>

## boost::multiprecision::backends::complex_adaptor::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 173 · function

```
int boost::multiprecision::backends::complex_adaptor::compare(const T & val) const
```

AST · строки 173–177

```
175 Объявляет — using default_ops::eval_is_zero;
176 Возвращает (m_real.compare(val) == 0) && eval_is_zero(m_imag) ? 0 : 1
```

<a id="sym-1699882"></a>

## boost::multiprecision::backends::complex_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 178 · function

```
void boost::multiprecision::backends::complex_adaptor::swap(complex_adaptor & o)
```

AST · строки 178–182

```
180 Вызывает real_data().swap(o.real_data())
181 Вызывает imag_data().swap(o.imag_data())
```

<a id="sym-1699883"></a>

## boost::multiprecision::backends::complex_adaptor::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 183 · function

```
std::string boost::multiprecision::backends::complex_adaptor::str(std::streamsize dig,std::ios_base::fmtflags f) const
```

AST · строки 183–189

```
185 Объявляет — using default_ops::eval_is_zero;
186 Если (eval_is_zero(imag_data()))
187   Возвращает m_real.str(dig, f)
188 Возвращает "(" + m_real.str(dig, f) + "," + m_imag.str(dig, f) + ")"
```

<a id="sym-1699884"></a>

## boost::multiprecision::backends::complex_adaptor::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 190 · function

```
void boost::multiprecision::backends::complex_adaptor::negate()
```

AST · строки 190–194

```
192 Вызывает m_real.negate()
193 Вызывает m_imag.negate()
```

<a id="sym-1699885"></a>

## boost::multiprecision::backends::complex_adaptor::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 199 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::backends::complex_adaptor::default_precision()
```

Возвращает результат Backend::default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает Backend::default_precision()
```

<a id="sym-1699886"></a>

## boost::multiprecision::backends::complex_adaptor::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 203 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::complex_adaptor::default_precision(unsigned digits10)
```

AST · строки 203–207

```
205 Вызывает Backend::default_precision(digits10)
206 Вызывает Backend::thread_default_precision(digits10)
```

<a id="sym-1699887"></a>

## boost::multiprecision::backends::complex_adaptor::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 208 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::backends::complex_adaptor::thread_default_precision()
```

Возвращает результат Backend::thread_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает Backend::thread_default_precision()
```

<a id="sym-1699888"></a>

## boost::multiprecision::backends::complex_adaptor::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 212 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::complex_adaptor::thread_default_precision(unsigned digits10)
```

Передаёт управление Backend::thread_default_precision с аргументами digits10. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает Backend::thread_default_precision(digits10)
```

<a id="sym-1699889"></a>

## boost::multiprecision::backends::complex_adaptor::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 216 · function

```
BOOST_MP_CXX14_CONSTEXPR unsigned boost::multiprecision::backends::complex_adaptor::precision() const
```

Возвращает результат m_real.precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает m_real.precision()
```

<a id="sym-1699890"></a>

## boost::multiprecision::backends::complex_adaptor::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 220 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::complex_adaptor::precision(unsigned digits10)
```

AST · строки 220–224

```
222 Вызывает m_real.precision(digits10)
223 Вызывает m_imag.precision(digits10)
```

<a id="sym-1699891"></a>

## boost::multiprecision::backends::complex_adaptor::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 228 · function

```
variable_precision_options boost::multiprecision::backends::complex_adaptor::default_variable_precision_options()
```

Возвращает результат Backend::default_variable_precision_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает Backend::default_variable_precision_options()
```

<a id="sym-1699892"></a>

## boost::multiprecision::backends::complex_adaptor::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 232 · function

```
variable_precision_options boost::multiprecision::backends::complex_adaptor::thread_default_variable_precision_options()
```

Возвращает результат Backend::thread_default_variable_precision_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает Backend::thread_default_variable_precision_options()
```

<a id="sym-1699893"></a>

## boost::multiprecision::backends::complex_adaptor::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 236 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::complex_adaptor::default_variable_precision_options(variable_precision_options opts)
```

AST · строки 236–240

```
238 Вызывает Backend::default_variable_precision_options(opts)
239 Вызывает Backend::thread_default_variable_precision_options(opts)
```

<a id="sym-1699894"></a>

## boost::multiprecision::backends::complex_adaptor::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 241 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::complex_adaptor::thread_default_variable_precision_options(variable_precision_options opts)
```

Передаёт управление Backend::thread_default_variable_precision_options с аргументами opts. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает Backend::thread_default_variable_precision_options(opts)
```

<a id="sym-1699895"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 248 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_eq(const complex_adaptor<Backend> & a,const T & b)
```

AST · строки 248–251

```
250 Возвращает a.compare(b) == 0
```

<a id="sym-1699896"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 254 · function

```
void boost::multiprecision::backends::eval_add(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & o)
```

AST · строки 254–258

```
256 Вызывает eval_add(result.real_data(), o.real_data())
257 Вызывает eval_add(result.imag_data(), o.imag_data())
```

<a id="sym-1699897"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 260 · function

```
void boost::multiprecision::backends::eval_subtract(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & o)
```

AST · строки 260–264

```
262 Вызывает eval_subtract(result.real_data(), o.real_data())
263 Вызывает eval_subtract(result.imag_data(), o.imag_data())
```

<a id="sym-1699898"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 266 · function

```
void boost::multiprecision::backends::eval_multiply(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & o)
```

AST · строки 266–277

```
268 Объявляет — Backend t1, t2, t3;
269 Вызывает eval_multiply(t1, result.real_data(), o.real_data())
270 Вызывает eval_multiply(t2, result.imag_data(), o.imag_data())
271 Вызывает eval_subtract(t3, t1, t2)
272 Вызывает eval_multiply(t1, result.real_data(), o.imag_data())
273 Вызывает eval_multiply(t2, result.imag_data(), o.real_data())
274 Вызывает eval_add(t1, t2)
275 Записывает в result.real_data() значение std::move(t3)
276 Записывает в result.imag_data() значение std::move(t1)
```

<a id="sym-1699899"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 279 · function

```
void boost::multiprecision::backends::eval_divide(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & z)
```

AST · строки 279–368

```
282 Объявляет — using default_ops::eval_add;
283 Объявляет — using default_ops::eval_divide;
284 Объявляет — using default_ops::eval_fabs;
285 Объявляет — using default_ops::eval_is_zero;
286 Объявляет — using default_ops::eval_multiply;
287 Объявляет — using default_ops::eval_subtract;
288 Объявляет — Backend t1, t2;
294 Объявляет — int a_sign = eval_signbit(result.real_data());
295 Объявляет — int b_sign = eval_signbit(result.imag_data());
296 Объявляет — int c_sign = eval_signbit(z.real_data());
297 Объявляет — int d_sign = eval_signbit(z.imag_data());
299 Если (eval_is_zero(z.imag_data()))
301   Вызывает eval_divide(result.real_data(), z.real_data())
302   Вызывает eval_divide(result.imag_data(), z.real_data())
304 Иначе
306   Вызывает eval_fabs(t1, z.real_data())
307   Вызывает eval_fabs(t2, z.imag_data())
308   Если (t1.compare(t2) < 0)
310     Вызывает eval_divide(t1, z.real_data(), z.imag_data())
311     Вызывает eval_multiply(t2, z.real_data(), t1)
312     Вызывает eval_add(t2, z.imag_data())
313     Объявляет — Backend t_real(result.real_data());
315     Вызывает eval_multiply(result.real_data(), t1)
316     Вызывает eval_add(result.real_data(), result.imag_data())
317     Вызывает eval_divide(result.real_data(), t2)
319     Вызывает eval_multiply(result.imag_data(), t1)
320     Вызывает eval_subtract(result.imag_data(), t_real)
321     Вызывает eval_divide(result.imag_data(), t2)
323   Иначе
325     Вызывает eval_divide(t1, z.imag_data(), z.real_data())
326     Вызывает eval_multiply(t2, z.imag_data(), t1)
327     Вызывает eval_add(t2, z.real_data())
329     Объявляет — Backend r_t(result.real_data());
330     Объявляет — Backend i_t(result.imag_data());
333     Вызывает eval_multiply(result.real_data(), result.imag_data(), t1)
334     Вызывает eval_add(result.real_data(), r_t)
335     Вызывает eval_divide(result.real_data(), t2)
337     Вызывает eval_multiply(result.imag_data(), r_t, t1)
338     Вызывает result.imag_data().negate()
339     Вызывает eval_add(result.imag_data(), i_t)
340     Вызывает eval_divide(result.imag_data(), t2)
354 Если (eval_is_zero(result.real_data()))
356   Объявляет — int r_sign = eval_signbit(result.real_data());
357   Объявляет — int r_required = (a_sign != c_sign) && (b_sign != d_sign);
358   Если (r_required != r_sign)
359     Вызывает result.real_data().negate()
361 Если (eval_is_zero(result.imag_data()))
363   Объявляет — int i_sign = eval_signbit(result.imag_data());
364   Объявляет — int i_required = (b_sign != c_sign) && (a_sign == d_sign);
365   Если (i_required != i_sign)
366     Вызывает result.imag_data().negate()
```

<a id="sym-1699900"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 370 · function

```
std::enable_if<!std::is_same<complex_adaptor<Backend>,T>::value>::type boost::multiprecision::backends::eval_add(complex_adaptor<Backend> & result,const T & scalar)
```

AST · строки 370–374

```
372 Объявляет — using default_ops::eval_add;
373 Вызывает eval_add(result.real_data(), scalar)
```

<a id="sym-1699901"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 376 · function

```
std::enable_if<!std::is_same<complex_adaptor<Backend>,T>::value>::type boost::multiprecision::backends::eval_subtract(complex_adaptor<Backend> & result,const T & scalar)
```

AST · строки 376–380

```
378 Объявляет — using default_ops::eval_subtract;
379 Вызывает eval_subtract(result.real_data(), scalar)
```

<a id="sym-1699902"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 382 · function

```
std::enable_if<!std::is_same<complex_adaptor<Backend>,T>::value>::type boost::multiprecision::backends::eval_multiply(complex_adaptor<Backend> & result,const T & scalar)
```

AST · строки 382–387

```
384 Объявляет — using default_ops::eval_multiply;
385 Вызывает eval_multiply(result.real_data(), scalar)
386 Вызывает eval_multiply(result.imag_data(), scalar)
```

<a id="sym-1699903"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 389 · function

```
std::enable_if<!std::is_same<complex_adaptor<Backend>,T>::value>::type boost::multiprecision::backends::eval_divide(complex_adaptor<Backend> & result,const T & scalar)
```

AST · строки 389–394

```
391 Объявляет — using default_ops::eval_divide;
392 Вызывает eval_divide(result.real_data(), scalar)
393 Вызывает eval_divide(result.imag_data(), scalar)
```

<a id="sym-1699904"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 397 · function

```
std::enable_if<!std::is_same<complex_adaptor<Backend>,T>::value>::type boost::multiprecision::backends::eval_add(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & a,const T & scalar)
```

AST · строки 397–402

```
399 Объявляет — using default_ops::eval_add;
400 Вызывает eval_add(result.real_data(), a.real_data(), scalar)
401 Записывает в result.imag_data() значение a.imag_data()
```

<a id="sym-1699905"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 404 · function

```
std::enable_if<!std::is_same<complex_adaptor<Backend>,T>::value>::type boost::multiprecision::backends::eval_subtract(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & a,const T & scalar)
```

AST · строки 404–409

```
406 Объявляет — using default_ops::eval_subtract;
407 Вызывает eval_subtract(result.real_data(), a.real_data(), scalar)
408 Записывает в result.imag_data() значение a.imag_data()
```

<a id="sym-1699906"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 411 · function

```
std::enable_if<!std::is_same<complex_adaptor<Backend>,T>::value>::type boost::multiprecision::backends::eval_multiply(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & a,const T & scalar)
```

AST · строки 411–416

```
413 Объявляет — using default_ops::eval_multiply;
414 Вызывает eval_multiply(result.real_data(), a.real_data(), scalar)
415 Вызывает eval_multiply(result.imag_data(), a.imag_data(), scalar)
```

<a id="sym-1699907"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 418 · function

```
std::enable_if<!std::is_same<complex_adaptor<Backend>,T>::value>::type boost::multiprecision::backends::eval_divide(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & a,const T & scalar)
```

AST · строки 418–423

```
420 Объявляет — using default_ops::eval_divide;
421 Вызывает eval_divide(result.real_data(), a.real_data(), scalar)
422 Вызывает eval_divide(result.imag_data(), a.imag_data(), scalar)
```

<a id="sym-1699908"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 426 · function

```
bool boost::multiprecision::backends::eval_is_zero(const complex_adaptor<Backend> & val)
```

AST · строки 426–430

```
428 Объявляет — using default_ops::eval_is_zero;
429 Возвращает eval_is_zero(val.real_data()) && eval_is_zero(val.imag_data())
```

<a id="sym-1699909"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 432 · function

```
int boost::multiprecision::backends::eval_get_sign(const complex_adaptor<Backend> &)
```

AST · строки 432–436

```
434 Операция — static_assert(sizeof(Backend) == UINT_MAX, "Complex numbers have no sign bit.");
435 Возвращает 0
```

<a id="sym-1699910"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 439 · function

```
std::enable_if<!boost::multiprecision::detail::is_complex<Result>::value>::type boost::multiprecision::backends::eval_convert_to(Result * result,const complex_adaptor<Backend> & val)
```

AST · строки 439–448

```
441 Объявляет — using default_ops::eval_convert_to;
442 Объявляет — using default_ops::eval_is_zero;
443 Если (!eval_is_zero(val.imag_data()))
445   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
447 Вызывает eval_convert_to(result, val.real_data())
```

<a id="sym-1699911"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 451 · function

```
void boost::multiprecision::backends::assign_components(complex_adaptor<Backend> & result,const T & a,const T & b)
```

AST · строки 451–455

```
453 Записывает в result.real_data() значение a
454 Записывает в result.imag_data() значение b
```

<a id="sym-1699912"></a>

## boost::multiprecision::backends::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 461 · function

```
void boost::multiprecision::backends::eval_sqrt(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & val)
```

AST · строки 461–514

```
468 Объявляет — using default_ops::eval_abs;
469 Объявляет — using default_ops::eval_add;
470 Объявляет — using default_ops::eval_divide;
471 Объявляет — using default_ops::eval_get_sign;
472 Объявляет — using default_ops::eval_is_zero;
474 Если (eval_is_zero(val.imag_data()) && (eval_get_sign(val.real_data()) >= 0))
476   Объявляет — constexpr typename std::tuple_element<0, typename Backend::unsigned_types>::type zero = 0u;
477   Вызывает eval_sqrt(result.real_data(), val.real_data())
478   Записывает в result.imag_data() значение zero
479   Завершает вызов без значения
482 Объявляет — const bool __my_real_part_is_neg(eval_get_sign(val.real_data()) < 0);
484 Объявляет — Backend __my_real_part_fabs(val.real_data());
485 Если (__my_real_part_is_neg)
486   Вызывает __my_real_part_fabs.negate()
488 Объявляет — Backend t, __my_sqrt_part;
489 Вызывает eval_abs(__my_sqrt_part, val)
490 Вызывает eval_add(__my_sqrt_part, __my_real_part_fabs)
491 Вызывает eval_ldexp(t, __my_sqrt_part, -1)
492 Вызывает eval_sqrt(__my_sqrt_part, t)
494 Если (__my_real_part_is_neg == false)
496   Вызывает eval_ldexp(t, __my_sqrt_part, 1)
497   Вызывает eval_divide(result.imag_data(), val.imag_data(), t)
498   Записывает в result.real_data() значение __my_sqrt_part
500 Иначе
502   Объявляет — const bool __my_imag_part_is_neg(eval_get_sign(val.imag_data()) < 0);
504   Объявляет — Backend __my_imag_part_fabs(val.imag_data());
505   Если (__my_imag_part_is_neg)
506     Вызывает __my_imag_part_fabs.negate()
508   Вызывает eval_ldexp(t, __my_sqrt_part, 1)
509   Вызывает eval_divide(result.real_data(), __my_imag_part_fabs, t)
510   Если (__my_imag_part_is_neg)
511     Вызывает __my_sqrt_part.negate()
512   Записывает в result.imag_data() значение __my_sqrt_part
```

<a id="sym-1699913"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 517 · function

```
void boost::multiprecision::backends::eval_abs(Backend & result,const complex_adaptor<Backend> & val)
```

AST · строки 517–524

```
519 Объявляет — Backend t1, t2;
520 Вызывает eval_multiply(t1, val.real_data(), val.real_data())
521 Вызывает eval_multiply(t2, val.imag_data(), val.imag_data())
522 Вызывает eval_add(t1, t2)
523 Вызывает eval_sqrt(result, t1)
```

<a id="sym-1699914"></a>

## boost::multiprecision::backends::eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 527 · function

```
void boost::multiprecision::backends::eval_pow(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & b,const complex_adaptor<Backend> & e)
```

AST · строки 527–572

```
529 Объявляет — using default_ops::eval_acos;
530 Объявляет — using default_ops::eval_cos;
531 Объявляет — using default_ops::eval_exp;
532 Объявляет — using default_ops::eval_get_sign;
533 Объявляет — using default_ops::eval_is_zero;
534 Объявляет — using default_ops::eval_multiply;
535 Объявляет — using default_ops::eval_sin;
537 Если (eval_is_zero(e))
539   Объявляет — typename std::tuple_element<0, typename Backend::unsigned_types>::type one(1);
540   Записывает в result значение one
541   Завершает вызов без значения
543 Иначе
543   Если (eval_is_zero(b))
545     Если (eval_is_zero(e.real_data()))
547       Объявляет — Backend n = std::numeric_limits<number<Backend> >::quiet_NaN().backend();
548       Записывает в result.real_data() значение n
549       Записывает в result.imag_data() значение n
551     Иначе
551       Если (eval_get_sign(e.real_data()) < 0)
553         Объявляет — Backend n = std::numeric_limits<number<Backend> >::infinity().backend();
554         Записывает в result.real_data() значение n
555         Объявляет — typename std::tuple_element<0, typename Backend::unsigned_types>::type zero(0);
556         Если (eval_is_zero(e.imag_data()))
557           Записывает в result.imag_data() значение zero
558         Иначе
559           Записывает в result.imag_data() значение n
561       Иначе
563         Объявляет — typename std::tuple_element<0, typename Backend::unsigned_types>::type zero(0);
564         Записывает в result значение zero
566     Завершает вызов без значения
568 Объявляет — complex_adaptor<Backend> t;
569 Вызывает eval_log(t, b)
570 Вызывает eval_multiply(t, e)
571 Вызывает eval_exp(result, t)
```

<a id="sym-1699915"></a>

## boost::multiprecision::backends::eval_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 575 · function

```
void boost::multiprecision::backends::eval_exp(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 575–600

```
577 Объявляет — using default_ops::eval_cos;
578 Объявляет — using default_ops::eval_exp;
579 Объявляет — using default_ops::eval_is_zero;
580 Объявляет — using default_ops::eval_multiply;
581 Объявляет — using default_ops::eval_sin;
583 Если (eval_is_zero(arg.imag_data()))
585   Вызывает eval_exp(result.real_data(), arg.real_data())
586   Объявляет — typename std::tuple_element<0, typename Backend::unsigned_types>::type zero(0);
587   Записывает в result.imag_data() значение zero
588   Завершает вызов без значения
590 Вызывает eval_cos(result.real_data(), arg.imag_data())
591 Вызывает eval_sin(result.imag_data(), arg.imag_data())
592 Объявляет — Backend e;
593 Вызывает eval_exp(e, arg.real_data())
594 Если (eval_is_zero(result.real_data()))
595   Вызывает eval_multiply(result.imag_data(), e)
596 Иначе
596   Если (eval_is_zero(result.imag_data()))
597     Вызывает eval_multiply(result.real_data(), e)
598   Иначе
599     Вызывает eval_multiply(result, e)
```

<a id="sym-1699916"></a>

## boost::multiprecision::backends::eval_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 603 · function

```
void boost::multiprecision::backends::eval_log(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 603–627

```
605 Объявляет — using default_ops::eval_add;
606 Объявляет — using default_ops::eval_atan2;
607 Объявляет — using default_ops::eval_get_sign;
608 Объявляет — using default_ops::eval_is_zero;
609 Объявляет — using default_ops::eval_log;
610 Объявляет — using default_ops::eval_multiply;
612 Если (eval_is_zero(arg.imag_data()) && (eval_get_sign(arg.real_data()) >= 0))
614   Вызывает eval_log(result.real_data(), arg.real_data())
615   Объявляет — typename std::tuple_element<0, typename Backend::unsigned_types>::type zero(0);
616   Записывает в result.imag_data() значение zero
617   Завершает вызов без значения
620 Объявляет — Backend t1, t2;
621 Вызывает eval_multiply(t1, arg.real_data(), arg.real_data())
622 Вызывает eval_multiply(t2, arg.imag_data(), arg.imag_data())
623 Вызывает eval_add(t1, t2)
624 Вызывает eval_log(t2, t1)
625 Вызывает eval_ldexp(result.real_data(), t2, -1)
626 Вызывает eval_atan2(result.imag_data(), arg.imag_data(), arg.real_data())
```

<a id="sym-1699917"></a>

## boost::multiprecision::backends::eval_log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 630 · function

```
void boost::multiprecision::backends::eval_log10(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 630–643

```
632 Объявляет — using default_ops::eval_divide;
633 Объявляет — using default_ops::eval_log;
635 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
637 Объявляет — Backend ten;
638 Записывает в ten значение ui_type(10)
639 Объявляет — Backend l_ten;
640 Вызывает eval_log(l_ten, ten)
641 Вызывает eval_log(result, arg)
642 Вызывает eval_divide(result, l_ten)
```

<a id="sym-1699918"></a>

## boost::multiprecision::backends::eval_sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 646 · function

```
void boost::multiprecision::backends::eval_sin(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 646–662

```
648 Объявляет — using default_ops::eval_cos;
649 Объявляет — using default_ops::eval_cosh;
650 Объявляет — using default_ops::eval_sin;
651 Объявляет — using default_ops::eval_sinh;
653 Объявляет — Backend t1, t2, t3;
654 Вызывает eval_sin(t1, arg.real_data())
655 Вызывает eval_cosh(t2, arg.imag_data())
656 Вызывает eval_multiply(t3, t1, t2)
658 Вызывает eval_cos(t1, arg.real_data())
659 Вызывает eval_sinh(t2, arg.imag_data())
660 Вызывает eval_multiply(result.imag_data(), t1, t2)
661 Записывает в result.real_data() значение t3
```

<a id="sym-1699919"></a>

## boost::multiprecision::backends::eval_cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 665 · function

```
void boost::multiprecision::backends::eval_cos(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 665–682

```
667 Объявляет — using default_ops::eval_cos;
668 Объявляет — using default_ops::eval_cosh;
669 Объявляет — using default_ops::eval_sin;
670 Объявляет — using default_ops::eval_sinh;
672 Объявляет — Backend t1, t2, t3;
673 Вызывает eval_cos(t1, arg.real_data())
674 Вызывает eval_cosh(t2, arg.imag_data())
675 Вызывает eval_multiply(t3, t1, t2)
677 Вызывает eval_sin(t1, arg.real_data())
678 Вызывает eval_sinh(t2, arg.imag_data())
679 Вызывает eval_multiply(result.imag_data(), t1, t2)
680 Вызывает result.imag_data().negate()
681 Записывает в result.real_data() значение t3
```

<a id="sym-1699920"></a>

## boost::multiprecision::backends::tanh_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 685 · function

```
void boost::multiprecision::backends::tanh_imp(const T & r,const T & i,T & r_result,T & i_result)
```

AST · строки 685–737

```
687 Объявляет — using default_ops::eval_tan;
688 Объявляет — using default_ops::eval_sinh;
689 Объявляет — using default_ops::eval_add;
690 Объявляет — using default_ops::eval_fpclassify;
691 Объявляет — using default_ops::eval_get_sign;
693 Операция — using ui_type = typename std::tuple_element<0, typename T::unsigned_types>::type;
694 Объявляет — ui_type one(1);
702 Объявляет — T t, s, b, d;
703 Вызывает eval_tan(t, i)
704 Вызывает eval_sinh(s, r)
705 Вызывает eval_multiply(d, t, t)
706 Вызывает eval_add(d, one)
707 Вызывает eval_multiply(b, d, s)
708 Вызывает eval_multiply(d, b, s)
709 Вызывает eval_add(d, one)
711 Если (eval_fpclassify(d) == FP_INFINITE)
713   Записывает в r_result значение one
714   Если (eval_get_sign(s) < 0)
715     Вызывает r_result.negate()
719   Объявляет — ui_type zero(0);
720   Записывает в i_result значение zero
721   Если (eval_get_sign(t) < 0)
722     Вызывает i_result.negate()
728 Вызывает eval_divide(i_result, t, d)
732 Вызывает eval_multiply(t, s, s)
733 Вызывает eval_add(t, one)
734 Вызывает eval_sqrt(r_result, t)
735 Вызывает eval_multiply(t, r_result, b)
736 Вызывает eval_divide(r_result, t, d)
```

<a id="sym-1699921"></a>

## boost::multiprecision::backends::eval_tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 740 · function

```
void boost::multiprecision::backends::eval_tanh(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 740–743

```
742 Вызывает tanh_imp(arg.real_data(), arg.imag_data(), result.real_data(), result.imag_data())
```

<a id="sym-1699922"></a>

## boost::multiprecision::backends::eval_tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 745 · function

```
void boost::multiprecision::backends::eval_tan(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 745–751

```
747 Объявляет — Backend t(arg.imag_data());
748 Вызывает t.negate()
749 Вызывает tanh_imp(t, arg.real_data(), result.imag_data(), result.real_data())
750 Вызывает result.imag_data().negate()
```

<a id="sym-1699923"></a>

## boost::multiprecision::backends::eval_asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 754 · function

```
void boost::multiprecision::backends::eval_asin(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 754–772

```
756 Объявляет — using default_ops::eval_add;
757 Объявляет — using default_ops::eval_multiply;
759 Если (eval_is_zero(arg))
761   Записывает в result значение arg
762   Завершает вызов без значения
765 Объявляет — complex_adaptor<Backend> t1, t2;
766 Вызывает assign_components(t1, arg.imag_data(), arg.real_data())
767 Вызывает t1.real_data().negate()
768 Вызывает eval_asinh(t2, t1)
770 Вызывает assign_components(result, t2.imag_data(), t2.real_data())
771 Вызывает result.imag_data().negate()
```

<a id="sym-1699924"></a>

## boost::multiprecision::backends::eval_acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 775 · function

```
void boost::multiprecision::backends::eval_acos(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 775–787

```
777 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
779 Объявляет — using default_ops::eval_asin;
781 Объявляет — Backend half_pi, t1;
782 Записывает в t1 значение static_cast<ui_type>(1u)
783 Вызывает eval_asin(half_pi, t1)
784 Вызывает eval_asin(result, arg)
785 Вызывает result.negate()
786 Вызывает eval_add(result.real_data(), half_pi)
```

<a id="sym-1699925"></a>

## boost::multiprecision::backends::eval_atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 790 · function

```
void boost::multiprecision::backends::eval_atan(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 790–814

```
792 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
793 Объявляет — ui_type one = (ui_type)1u;
795 Объявляет — using default_ops::eval_add;
796 Объявляет — using default_ops::eval_is_zero;
797 Объявляет — using default_ops::eval_log;
798 Объявляет — using default_ops::eval_subtract;
800 Объявляет — complex_adaptor<Backend> __my_z_times_i, t1, t2, t3;
801 Вызывает assign_components(__my_z_times_i, arg.imag_data(), arg.real_data())
802 Вызывает __my_z_times_i.real_data().negate()
804 Вызывает eval_add(t1, __my_z_times_i, one)
805 Вызывает eval_log(t2, t1)
806 Вызывает eval_subtract(t1, one, __my_z_times_i)
807 Вызывает eval_log(t3, t1)
808 Вызывает eval_subtract(t1, t3, t2)
810 Вызывает eval_ldexp(result.real_data(), t1.imag_data(), -1)
811 Вызывает eval_ldexp(result.imag_data(), t1.real_data(), -1)
812 Если (!eval_is_zero(result.real_data()))
813   Вызывает result.real_data().negate()
```

<a id="sym-1699926"></a>

## boost::multiprecision::backends::eval_sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 817 · function

```
void boost::multiprecision::backends::eval_sinh(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 817–833

```
819 Объявляет — using default_ops::eval_cos;
820 Объявляет — using default_ops::eval_cosh;
821 Объявляет — using default_ops::eval_sin;
822 Объявляет — using default_ops::eval_sinh;
824 Объявляет — Backend t1, t2, t3;
825 Вызывает eval_cos(t1, arg.imag_data())
826 Вызывает eval_sinh(t2, arg.real_data())
827 Вызывает eval_multiply(t3, t1, t2)
829 Вызывает eval_cosh(t1, arg.real_data())
830 Вызывает eval_sin(t2, arg.imag_data())
831 Вызывает eval_multiply(result.imag_data(), t1, t2)
832 Записывает в result.real_data() значение t3
```

<a id="sym-1699927"></a>

## boost::multiprecision::backends::eval_cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 836 · function

```
void boost::multiprecision::backends::eval_cosh(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 836–852

```
838 Объявляет — using default_ops::eval_cos;
839 Объявляет — using default_ops::eval_cosh;
840 Объявляет — using default_ops::eval_sin;
841 Объявляет — using default_ops::eval_sinh;
843 Объявляет — Backend t1, t2, t3;
844 Вызывает eval_cos(t1, arg.imag_data())
845 Вызывает eval_cosh(t2, arg.real_data())
846 Вызывает eval_multiply(t3, t1, t2)
848 Вызывает eval_sin(t1, arg.imag_data())
849 Вызывает eval_sinh(t2, arg.real_data())
850 Вызывает eval_multiply(result.imag_data(), t1, t2)
851 Записывает в result.real_data() значение t3
```

<a id="sym-1699928"></a>

## boost::multiprecision::backends::eval_asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 855 · function

```
void boost::multiprecision::backends::eval_asinh(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 855–870

```
857 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
858 Объявляет — ui_type one = (ui_type)1u;
860 Объявляет — using default_ops::eval_add;
861 Объявляет — using default_ops::eval_log;
862 Объявляет — using default_ops::eval_multiply;
864 Объявляет — complex_adaptor<Backend> t1, t2;
865 Вызывает eval_multiply(t1, arg, arg)
866 Вызывает eval_add(t1, one)
867 Вызывает eval_sqrt(t2, t1)
868 Вызывает eval_add(t2, arg)
869 Вызывает eval_log(result, t2)
```

<a id="sym-1699929"></a>

## boost::multiprecision::backends::eval_acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 873 · function

```
void boost::multiprecision::backends::eval_acosh(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 873–895

```
875 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
876 Объявляет — ui_type one = (ui_type)1u;
878 Объявляет — using default_ops::eval_add;
879 Объявляет — using default_ops::eval_divide;
880 Объявляет — using default_ops::eval_log;
881 Объявляет — using default_ops::eval_multiply;
882 Объявляет — using default_ops::eval_subtract;
884 Объявляет — complex_adaptor<Backend> __my_zp(arg);
885 Вызывает eval_add(__my_zp.real_data(), one)
886 Объявляет — complex_adaptor<Backend> __my_zm(arg);
887 Вызывает eval_subtract(__my_zm.real_data(), one)
889 Объявляет — complex_adaptor<Backend> t1, t2;
890 Вызывает eval_divide(t1, __my_zm, __my_zp)
891 Вызывает eval_sqrt(t2, t1)
892 Вызывает eval_multiply(t2, __my_zp)
893 Вызывает eval_add(t2, arg)
894 Вызывает eval_log(result, t2)
```

<a id="sym-1699930"></a>

## boost::multiprecision::backends::eval_atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 898 · function

```
void boost::multiprecision::backends::eval_atanh(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 898–918

```
900 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
901 Объявляет — ui_type one = (ui_type)1u;
903 Объявляет — using default_ops::eval_add;
904 Объявляет — using default_ops::eval_divide;
905 Объявляет — using default_ops::eval_log;
906 Объявляет — using default_ops::eval_multiply;
907 Объявляет — using default_ops::eval_subtract;
909 Объявляет — complex_adaptor<Backend> t1, t2, t3;
910 Вызывает eval_add(t1, arg, one)
911 Вызывает eval_log(t2, t1)
912 Вызывает eval_subtract(t1, one, arg)
913 Вызывает eval_log(t3, t1)
914 Вызывает eval_subtract(t2, t3)
916 Вызывает eval_ldexp(result.real_data(), t2.real_data(), -1)
917 Вызывает eval_ldexp(result.imag_data(), t2.imag_data(), -1)
```

<a id="sym-1699931"></a>

## boost::multiprecision::backends::eval_conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 921 · function

```
void boost::multiprecision::backends::eval_conj(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 921–925

```
923 Записывает в result значение arg
924 Вызывает result.imag_data().negate()
```

<a id="sym-1699932"></a>

## boost::multiprecision::backends::eval_proj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 928 · function

```
void boost::multiprecision::backends::eval_proj(complex_adaptor<Backend> & result,const complex_adaptor<Backend> & arg)
```

AST · строки 928–957

```
930 Объявляет — using default_ops::eval_get_sign;
932 Операция — using ui_type = typename std::tuple_element<0, typename Backend::unsigned_types>::type;
933 Объявляет — ui_type zero = (ui_type)0u;
935 Объявляет — int c1 = eval_fpclassify(arg.real_data());
936 Объявляет — int c2 = eval_fpclassify(arg.imag_data());
937 Если (c1 == FP_INFINITE)
939   Записывает в result.real_data() значение arg.real_data()
940   Если (eval_get_sign(result.real_data()) < 0)
941     Вызывает result.real_data().negate()
942   Записывает в result.imag_data() значение zero
943   Если (eval_get_sign(arg.imag_data()) < 0)
944     Вызывает result.imag_data().negate()
946 Иначе
946   Если (c2 == FP_INFINITE)
948     Записывает в result.real_data() значение arg.imag_data()
949     Если (eval_get_sign(result.real_data()) < 0)
950       Вызывает result.real_data().negate()
951     Записывает в result.imag_data() значение zero
952     Если (eval_get_sign(arg.imag_data()) < 0)
953       Вызывает result.imag_data().negate()
955   Иначе
956     Записывает в result значение arg
```

<a id="sym-1699933"></a>

## boost::multiprecision::backends::eval_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 960 · function

```
void boost::multiprecision::backends::eval_real(Backend & result,const complex_adaptor<Backend> & arg)
```

AST · строки 960–963

```
962 Записывает в result значение arg.real_data()
```

<a id="sym-1699934"></a>

## boost::multiprecision::backends::eval_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 965 · function

```
void boost::multiprecision::backends::eval_imag(Backend & result,const complex_adaptor<Backend> & arg)
```

AST · строки 965–968

```
967 Записывает в result значение arg.imag_data()
```

<a id="sym-1699935"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 971 · function

```
void boost::multiprecision::backends::eval_set_imag(complex_adaptor<Backend> & result,const T & arg)
```

AST · строки 971–974

```
973 Записывает в result.imag_data() значение arg
```

<a id="sym-1699936"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 977 · function

```
void boost::multiprecision::backends::eval_set_real(complex_adaptor<Backend> & result,const T & arg)
```

AST · строки 977–980

```
979 Записывает в result.real_data() значение arg
```

<a id="sym-1699937"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/complex_adaptor.hpp, строка 983 · function

```
std::size_t boost::multiprecision::backends::hash_value(const complex_adaptor<Backend> & val)
```

AST · строки 983–989

```
985 Объявляет — std::size_t result = hash_value(val.real_data());
986 Объявляет — std::size_t result2 = hash_value(val.imag_data());
987 Вызывает boost::multiprecision::detail::hash_combine(result, result2)
988 Возвращает result
```

<a id="sym-1699938"></a>

## boost::multiprecision::concepts::number_backend_float_architype::number_backend_float_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 38 · function

```
boost::multiprecision::concepts::number_backend_float_architype::number_backend_float_architype()
```

AST · строки 38–42

```
40 Записывает в m_value значение 0
41 Операция — std::cout << "Default construct" << std::endl
```

<a id="sym-1699939"></a>

## boost::multiprecision::concepts::number_backend_float_architype::number_backend_float_architype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 43 · function

```
boost::multiprecision::concepts::number_backend_float_architype::number_backend_float_architype(const number_backend_float_architype & o)
```

AST · строки 43–47

```
45 Операция — std::cout << "Copy construct" << std::endl
46 Записывает в m_value значение o.m_value
```

<a id="sym-1699940"></a>

## boost::multiprecision::concepts::number_backend_float_architype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 48 · function

```
number_backend_float_architype & boost::multiprecision::concepts::number_backend_float_architype::operator =(const number_backend_float_architype & o)
```

Границы Ctags · строки 48–53

```
50 Записывает в m_value значение o.m_value
51 Операция — std::cout << "Assignment (" << m_value << ")" << std::endl
52 Возвращает *this
```

<a id="sym-1699941"></a>

## boost::multiprecision::concepts::number_backend_float_architype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 54 · function

```
number_backend_float_architype & boost::multiprecision::concepts::number_backend_float_architype::operator =(unsigned long long i)
```

Границы Ctags · строки 54–59

```
56 Записывает в m_value значение i
57 Операция — std::cout << "UInt Assignment (" << i << ")" << std::endl
58 Возвращает *this
```

<a id="sym-1699942"></a>

## boost::multiprecision::concepts::number_backend_float_architype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 60 · function

```
number_backend_float_architype & boost::multiprecision::concepts::number_backend_float_architype::operator =(long long i)
```

Границы Ctags · строки 60–65

```
62 Записывает в m_value значение i
63 Операция — std::cout << "Int Assignment (" << i << ")" << std::endl
64 Возвращает *this
```

<a id="sym-1699943"></a>

## boost::multiprecision::concepts::number_backend_float_architype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 66 · function

```
number_backend_float_architype & boost::multiprecision::concepts::number_backend_float_architype::operator =(long double d)
```

Границы Ctags · строки 66–71

```
68 Записывает в m_value значение d
69 Операция — std::cout << "long double Assignment (" << d << ")" << std::endl
70 Возвращает *this
```

<a id="sym-1699944"></a>

## boost::multiprecision::concepts::number_backend_float_architype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 72 · function

```
number_backend_float_architype & boost::multiprecision::concepts::number_backend_float_architype::operator =(const char * s)
```

Границы Ctags с фрагментами · строки 72–97

```
74 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
75   Защищённый блок — try
77     Операция — #endif
78     Ветка препроцессора — #ifndef BOOST_MP_STANDALONE
79       Записывает в m_value значение boost::lexical_cast<long double>(s)
80       Ветка препроцессора — #else
81         Записывает в m_value значение std::strtold(s, nullptr)
83         Если (m_value == HUGE_VALL || m_value == 0)
85           Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Value can not be assigned in standalone mode. Please disable and try again."))
88     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
90     Обработчик исключения — catch (const std::exception&)
92       Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("Unable to parse input string: \"") + s + std::string("\" as a valid floating point number.")))
95 Операция — std::cout << "const char* Assignment (" << s << ")" << std::endl
96 Возвращает *this
```

<a id="sym-1699945"></a>

## boost::multiprecision::concepts::number_backend_float_architype::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 98 · function

```
void boost::multiprecision::concepts::number_backend_float_architype::swap(number_backend_float_architype & o)
```

AST · строки 98–102

```
100 Операция — std::cout << "Swapping (" << m_value << " with " << o.m_value << ")" << std::endl
101 Вызывает std::swap(m_value, o.m_value)
```

<a id="sym-1699946"></a>

## boost::multiprecision::concepts::number_backend_float_architype::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 103 · function

```
std::string boost::multiprecision::concepts::number_backend_float_architype::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 103–122

```
105 Объявляет — std::stringstream ss;
106 Вызывает ss.flags(f)
107 Если (digits)
108   Вызывает ss.precision(digits)
109 Иначе
110   Вызывает ss.precision(std::numeric_limits<long double>::digits10 + 3)
111 Объявляет — std::intmax_t i = m_value;
112 Объявляет — std::uintmax_t u = m_value;
113 Если (!(f & std::ios_base::scientific) && m_value == i)
114   Операция — ss << i
115 Иначе
115   Если (!(f & std::ios_base::scientific) && m_value == u)
116     Операция — ss << u
117   Иначе
118     Операция — ss << m_value
119 Объявляет — std::string s = ss.str();
120 Операция — std::cout << "Converting to string (" << s << ")" << std::endl
121 Возвращает s
```

<a id="sym-1699947"></a>

## boost::multiprecision::concepts::number_backend_float_architype::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 123 · function

```
void boost::multiprecision::concepts::number_backend_float_architype::negate()
```

AST · строки 123–127

```
125 Операция — std::cout << "Negating (" << m_value << ")" << std::endl
126 Записывает в m_value значение -m_value
```

<a id="sym-1699948"></a>

## boost::multiprecision::concepts::number_backend_float_architype::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 128 · function

```
int boost::multiprecision::concepts::number_backend_float_architype::compare(const number_backend_float_architype & o) const
```

AST · строки 128–132

```
130 Операция — std::cout << "Comparison" << std::endl
131 Возвращает m_value > o.m_value ? 1 : (m_value < o.m_value ? -1 : 0)
```

<a id="sym-1699949"></a>

## boost::multiprecision::concepts::number_backend_float_architype::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 133 · function

```
int boost::multiprecision::concepts::number_backend_float_architype::compare(long long i) const
```

AST · строки 133–137

```
135 Операция — std::cout << "Comparison with int" << std::endl
136 Возвращает m_value > i ? 1 : (m_value < i ? -1 : 0)
```

<a id="sym-1699950"></a>

## boost::multiprecision::concepts::number_backend_float_architype::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 138 · function

```
int boost::multiprecision::concepts::number_backend_float_architype::compare(unsigned long long i) const
```

AST · строки 138–142

```
140 Операция — std::cout << "Comparison with unsigned" << std::endl
141 Возвращает m_value > i ? 1 : (m_value < i ? -1 : 0)
```

<a id="sym-1699951"></a>

## boost::multiprecision::concepts::number_backend_float_architype::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 143 · function

```
int boost::multiprecision::concepts::number_backend_float_architype::compare(long double d) const
```

AST · строки 143–147

```
145 Операция — std::cout << "Comparison with long double" << std::endl
146 Возвращает m_value > d ? 1 : (m_value < d ? -1 : 0)
```

<a id="sym-1699952"></a>

## boost::multiprecision::concepts::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 151 · function

```
void boost::multiprecision::concepts::eval_add(number_backend_float_architype & result,const number_backend_float_architype & o)
```

AST · строки 151–155

```
153 Операция — std::cout << "Addition (" << result.m_value << " += " << o.m_value << ")" << std::endl
154 Обновляет result.m_value операцией += с o.m_value
```

<a id="sym-1699953"></a>

## boost::multiprecision::concepts::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 156 · function

```
void boost::multiprecision::concepts::eval_subtract(number_backend_float_architype & result,const number_backend_float_architype & o)
```

AST · строки 156–160

```
158 Операция — std::cout << "Subtraction (" << result.m_value << " -= " << o.m_value << ")" << std::endl
159 Обновляет result.m_value операцией -= с o.m_value
```

<a id="sym-1699954"></a>

## boost::multiprecision::concepts::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 161 · function

```
void boost::multiprecision::concepts::eval_multiply(number_backend_float_architype & result,const number_backend_float_architype & o)
```

AST · строки 161–165

```
163 Операция — std::cout << "Multiplication (" << result.m_value << " *= " << o.m_value << ")" << std::endl
164 Обновляет result.m_value операцией *= с o.m_value
```

<a id="sym-1699955"></a>

## boost::multiprecision::concepts::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 166 · function

```
void boost::multiprecision::concepts::eval_divide(number_backend_float_architype & result,const number_backend_float_architype & o)
```

AST · строки 166–170

```
168 Операция — std::cout << "Division (" << result.m_value << " /= " << o.m_value << ")" << std::endl
169 Обновляет result.m_value операцией /= с o.m_value
```

<a id="sym-1699956"></a>

## boost::multiprecision::concepts::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 172 · function

```
void boost::multiprecision::concepts::eval_convert_to(unsigned long long * result,const number_backend_float_architype & val)
```

AST · строки 172–175

```
174 Записывает в *result значение static_cast<unsigned long long>(val.m_value)
```

<a id="sym-1699957"></a>

## boost::multiprecision::concepts::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 176 · function

```
void boost::multiprecision::concepts::eval_convert_to(long long * result,const number_backend_float_architype & val)
```

AST · строки 176–179

```
178 Записывает в *result значение static_cast<long long>(val.m_value)
```

<a id="sym-1699958"></a>

## boost::multiprecision::concepts::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 180 · function

```
void boost::multiprecision::concepts::eval_convert_to(long double * result,number_backend_float_architype & val)
```

AST · строки 180–183

```
182 Записывает в *result значение val.m_value
```

<a id="sym-1699959"></a>

## boost::multiprecision::concepts::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 185 · function

```
void boost::multiprecision::concepts::eval_frexp(number_backend_float_architype & result,const number_backend_float_architype & arg,int * exp)
```

AST · строки 185–188

```
187 Записывает в result значение std::frexp(arg.m_value, exp)
```

<a id="sym-1699960"></a>

## boost::multiprecision::concepts::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 190 · function

```
void boost::multiprecision::concepts::eval_ldexp(number_backend_float_architype & result,const number_backend_float_architype & arg,int exp)
```

AST · строки 190–193

```
192 Записывает в result значение std::ldexp(arg.m_value, exp)
```

<a id="sym-1699961"></a>

## boost::multiprecision::concepts::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 195 · function

```
void boost::multiprecision::concepts::eval_floor(number_backend_float_architype & result,const number_backend_float_architype & arg)
```

AST · строки 195–198

```
197 Записывает в result значение std::floor(arg.m_value)
```

<a id="sym-1699962"></a>

## boost::multiprecision::concepts::eval_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 200 · function

```
void boost::multiprecision::concepts::eval_ceil(number_backend_float_architype & result,const number_backend_float_architype & arg)
```

AST · строки 200–203

```
202 Записывает в result значение std::ceil(arg.m_value)
```

<a id="sym-1699963"></a>

## boost::multiprecision::concepts::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 205 · function

```
void boost::multiprecision::concepts::eval_sqrt(number_backend_float_architype & result,const number_backend_float_architype & arg)
```

AST · строки 205–208

```
207 Записывает в result значение std::sqrt(arg.m_value)
```

<a id="sym-1699964"></a>

## boost::multiprecision::concepts::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 210 · function

```
int boost::multiprecision::concepts::eval_fpclassify(const number_backend_float_architype & arg)
```

Возвращает результат BOOST_MP_FPCLASSIFY с аргументами arg.m_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает BOOST_MP_FPCLASSIFY(arg.m_value)
```

<a id="sym-1699965"></a>

## boost::multiprecision::concepts::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 215 · function

```
std::size_t boost::multiprecision::concepts::hash_value(const number_backend_float_architype & v)
```

AST · строки 215–219

```
217 Объявляет — std::hash<long double> hasher;
218 Возвращает hasher(v.m_value)
```

<a id="sym-1699966"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 240 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 240–240

```
240 Возвращает (base_type::min)()
```

<a id="sym-1699967"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 241 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 241–241

```
241 Возвращает (base_type::max)()
```

<a id="sym-1699968"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 242 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 242–242

```
242 Возвращает -(max)()
```

<a id="sym-1699969"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 243 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат base_type::epsilon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает base_type::epsilon()
```

<a id="sym-1699970"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 244 · function

```
number_type std::numeric_limits::round_error()
```

Возвращает результат base_type::round_error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает base_type::round_error()
```

<a id="sym-1699971"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 245 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат base_type::infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает base_type::infinity()
```

<a id="sym-1699972"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 246 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат base_type::quiet_NaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает base_type::quiet_NaN()
```

<a id="sym-1699973"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 247 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат base_type::signaling_NaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает base_type::signaling_NaN()
```

<a id="sym-1699974"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/concepts/mp_number_archetypes.hpp, строка 248 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат base_type::denorm_min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает base_type::denorm_min()
```

<a id="sym-1699975"></a>

## boost::multiprecision::backends::detail::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 58 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<U>::value,bool>::type boost::multiprecision::backends::detail::is_negative(U)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1699976"></a>

## boost::multiprecision::backends::detail::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 60 · function

```
std::enable_if<!boost::multiprecision::detail::is_unsigned<S>::value,bool>::type boost::multiprecision::backends::detail::is_negative(S s)
```

Результат определяет оператор < для левого операнда s и правого операнда 0.

AST · строки 60–60

```
60 Возвращает s < 0
```

<a id="sym-1699977"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 130 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float()
```

AST · строки 130–130

```
130 Инициализирует — : m_data(), m_exponent(exponent_zero), m_sign(false)
130 Пустое тело функции.
```

<a id="sym-1699978"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 132 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(const cpp_bin_float & o)
```

AST · строки 132–133

```
133 Инициализирует — : m_data(o.m_data), m_exponent(o.m_exponent), m_sign(o.m_sign)
133 Пустое тело функции.
```

<a id="sym-1699979"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 136 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(const cpp_bin_float<D,B,A,E,MinE,MaxE> & o,typename std::enable_if<(bit_count>=cpp_bin_float<D,B,A,E,MinE,MaxE>::bit_count)>::type const * =nullptr)
```

AST · строки 136–139

```
138 Записывает в *this значение o
```

<a id="sym-1699980"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 141 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(const cpp_bin_float<D,B,A,E,MinE,MaxE> & o,typename std::enable_if<!(bit_count>=cpp_bin_float<D,B,A,E,MinE,MaxE>::bit_count)>::type const * =nullptr)
```

AST · строки 141–145

```
142 Инициализирует — : m_exponent(o.exponent()), m_sign(o.sign())
144 Записывает в *this значение o
```

<a id="sym-1699981"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 148 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(cpp_bin_float<D,B,A,E,MinE,MaxE> && o,typename std::enable_if<(bit_count>=cpp_bin_float<D,B,A,E,MinE,MaxE>::bit_count)>::type const * =nullptr)
```

AST · строки 148–151

```
150 Записывает в *this значение std::move(o)
```

<a id="sym-1699982"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 153 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(cpp_bin_float<D,B,A,E,MinE,MaxE> && o,typename std::enable_if<!(bit_count>=cpp_bin_float<D,B,A,E,MinE,MaxE>::bit_count)>::type const * =nullptr)
```

AST · строки 153–157

```
154 Инициализирует — : m_exponent(o.exponent()), m_sign(o.sign())
156 Записывает в *this значение std::move(o)
```

<a id="sym-1699983"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 159 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(const Float & f,typename std::enable_if<detail::is_cpp_bin_float_implicitly_constructible_from_type<Float,static_cast<std::ptrdiff_t> (bit_count)>::value>::type const * =nullptr)
```

AST · строки 159–164

```
161 Инициализирует — : m_data(), m_exponent(0), m_sign(false)
163 Вызывает this->assign_float(f)
```

<a id="sym-1699984"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 167 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(const Float & f,typename std::enable_if<detail::is_cpp_bin_float_explicitly_constructible_from_type<Float,static_cast<std::ptrdiff_t> (bit_count)>::value>::type const * =nullptr)
```

AST · строки 167–172

```
169 Инициализирует — : m_data(), m_exponent(0), m_sign(false)
171 Вызывает this->assign_float(f)
```

<a id="sym-1699985"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 175 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(const Float & f,typename std::enable_if<std::is_same<Float,float128_type>::value && (static_cast<int> (bit_count)>=113)>::type const * =nullptr)
```

AST · строки 175–181

```
178 Инициализирует — : m_data(), m_exponent(0), m_sign(false)
180 Вызывает this->assign_float(f)
```

<a id="sym-1699986"></a>

## boost::multiprecision::backends::cpp_bin_float::cpp_bin_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 183 · function

```
boost::multiprecision::backends::cpp_bin_float::cpp_bin_float(const Float & f,typename std::enable_if<std::is_same<Float,float128_type>::value && (static_cast<int> (bit_count)<113)>::type const * =nullptr)
```

AST · строки 183–189

```
186 Инициализирует — : m_data(), m_exponent(0), m_sign(false)
188 Вызывает this->assign_float(f)
```

<a id="sym-1699987"></a>

## boost::multiprecision::backends::cpp_bin_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 191 · function

```
cpp_bin_float & boost::multiprecision::backends::cpp_bin_float::operator =(const cpp_bin_float & o)
```

Границы Ctags · строки 191–197

```
193 Записывает в m_data значение o.m_data
194 Записывает в m_exponent значение o.m_exponent
195 Записывает в m_sign значение o.m_sign
196 Возвращает *this
```

<a id="sym-1699988"></a>

## boost::multiprecision::backends::cpp_bin_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 200 · function

```
cpp_bin_float & boost::multiprecision::backends::cpp_bin_float::operator =(const cpp_bin_float<Digits,DigitBase,A,E,MinE,MaxE> & o)
```

Границы Ctags · строки 200–225

```
202 Записывает в m_data значение o.bits()
203 Записывает в m_sign значение o.sign()
204 Если (o.exponent() == cpp_bin_float<Digits, DigitBase, A, E, MinE, MaxE>::exponent_zero)
205   Записывает в m_exponent значение exponent_zero
206 Иначе
206   Если (o.exponent() == cpp_bin_float<Digits, DigitBase, A, E, MinE, MaxE>::exponent_nan)
207     Записывает в m_exponent значение exponent_nan
208   Иначе
208     Если (o.exponent() == cpp_bin_float<Digits, DigitBase, A, E, MinE, MaxE>::exponent_infinity)
209       Записывает в m_exponent значение exponent_infinity
210     Иначе
210       Если (o.exponent() > cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent)
213         Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
214         Записывает в bits() значение static_cast<limb_type>(0u)
216       Иначе
216         Если (o.exponent() < cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent)
219           Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
220           Записывает в bits() значение static_cast<limb_type>(0u)
222         Иначе
223           Записывает в m_exponent значение o.exponent()
224 Возвращает *this
```

<a id="sym-1699989"></a>

## boost::multiprecision::backends::cpp_bin_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 228 · function

```
cpp_bin_float & boost::multiprecision::backends::cpp_bin_float::operator =(cpp_bin_float<Digits,DigitBase,A,E,MinE,MaxE> && o)
```

Границы Ctags · строки 228–253

```
230 Записывает в m_data значение std::move(o.bits())
231 Записывает в m_sign значение o.sign()
232 Если (o.exponent() == cpp_bin_float<Digits, DigitBase, A, E, MinE, MaxE>::exponent_zero)
233   Записывает в m_exponent значение exponent_zero
234 Иначе
234   Если (o.exponent() == cpp_bin_float<Digits, DigitBase, A, E, MinE, MaxE>::exponent_nan)
235     Записывает в m_exponent значение exponent_nan
236   Иначе
236     Если (o.exponent() == cpp_bin_float<Digits, DigitBase, A, E, MinE, MaxE>::exponent_infinity)
237       Записывает в m_exponent значение exponent_infinity
238     Иначе
238       Если (o.exponent() > cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::max_exponent)
241         Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_infinity
242         Записывает в bits() значение static_cast<limb_type>(0u)
244       Иначе
244         Если (o.exponent() < cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::min_exponent)
247           Записывает в exponent() значение cpp_bin_float<Digits, DigitBase, Allocator, Exponent, MinE, MaxE>::exponent_zero
248           Записывает в bits() значение static_cast<limb_type>(0u)
250         Иначе
251           Записывает в m_exponent значение o.exponent()
252 Возвращает *this
```

<a id="sym-1699990"></a>

## boost::multiprecision::backends::cpp_bin_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 255 · function

```
cpp_bin_float & boost::multiprecision::backends::cpp_bin_float::operator =(const cpp_bin_float<D,B,A,E,MinE,MaxE> & f)
```

Границы Ctags · строки 255–282

```
257 Выбор ветви — switch (eval_fpclassify(f))
259   Ветка FP_ZERO
260     Записывает в m_data значение limb_type(0)
261     Записывает в m_sign значение f.sign()
262     Записывает в m_exponent значение exponent_zero
263     Выходит из ближайшего цикла или switch — break;
264   Ветка FP_NAN
265     Записывает в m_data значение limb_type(0)
266     Записывает в m_sign значение false
267     Записывает в m_exponent значение exponent_nan
268     Выходит из ближайшего цикла или switch — break;
269     Операция — ;
270   Ветка FP_INFINITE
271     Записывает в m_data значение limb_type(0)
272     Записывает в m_sign значение f.sign()
273     Записывает в m_exponent значение exponent_infinity
274     Выходит из ближайшего цикла или switch — break;
275   Ветка default
276     Объявляет — typename cpp_bin_float<D, B, A, E, MinE, MaxE>::rep_type b(f.bits());
277     Записывает в this->exponent() значение f.exponent() + (E)bit_count - (E)cpp_bin_float<D, B, A, E, MinE, MaxE>::bit_count
278     Записывает в this->sign() значение f.sign()
279     Вызывает copy_and_round(*this, b)
281 Возвращает *this
```

<a id="sym-1699991"></a>

## boost::multiprecision::backends::cpp_bin_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 290 · function

```
std::enable_if<(number_category<Float>::value==number_kind_floating_point)&& ((std::numeric_limits<Float>::radix==2)||(std::is_same<Float,float128_type>::value)),cpp_bin_float &>::type boost::multiprecision::backends::cpp_bin_float::operator =(const Float & f)
```

Возвращает результат assign_float с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–302

```
301 Возвращает assign_float(f)
```

<a id="sym-1699992"></a>

## boost::multiprecision::backends::cpp_bin_float::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 306 · function

```
std::enable_if<std::is_same<Float,float128_type>::value && (std::numeric_limits<Float>::digits> Digits),cpp_bin_float &>::type boost::multiprecision::backends::cpp_bin_float::assign_float(Float f)
```

AST · строки 306–310

```
308 Объявляет — cpp_bin_float<113, DigitBase, Allocator, Exponent, MinExponent, MaxExponent> bf(f);
309 Возвращает *this = bf
```

<a id="sym-1699993"></a>

## boost::multiprecision::backends::cpp_bin_float::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 312 · function

```
std::enable_if<std::is_same<Float,float128_type>::value && (std::numeric_limits<Float>::digits<=Digits),cpp_bin_float &>::type boost::multiprecision::backends::cpp_bin_float::assign_float(Float f)
```

AST · строки 312–375

```
314 Объявляет — using default_ops::eval_add;
315 Операция — using bf_int_type = typename boost::multiprecision::detail::canonical<int, cpp_bin_float>::type;
316 Если (f == 0)
318   Записывает в m_data значение limb_type(0)
319   Записывает в m_sign значение (signbitq(f) > 0)
320   Записывает в m_exponent значение exponent_zero
321   Возвращает *this
323 Иначе
323   Если (isnanq(f))
325     Записывает в m_data значение limb_type(0)
326     Записывает в m_sign значение false
327     Записывает в m_exponent значение exponent_nan
328     Возвращает *this
330   Иначе
330     Если (isinfq(f))
332       Записывает в m_data значение limb_type(0)
333       Записывает в m_sign значение (f < 0)
334       Записывает в m_exponent значение exponent_infinity
335       Возвращает *this
337 Если (f < 0)
339   Записывает в *this значение -f
340   Вызывает this->negate()
341   Возвращает *this
344 Операция — using ui_type = typename std::tuple_element<0, unsigned_types>::type;
345 Записывает в m_data значение static_cast<ui_type>(0u)
346 Записывает в m_sign значение false
347 Записывает в m_exponent значение 0
349 Объявляет — constexpr std::ptrdiff_t bits = static_cast<Exponent>(sizeof(int) * CHAR_BIT - 1) < MaxExponent - 1 ? sizeof(int) * CHAR_BIT - 1 : 3;
350 Объявляет — int e;
351 Записывает в f значение frexpq(f, &e)
352 Цикл с условием — while (f)
354   Записывает в f значение ldexpq(f, bits)
355   Обновляет e операцией -= с bits
356   Объявляет — int ipart = static_cast<int>(truncq(f));
357   Обновляет f операцией -= с ipart
358   Обновляет m_exponent операцией += с bits
359   Объявляет — cpp_bin_float t;
360   Записывает в t значение static_cast<bf_int_type>(ipart)
361   Вызывает eval_add(*this, t)
363 Обновляет m_exponent операцией += с static_cast<Exponent>(e)
364 Если (m_exponent > max_exponent)
366   Записывает в m_exponent значение exponent_infinity
367   Записывает в m_data значение static_cast<ui_type>(0u)
369 Иначе
369   Если (m_exponent < min_exponent)
371     Записывает в m_exponent значение exponent_zero
372     Записывает в m_data значение static_cast<ui_type>(0u)
374 Возвращает *this
```

<a id="sym-1699994"></a>

## boost::multiprecision::backends::cpp_bin_float::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 379 · function

```
boost::multiprecision::backends::cpp_bin_float::assign_float(Float f)
```

AST · строки 379–387

```
385 Объявляет — cpp_bin_float<std::numeric_limits<Float>::digits, DigitBase, Allocator, Exponent, MinExponent, MaxExponent> bf(f);
386 Возвращает *this = bf
```

<a id="sym-1699995"></a>

## boost::multiprecision::backends::cpp_bin_float::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 390 · function

```
boost::multiprecision::backends::cpp_bin_float::assign_float(Float f)
```

AST · строки 390–466

```
396 Объявляет — using std::frexp;
397 Объявляет — using std::ldexp;
398 Объявляет — using std::signbit;
399 Объявляет — using default_ops::eval_add;
400 Операция — using bf_int_type = typename boost::multiprecision::detail::canonical<int, cpp_bin_float>::type;
402 Выбор ветви — switch (BOOST_MP_FPCLASSIFY(f))
404   Ветка FP_ZERO
405     Записывает в m_data значение limb_type(0)
406     Записывает в m_sign значение ((signbit)(f))
407     Записывает в m_exponent значение exponent_zero
408     Возвращает *this
409   Ветка FP_NAN
410     Записывает в m_data значение limb_type(0)
411     Записывает в m_sign значение false
412     Записывает в m_exponent значение exponent_nan
413     Возвращает *this
414   Ветка FP_INFINITE
415     Записывает в m_data значение limb_type(0)
416     Записывает в m_sign значение (f < 0)
417     Записывает в m_exponent значение exponent_infinity
418     Возвращает *this
419   Ветка default
420     Выходит из ближайшего цикла или switch — break;
422 Если (f < 0)
424   Записывает в *this значение -f
425   Вызывает this->negate()
426   Возвращает *this
429 Операция — using ui_type = typename std::tuple_element<0, unsigned_types>::type;
430 Записывает в m_data значение static_cast<ui_type>(0u)
431 Записывает в m_sign значение false
432 Записывает в m_exponent значение 0
440 Объявляет — constexpr std::ptrdiff_t bits = static_cast<std::ptrdiff_t>(sizeof(int) * CHAR_BIT - 1) < static_cast<std::ptrdiff_t>(MaxExponent - 1) ? static_cast<std::ptrdiff_t>(sizeof(int) * CHAR_BIT - 1) : 3;
441 Объявляет — int e;
442 Записывает в f значение frexp(f, &e)
443 Цикл с условием — while (f != static_cast<Float>(0.0F))
445   Записывает в f значение ldexp(f, bits)
446   Обновляет e операцией -= с static_cast<int>(bits)
447   Объявляет — int ipart = boost::multiprecision::detail::itrunc(f);
448   Обновляет f операцией -= с static_cast<Float>(ipart)
449   Обновляет m_exponent операцией += с static_cast<exponent_type>(bits)
450   Объявляет — cpp_bin_float t;
451   Записывает в t значение static_cast<bf_int_type>(ipart)
452   Вызывает eval_add(*this, t)
454 Обновляет m_exponent операцией += с static_cast<Exponent>(e)
455 Если (m_exponent > max_exponent)
457   Записывает в m_exponent значение exponent_infinity
458   Записывает в m_data значение static_cast<ui_type>(0u)
460 Иначе
460   Если (m_exponent < min_exponent)
462     Записывает в m_exponent значение exponent_zero
463     Записывает в m_data значение static_cast<ui_type>(0u)
465 Возвращает *this
```

<a id="sym-1699996"></a>

## boost::multiprecision::backends::cpp_bin_float::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 472 · function

```
std::enable_if<(number_category<Float>::value==number_kind_floating_point)&&!std::is_floating_point<Float>::value && (number_category<Float>::value==number_kind_floating_point),cpp_bin_float &>::type boost::multiprecision::backends::cpp_bin_float::assign_float(Float f)
```

AST · строки 472–543

```
474 Объявляет — using default_ops::eval_add;
475 Объявляет — using default_ops::eval_convert_to;
476 Объявляет — using default_ops::eval_get_sign;
477 Объявляет — using default_ops::eval_subtract;
479 Операция — using f_int_type = typename boost::multiprecision::detail::canonical<int, Float>::type ;
480 Операция — using bf_int_type = typename boost::multiprecision::detail::canonical<int, cpp_bin_float>::type;
482 Выбор ветви — switch (eval_fpclassify(f))
484   Ветка FP_ZERO
485     Записывает в m_data значение limb_type(0)
486     Записывает в m_sign значение (eval_get_sign(f) > 0)
487     Записывает в m_exponent значение exponent_zero
488     Возвращает *this
489   Ветка FP_NAN
490     Записывает в m_data значение limb_type(0)
491     Записывает в m_sign значение false
492     Записывает в m_exponent значение exponent_nan
493     Возвращает *this
494   Ветка FP_INFINITE
495     Записывает в m_data значение limb_type(0)
496     Записывает в m_sign значение eval_get_sign(f) < 0
497     Записывает в m_exponent значение exponent_infinity
498     Возвращает *this
499   Ветка default
500     Выходит из ближайшего цикла или switch — break;
502 Если (eval_get_sign(f) < 0)
504   Вызывает f.negate()
505   Вызывает assign_float(f)
506   Вызывает this->negate()
507   Возвращает *this
510 Операция — using ui_type = typename std::tuple_element<0, unsigned_types>::type;
511 Записывает в m_data значение static_cast<ui_type>(0u)
512 Записывает в m_sign значение false
513 Записывает в m_exponent значение 0
515 Объявляет — constexpr std::ptrdiff_t bits = sizeof(int) * CHAR_BIT - 1;
516 Объявляет — int e;
517 Вызывает eval_frexp(f, f, &e)
518 Цикл с условием — while (eval_get_sign(f) != 0)
520   Вызывает eval_ldexp(f, f, bits)
521   Обновляет e операцией -= с bits
522   Объявляет — int ipart;
523   Вызывает eval_convert_to(&ipart, f)
524   Вызывает eval_subtract(f, static_cast<f_int_type>(ipart))
525   Обновляет m_exponent операцией += с bits
526   Вызывает eval_add(*this, static_cast<bf_int_type>(ipart))
528 Обновляет m_exponent операцией += с e
529 Если (m_exponent > max_exponent)
530   Записывает в m_exponent значение exponent_infinity
531 Если (m_exponent < min_exponent)
533   Записывает в m_data значение limb_type(0u)
534   Записывает в m_exponent значение exponent_zero
535   Записывает в m_sign значение (eval_get_sign(f) > 0)
537 Иначе
537   Если (eval_get_sign(m_data) == 0)
539     Записывает в m_exponent значение exponent_zero
540     Записывает в m_sign значение (eval_get_sign(f) > 0)
542 Возвращает *this
```

<a id="sym-1699997"></a>

## boost::multiprecision::backends::cpp_bin_float::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 545 · function

```
cpp_bin_float & boost::multiprecision::backends::cpp_bin_float::assign_float(const number<B,et> & f)
```

Границы Ctags · строки 545–548

```
547 Возвращает assign_float(f.backend())
```

<a id="sym-1699998"></a>

## boost::multiprecision::backends::cpp_bin_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 551 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<I>::value,cpp_bin_float &>::type boost::multiprecision::backends::cpp_bin_float::operator =(const I & i)
```

AST · строки 551–586

```
553 Объявляет — using default_ops::eval_bit_test;
554 Если (!i)
556   Записывает в m_data значение static_cast<limb_type>(0)
557   Записывает в m_exponent значение exponent_zero
558   Записывает в m_sign значение false
560 Иначе
562   Операция — using ui_type = typename boost::multiprecision::detail::make_unsigned<I>::type ;
563   Объявляет — ui_type fi = static_cast<ui_type>(boost::multiprecision::detail::unsigned_abs(i));
564   Операция — using ar_type = typename boost::multiprecision::detail::canonical<ui_type, rep_type>::type;
565   Записывает в m_data значение static_cast<ar_type>(fi)
566   Объявляет — std::size_t shift = msb(fi);
567   Если (shift > max_exponent)
569     Записывает в m_exponent значение exponent_infinity
570     Записывает в m_data значение static_cast<limb_type>(0)
572   Иначе
572     Если (shift >= bit_count)
574       Записывает в m_exponent значение static_cast<Exponent>(shift)
575       Записывает в m_data значение static_cast<ar_type>(fi >> (shift + 1 - bit_count))
577     Иначе
579       Записывает в m_exponent значение static_cast<Exponent>(shift)
580       Вызывает eval_left_shift(m_data, bit_count - shift - 1)
582   Вызывает BOOST_MP_ASSERT((m_exponent == exponent_infinity) || eval_bit_test(m_data, bit_count - 1))
583   Записывает в m_sign значение detail::is_negative(i)
585 Возвращает *this
```

<a id="sym-1699999"></a>

## boost::multiprecision::backends::cpp_bin_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 588 · prototype

```
cpp_bin_float & boost::multiprecision::backends::cpp_bin_float::operator =(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1700000"></a>

## boost::multiprecision::backends::cpp_bin_float::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/cpp_bin_float.hpp, строка 590 · function

```
void boost::multiprecision::backends::cpp_bin_float::swap(cpp_bin_float & o)
```

AST · строки 590–595

```
592 Вызывает m_data.swap(o.m_data)
593 Вызывает std::swap(m_exponent, o.m_exponent)
594 Вызывает std::swap(m_sign, o.m_sign)
```

