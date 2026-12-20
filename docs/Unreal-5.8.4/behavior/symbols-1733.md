# Записи 1732001–1733000

[По модулям](README.md) · [Предыдущий том](symbols-1732.md) · [Следующий том](symbols-1734.md)

<a id="sym-1732001"></a>

## boost::dynamic_property_map::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 64 · prototype

```
std::string boost::dynamic_property_map::get_string(const any & key)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1732002"></a>

## boost::dynamic_property_map::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 65 · prototype

```
void boost::dynamic_property_map::put(const any & key,const any & value)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1732003"></a>

## boost::dynamic_property_map::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 66 · prototype

```
const std::type_info & boost::dynamic_property_map::key() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1732004"></a>

## boost::dynamic_property_map::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 67 · prototype

```
const std::type_info & boost::dynamic_property_map::value() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1732005"></a>

## boost::dynamic_property_exception::~dynamic_property_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 76 · function

```
boost::dynamic_property_exception::~dynamic_property_exception()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1732006"></a>

## boost::dynamic_property_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 77 · prototype

```
const char * boost::dynamic_property_exception::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732007"></a>

## boost::property_not_found::property_not_found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 83 · function

```
boost::property_not_found::property_not_found(const std::string & property)
```

AST · строки 83–83

```
83 Инициализирует — : property(property)
83 Пустое тело функции.
```

<a id="sym-1732008"></a>

## boost::property_not_found::~property_not_found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 84 · function

```
boost::property_not_found::~property_not_found()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1732009"></a>

## boost::property_not_found::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 86 · function

```
const char * boost::property_not_found::what() const
```

AST · строки 86–92

```
87 Если (statement.empty())
88   Записывает в statement значение std::string("Property not found: ") + property + "."
91 Возвращает statement.c_str()
```

<a id="sym-1732010"></a>

## boost::dynamic_get_failure::dynamic_get_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 98 · function

```
boost::dynamic_get_failure::dynamic_get_failure(const std::string & property)
```

AST · строки 98–98

```
98 Инициализирует — : property(property)
98 Пустое тело функции.
```

<a id="sym-1732011"></a>

## boost::dynamic_get_failure::~dynamic_get_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 99 · function

```
boost::dynamic_get_failure::~dynamic_get_failure()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1732012"></a>

## boost::dynamic_get_failure::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 101 · function

```
const char * boost::dynamic_get_failure::what() const
```

AST · строки 101–109

```
102 Если (statement.empty())
103   Записывает в statement значение std::string( "dynamic property get cannot retrieve value for property: ") + property + "."
108 Возвращает statement.c_str()
```

<a id="sym-1732013"></a>

## boost::dynamic_const_put_error::~dynamic_const_put_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 113 · function

```
boost::dynamic_const_put_error::~dynamic_const_put_error()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1732014"></a>

## boost::dynamic_const_put_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 115 · function

```
const char * boost::dynamic_const_put_error::what() const
```

AST · строки 115–117

```
116 Возвращает "Attempt to put a value into a const property map: "
```

<a id="sym-1732015"></a>

## boost::detail::get_wrapper_xxx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 127 · function

```
boost::property_traits<PMap>::reference boost::detail::get_wrapper_xxx(const PMap & pmap,const Key & key)
```

AST · строки 127–130

```
128 Объявляет — using boost::get;
129 Возвращает get(pmap, key)
```

<a id="sym-1732016"></a>

## boost::detail::dynamic_property_map_adaptor::do_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 148 · function

```
void boost::detail::dynamic_property_map_adaptor::do_put(const any & in_key,const any & in_value,mpl::bool_<true>)
```

AST · строки 148–164

```
150 Объявляет — using boost::put;
152 Объявляет — key_type key_ = any_cast<key_type>(in_key);
153 Если (in_value.type() == boost::typeindex::type_id<value_type>())
154   Вызывает put(property_map_, key_, any_cast<value_type>(in_value))
155 Иначе
157   Объявляет — std::string v = any_cast<std::string>(in_value);
158   Если (v.empty())
159     Вызывает put(property_map_, key_, value_type())
160   Иначе
161     Вызывает put(property_map_, key_, detail::read_value<value_type>(v))
```

<a id="sym-1732017"></a>

## boost::detail::dynamic_property_map_adaptor::do_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 166 · function

```
void boost::detail::dynamic_property_map_adaptor::do_put(const any &,const any &,mpl::bool_<false>)
```

AST · строки 166–169

```
168 Вызывает BOOST_THROW_EXCEPTION(dynamic_const_put_error())
```

<a id="sym-1732018"></a>

## boost::detail::dynamic_property_map_adaptor::dynamic_property_map_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 172 · function

```
boost::detail::dynamic_property_map_adaptor::dynamic_property_map_adaptor(const PropertyMap & property_map_)
```

AST · строки 172–173

```
173 Инициализирует — : property_map_(property_map_)
173 Пустое тело функции.
```

<a id="sym-1732019"></a>

## boost::detail::dynamic_property_map_adaptor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 175 · function

```
boost::any boost::detail::dynamic_property_map_adaptor::get(const any & key_)
```

AST · строки 175–178

```
177 Возвращает get_wrapper_xxx(property_map_, any_cast<typename boost::property_traits<PropertyMap>::key_type>(key_))
```

<a id="sym-1732020"></a>

## boost::detail::dynamic_property_map_adaptor::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 180 · function

```
std::string boost::detail::dynamic_property_map_adaptor::get_string(const any & key_)
```

AST · строки 180–185

```
182 Объявляет — std::ostringstream out;
183 Операция — out << get_wrapper_xxx(property_map_, any_cast<typename boost::property_traits<PropertyMap>::key_type>(key_))
184 Возвращает out.str()
```

<a id="sym-1732021"></a>

## boost::detail::dynamic_property_map_adaptor::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 187 · function

```
void boost::detail::dynamic_property_map_adaptor::put(const any & in_key,const any & in_value)
```

AST · строки 187–192

```
189 Вызывает do_put(in_key, in_value, mpl::bool_<(is_convertible<category*, writable_property_map_tag*>::value)>())
```

<a id="sym-1732022"></a>

## boost::detail::dynamic_property_map_adaptor::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 194 · function

```
const std::type_info & boost::detail::dynamic_property_map_adaptor::key() const
```

Возвращает результат typeid с аргументами key_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 194–194

```
194 Возвращает typeid(key_type)
```

<a id="sym-1732023"></a>

## boost::detail::dynamic_property_map_adaptor::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 195 · function

```
const std::type_info & boost::detail::dynamic_property_map_adaptor::value() const
```

Возвращает результат typeid с аргументами value_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–195

```
195 Возвращает typeid(value_type)
```

<a id="sym-1732024"></a>

## boost::detail::dynamic_property_map_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 197 · function

```
PropertyMap & boost::detail::dynamic_property_map_adaptor::base()
```

Границы Ctags · строки 197–197

```
197 Возвращает property_map_
```

<a id="sym-1732025"></a>

## boost::detail::dynamic_property_map_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 198 · function

```
const PropertyMap & boost::detail::dynamic_property_map_adaptor::base() const
```

Границы Ctags · строки 198–198

```
198 Возвращает property_map_
```

<a id="sym-1732026"></a>

## boost::dynamic_properties::dynamic_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 223 · function

```
boost::dynamic_properties::dynamic_properties()
```

AST · строки 223–223

```
223 Инициализирует — : generate_fn()
223 Пустое тело функции.
```

<a id="sym-1732027"></a>

## boost::dynamic_properties::dynamic_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 224 · function

```
boost::dynamic_properties::dynamic_properties(const generate_fn_type & g)
```

AST · строки 224–224

```
224 Инициализирует — : generate_fn(g)
224 Пустое тело функции.
```

<a id="sym-1732028"></a>

## boost::dynamic_properties::~dynamic_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 226 · function

```
boost::dynamic_properties::~dynamic_properties()
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1732029"></a>

## boost::dynamic_properties::property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 230 · function

```
dynamic_properties & boost::dynamic_properties::property(const std::string & name,PropertyMap property_map_)
```

AST · строки 230–238

```
232 Объявляет — boost::shared_ptr<dynamic_property_map> pm( boost::static_pointer_cast<dynamic_property_map>( boost::make_shared<detail::dynamic_property_map_adaptor<PropertyMap> >(property_map_)));
235 Вызывает property_maps.insert(property_maps_type::value_type(name, pm))
237 Возвращает *this
```

<a id="sym-1732030"></a>

## boost::dynamic_properties::property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 242 · function

```
dynamic_properties boost::dynamic_properties::property(const std::string & name,PropertyMap property_map_) const
```

AST · строки 242–247

```
244 Объявляет — dynamic_properties result = *this;
245 Вызывает result.property(name, property_map_)
246 Возвращает result
```

<a id="sym-1732031"></a>

## boost::dynamic_properties::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 249 · function

```
iterator boost::dynamic_properties::begin()
```

Возвращает результат property_maps.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает property_maps.begin()
```

<a id="sym-1732032"></a>

## boost::dynamic_properties::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 250 · function

```
const_iterator boost::dynamic_properties::begin() const
```

Возвращает результат property_maps.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает property_maps.begin()
```

<a id="sym-1732033"></a>

## boost::dynamic_properties::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 251 · function

```
iterator boost::dynamic_properties::end()
```

Возвращает результат property_maps.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает property_maps.end()
```

<a id="sym-1732034"></a>

## boost::dynamic_properties::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 252 · function

```
const_iterator boost::dynamic_properties::end() const
```

Возвращает результат property_maps.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает property_maps.end()
```

<a id="sym-1732035"></a>

## boost::dynamic_properties::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 254 · function

```
iterator boost::dynamic_properties::lower_bound(const std::string & name)
```

Возвращает результат property_maps.lower_bound с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–255

```
255 Возвращает property_maps.lower_bound(name)
```

<a id="sym-1732036"></a>

## boost::dynamic_properties::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 257 · function

```
const_iterator boost::dynamic_properties::lower_bound(const std::string & name) const
```

Возвращает результат property_maps.lower_bound с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–258

```
258 Возвращает property_maps.lower_bound(name)
```

<a id="sym-1732037"></a>

## boost::dynamic_properties::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 261 · function

```
void boost::dynamic_properties::insert(const std::string & name,boost::shared_ptr<dynamic_property_map> pm)
```

AST · строки 261–264

```
263 Вызывает property_maps.insert(property_maps_type::value_type(name, pm))
```

<a id="sym-1732038"></a>

## boost::dynamic_properties::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 268 · function

```
boost::shared_ptr<dynamic_property_map> boost::dynamic_properties::generate(const std::string & name,const Key & key,const Value & value)
```

AST · строки 268–275

```
270 Если (!generate_fn)
271   Вызывает BOOST_THROW_EXCEPTION(property_not_found(name))
272 Иначе
273   Возвращает generate_fn(name,key,value)
```

<a id="sym-1732039"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 284 · function

```
bool boost::put(const std::string & name,dynamic_properties & dp,const Key & key,const Value & value)
```

AST · строки 284–303

```
287 Цикл — for (dynamic_properties::iterator i = dp.lower_bound(name); i != dp.end() && i->first == name; ++i)
289   Если (i->second->key() == typeid(key))
290     Вызывает i->second->put(key, value)
291     Возвращает true
295 Объявляет — boost::shared_ptr<dynamic_property_map> new_map = dp.generate(name, key, value);
296 Если (new_map.get())
297   Вызывает new_map->put(key, value)
298   Вызывает dp.insert(name, new_map)
299   Возвращает true
300 Иначе
301   Возвращает false
```

<a id="sym-1732040"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 307 · function

```
Value boost::get(const std::string & name,const dynamic_properties & dp,const Key & key)
```

AST · строки 307–316

```
309 Цикл — for (dynamic_properties::const_iterator i = dp.lower_bound(name); i != dp.end() && i->first == name; ++i)
311   Если (i->second->key() == typeid(key))
312     Возвращает any_cast<Value>(i->second->get(key))
315 Вызывает BOOST_THROW_EXCEPTION(dynamic_get_failure(name))
```

<a id="sym-1732041"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 320 · function

```
Value boost::get(const std::string & name,const dynamic_properties & dp,const Key & key,type<Value>)
```

AST · строки 320–329

```
322 Цикл — for (dynamic_properties::const_iterator i = dp.lower_bound(name); i != dp.end() && i->first == name; ++i)
324   Если (i->second->key() == typeid(key))
325     Возвращает any_cast<Value>(i->second->get(key))
328 Вызывает BOOST_THROW_EXCEPTION(dynamic_get_failure(name))
```

<a id="sym-1732042"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 333 · function

```
std::string boost::get(const std::string & name,const dynamic_properties & dp,const Key & key)
```

AST · строки 333–342

```
335 Цикл — for (dynamic_properties::const_iterator i = dp.lower_bound(name); i != dp.end() && i->first == name; ++i)
337   Если (i->second->key() == typeid(key))
338     Возвращает i->second->get_string(key)
341 Вызывает BOOST_THROW_EXCEPTION(dynamic_get_failure(name))
```

<a id="sym-1732043"></a>

## boost::ignore_other_properties

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 347 · function

```
boost::shared_ptr<boost::dynamic_property_map> boost::ignore_other_properties(const std::string &,const boost::any &,const boost::any &)
```

AST · строки 347–351

```
350 Возвращает boost::shared_ptr<boost::dynamic_property_map>()
```

<a id="sym-1732044"></a>

## boost::function_property_map::function_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/function_property_map.hpp, строка 42 · function

```
boost::function_property_map::function_property_map(Func f=Func ())
```

AST · строки 42–42

```
42 Инициализирует — : f(f)
42 Пустое тело функции.
```

<a id="sym-1732045"></a>

## boost::function_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/function_property_map.hpp, строка 44 · function

```
reference boost::function_property_map::operator [](const Key & k) const
```

Возвращает результат f с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает f(k)
```

<a id="sym-1732046"></a>

## boost::make_function_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/function_property_map.hpp, строка 54 · function

```
function_property_map<Func,Key> boost::make_function_property_map(const Func & f)
```

AST · строки 54–56

```
55 Возвращает function_property_map<Func, Key>(f)
```

<a id="sym-1732047"></a>

## boost::make_function_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/function_property_map.hpp, строка 60 · function

```
function_property_map<Func,Key,Ret> boost::make_function_property_map(const Func & f)
```

AST · строки 60–62

```
61 Возвращает function_property_map<Func, Key, Ret>(f)
```

<a id="sym-1732048"></a>

## boost::parallel::basic_reduce::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/basic_reduce.hpp, строка 24 · prototype

```
boost::parallel::basic_reduce::BOOST_STATIC_CONSTANT(bool,non_default_resolver=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1732049"></a>

## boost::parallel::basic_reduce::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/basic_reduce.hpp, строка 28 · function

```
T boost::parallel::basic_reduce::operator ()(const Key &) const
```

Возвращает результат T без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает T()
```

<a id="sym-1732050"></a>

## boost::parallel::basic_reduce::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/basic_reduce.hpp, строка 32 · function

```
const T & boost::parallel::basic_reduce::operator ()(const Key &,const T &,const T & remote) const
```

Границы Ctags · строки 32–33

```
33 Возвращает remote
```

<a id="sym-1732051"></a>

## boost::local_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 18 · function

```
void boost::local_put(dummy_property_map,const Key &,const Value &)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1732052"></a>

## boost::parallel::caching_property_map::caching_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 39 · function

```
boost::parallel::caching_property_map::caching_property_map(const PropertyMap & property_map)
```

AST · строки 39–40

```
40 Инициализирует — : property_map(property_map)
40 Пустое тело функции.
```

<a id="sym-1732053"></a>

## boost::parallel::caching_property_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 42 · function

```
PropertyMap & boost::parallel::caching_property_map::base()
```

Границы Ctags · строки 42–42

```
42 Возвращает property_map
```

<a id="sym-1732054"></a>

## boost::parallel::caching_property_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 43 · function

```
const PropertyMap & boost::parallel::caching_property_map::base() const
```

Границы Ctags · строки 43–43

```
43 Возвращает property_map
```

<a id="sym-1732055"></a>

## boost::parallel::caching_property_map::set_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 46 · function

```
void boost::parallel::caching_property_map::set_reduce(const Reduce & reduce)
```

Передаёт управление property_map.set_reduce с аргументами reduce. Сам вызов записан как отдельная инструкция.

AST · строки 46–47

```
47 Вызывает property_map.set_reduce(reduce)
```

<a id="sym-1732056"></a>

## boost::parallel::caching_property_map::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 49 · function

```
void boost::parallel::caching_property_map::reset()
```

Передаёт управление property_map.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает property_map.reset()
```

<a id="sym-1732057"></a>

## boost::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 64 · function

```
caching_property_map<PropertyMap>::value_type boost::parallel::get(const caching_property_map<PropertyMap> & pm,const Key & key)
```

AST · строки 64–65

```
65 Возвращает get(pm.base(), key)
```

<a id="sym-1732058"></a>

## boost::parallel::local_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 69 · function

```
void boost::parallel::local_put(const caching_property_map<PropertyMap> & pm,const Key & key,const Value & value)
```

AST · строки 69–71

```
71 Вызывает local_put(pm.base(), key, value)
```

<a id="sym-1732059"></a>

## boost::parallel::cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 75 · function

```
void boost::parallel::cache(const caching_property_map<PropertyMap> & pm,const Key & key,const Value & value)
```

AST · строки 75–77

```
77 Вызывает cache(pm.base(), key, value)
```

<a id="sym-1732060"></a>

## boost::parallel::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 81 · function

```
void boost::parallel::put(const caching_property_map<PropertyMap> & pm,const Key & key,const Value & value)
```

AST · строки 81–83

```
83 Вызывает local_put(pm.base(), key, value)
```

<a id="sym-1732061"></a>

## boost::parallel::make_caching_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/caching_property_map.hpp, строка 87 · function

```
caching_property_map<PropertyMap> boost::parallel::make_caching_property_map(const PropertyMap & pm)
```

AST · строки 87–88

```
88 Возвращает caching_property_map<PropertyMap>(pm)
```

<a id="sym-1732062"></a>

## boost::parallel::detail::untracked_pair::untracked_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/detail/untracked_pair.hpp, строка 26 · function

```
boost::parallel::detail::untracked_pair::untracked_pair()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1732063"></a>

## boost::parallel::detail::untracked_pair::untracked_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/detail/untracked_pair.hpp, строка 28 · function

```
boost::parallel::detail::untracked_pair::untracked_pair(const T & t,const U & u)
```

AST · строки 28–29

```
29 Инициализирует — : std::pair<T,U>(t,u)
29 Пустое тело функции.
```

<a id="sym-1732064"></a>

## boost::parallel::detail::untracked_pair::untracked_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/detail/untracked_pair.hpp, строка 32 · function

```
boost::parallel::detail::untracked_pair::untracked_pair(std::pair<T1,U1> const & p)
```

AST · строки 32–33

```
33 Инициализирует — : std::pair<T,U>(p)
33 Пустое тело функции.
```

<a id="sym-1732065"></a>

## boost::parallel::detail::make_untracked_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/detail/untracked_pair.hpp, строка 38 · function

```
untracked_pair<T,U> boost::parallel::detail::make_untracked_pair(const T & t,const U & u)
```

AST · строки 38–41

```
40 Возвращает untracked_pair<T,U>(t,u)
```

<a id="sym-1732066"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/detail/untracked_pair.hpp, строка 57 · function

```
void boost::serialization::serialize(Archive & ar,boost::parallel::detail::untracked_pair<F,S> & p,const unsigned int)
```

AST · строки 57–64

```
62 Операция — ar & boost::serialization::make_nvp("first", p.first)
63 Операция — ar & boost::serialization::make_nvp("second", p.second)
```

<a id="sym-1732067"></a>

## boost::parallel::detail::maybe_put_in_lvalue_pm::do_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 79 · function

```
void boost::parallel::detail::maybe_put_in_lvalue_pm::do_put(PropertyMap,const Key &,const Value &)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 79–80

```
80 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1732068"></a>

## boost::parallel::detail::maybe_put_in_lvalue_pm::do_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 88 · function

```
void boost::parallel::detail::maybe_put_in_lvalue_pm::do_put(PropertyMap pm,const Key & key,const Value & value)
```

AST · строки 88–93

```
90 Объявляет — using boost::put;
92 Вызывает put(pm, key, value)
```

<a id="sym-1732069"></a>

## boost::parallel::detail::maybe_put_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 98 · function

```
void boost::parallel::detail::maybe_put_impl(PropertyMap pm,const Key & key,const Value & value,writable_property_map_tag)
```

AST · строки 98–104

```
101 Объявляет — using boost::put;
103 Вызывает put(pm, key, value)
```

<a id="sym-1732070"></a>

## boost::parallel::detail::maybe_put_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 108 · function

```
void boost::parallel::detail::maybe_put_impl(PropertyMap pm,const Key & key,const Value & value,lvalue_property_map_tag)
```

AST · строки 108–126

```
111 Операция — typedef typename property_traits<PropertyMap>::value_type value_type;
112 Операция — typedef typename property_traits<PropertyMap>::reference reference;
123 Операция — typedef is_same<const value_type&, reference> is_constant;
125 Вызывает maybe_put_in_lvalue_pm<(!is_constant::value)>::do_put(pm, key, value)
```

<a id="sym-1732071"></a>

## boost::parallel::detail::maybe_put_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 130 · function

```
void boost::parallel::detail::maybe_put_impl(PropertyMap,const Key &,const Value &,...)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 130–131

```
131 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1732072"></a>

## boost::parallel::detail::maybe_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 135 · function

```
void boost::parallel::detail::maybe_put(PropertyMap pm,const Key & key,const Value & value)
```

AST с фрагментами · строки 135–139

```
137 Фрагмент с неоднозначным синтаксисом — maybe_put_impl(pm, key, value, typename property_traits<PropertyMap>::category())
138 Операция — ;
```

<a id="sym-1732073"></a>

## boost::parallel::distributed_property_map::pair_first_extractor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 269 · function

```
const result_type & boost::parallel::distributed_property_map::pair_first_extractor::operator ()(const value_type & x) const
```

Границы Ctags · строки 269–271

```
270 Возвращает x.first
```

<a id="sym-1732074"></a>

## boost::parallel::distributed_property_map::pair_first_extractor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 273 · function

```
result_type & boost::parallel::distributed_property_map::pair_first_extractor::operator ()(value_type & x) const
```

Границы Ctags · строки 273–275

```
274 Возвращает x.first
```

<a id="sym-1732075"></a>

## boost::parallel::distributed_property_map::distributed_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 314 · function

```
boost::parallel::distributed_property_map::distributed_property_map()
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1732076"></a>

## boost::parallel::distributed_property_map::distributed_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 322 · function

```
boost::parallel::distributed_property_map::distributed_property_map(const ProcessGroup & pg,const GlobalMap & global,const StorageMap & pm)
```

AST · строки 322–333

```
324 Инициализирует — : data(new data_t(pg, global, pm, basic_reduce<value_type>(), false))
326 Операция — typedef handle_message<basic_reduce<value_type> > Handler;
328 Вызывает data->ghost_cells.reset(new ghost_cells_type())
329 Объявляет — Handler handler(data);
330 Вызывает data->process_group.replace_handler(handler, true)
331 Вызывает data->process_group.template get_receiver<Handler>() ->setup_triggers(data->process_group)
```

<a id="sym-1732077"></a>

## boost::parallel::distributed_property_map::distributed_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 341 · prototype

```
boost::parallel::distributed_property_map::distributed_property_map(const ProcessGroup & pg,const GlobalMap & global,const StorageMap & pm,const Reduce & reduce)
```

Комментарий исходника

```
Construct a distributed property map.  Builds a distributed
property map communicating over the given process group and using
the given local property map for storage. The given @p reduce
parameter is used as the reduction operation.
```

<a id="sym-1732078"></a>

## boost::parallel::distributed_property_map::~distributed_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 345 · prototype

```
boost::parallel::distributed_property_map::~distributed_property_map()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732079"></a>

## boost::parallel::distributed_property_map::set_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 349 · prototype

```
void boost::parallel::distributed_property_map::set_reduce(const Reduce & reduce)
```

Комментарий исходника

```
Set the reduce operation of the distributed property map.
```

<a id="sym-1732080"></a>

## boost::parallel::distributed_property_map::set_consistency_model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 352 · prototype

```
void boost::parallel::distributed_property_map::set_consistency_model(int model)
```

Комментарий исходника

```
Set the consistency model for the distributed property map
```

<a id="sym-1732081"></a>

## boost::parallel::distributed_property_map::get_consistency_model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 355 · function

```
int boost::parallel::distributed_property_map::get_consistency_model() const
```

AST · строки 355–355

```
355 Возвращает data->model
```

<a id="sym-1732082"></a>

## boost::parallel::distributed_property_map::set_max_ghost_cells

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 359 · prototype

```
void boost::parallel::distributed_property_map::set_max_ghost_cells(std::size_t max_ghost_cells)
```

Комментарий исходника

```
Set the maximum number of ghost cells that we are allowed to
maintain. If 0, all ghost cells will be retained.
```

<a id="sym-1732083"></a>

## boost::parallel::distributed_property_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 362 · prototype

```
void boost::parallel::distributed_property_map::clear()
```

Комментарий исходника

```
Clear out all ghost cells
```

<a id="sym-1732084"></a>

## boost::parallel::distributed_property_map::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 365 · prototype

```
void boost::parallel::distributed_property_map::reset()
```

Комментарий исходника

```
Reset the values in all ghost cells to the default value
```

<a id="sym-1732085"></a>

## boost::parallel::distributed_property_map::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 368 · prototype

```
void boost::parallel::distributed_property_map::flush()
```

Комментарий исходника

```
Flush all values destined for remote processors
```

<a id="sym-1732086"></a>

## boost::parallel::distributed_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 370 · function

```
reference boost::parallel::distributed_property_map::operator [](const key_type & key) const
```

AST · строки 370–379

```
372 Объявляет — owner_local_pair p = get(data->global, key);
374 Если (p.first == process_id(data->process_group))
375   Возвращает data->storage[p.second]
376 Иначе
377   Возвращает cell(key)
```

<a id="sym-1732087"></a>

## boost::parallel::distributed_property_map::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 381 · function

```
process_group_type boost::parallel::distributed_property_map::process_group() const
```

Возвращает результат data->process_group.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает data->process_group.base()
```

<a id="sym-1732088"></a>

## boost::parallel::distributed_property_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 386 · function

```
StorageMap & boost::parallel::distributed_property_map::base()
```

Границы Ctags · строки 386–386

```
386 Возвращает data->storage
```

<a id="sym-1732089"></a>

## boost::parallel::distributed_property_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 387 · function

```
const StorageMap & boost::parallel::distributed_property_map::base() const
```

Границы Ctags · строки 387–387

```
387 Возвращает data->storage
```

<a id="sym-1732090"></a>

## boost::parallel::distributed_property_map::request_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 394 · function

```
void boost::parallel::distributed_property_map::request_put(process_id_type p,const key_type & k,const value_type & v) const
```

AST · строки 394–398

```
396 Вызывает send(data->process_group, p, property_map_put, boost::parallel::detail::make_untracked_pair(k, v))
```

<a id="sym-1732091"></a>

## boost::parallel::distributed_property_map::cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 403 · prototype

```
value_type & boost::parallel::distributed_property_map::cell(const key_type & k,bool request_if_missing=true) const
```

Комментарий исходника

```
Access the ghost cell for the given key.
\internal
```

<a id="sym-1732092"></a>

## boost::parallel::distributed_property_map::do_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 408 · prototype

```
void boost::parallel::distributed_property_map::do_synchronize()
```

Комментарий исходника

```
Perform synchronization
\internal
```

<a id="sym-1732093"></a>

## boost::parallel::distributed_property_map::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 410 · function

```
const GlobalMap & boost::parallel::distributed_property_map::global() const
```

Границы Ctags · строки 410–410

```
410 Возвращает data->global
```

<a id="sym-1732094"></a>

## boost::parallel::distributed_property_map::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 411 · function

```
GlobalMap & boost::parallel::distributed_property_map::global()
```

Границы Ctags · строки 411–411

```
411 Возвращает data->global
```

<a id="sym-1732095"></a>

## boost::parallel::distributed_property_map::data_t::data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 415 · function

```
boost::parallel::distributed_property_map::data_t::data_t(const ProcessGroup & pg,const GlobalMap & global,const StorageMap & pm,const function1<value_type,key_type> & dv,bool has_default_resolver)
```

AST · строки 415–420

```
418 Инициализирует — : process_group(pg), global(global), storage(pm), ghost_cells(), max_ghost_cells(1000000), get_default_value(dv), has_default_resolver(has_default_resolver), model(cm_forward)
420 Пустое тело функции.
```

<a id="sym-1732096"></a>

## boost::parallel::distributed_property_map::data_t::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 458 · prototype

```
void boost::parallel::distributed_property_map::data_t::clear()
```

Комментарий исходника

```
Clear out all ghost cells
```

<a id="sym-1732097"></a>

## boost::parallel::distributed_property_map::data_t::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 461 · prototype

```
void boost::parallel::distributed_property_map::data_t::flush()
```

Комментарий исходника

```
Flush all values destined for remote processors
```

<a id="sym-1732098"></a>

## boost::parallel::distributed_property_map::data_t::refresh_ghost_cells

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 465 · prototype

```
void boost::parallel::distributed_property_map::data_t::refresh_ghost_cells()
```

Комментарий исходника

```
Send out requests to "refresh" the values of ghost cells that
we're holding.
```

<a id="sym-1732099"></a>

## boost::parallel::distributed_property_map::data_t::do_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 468 · prototype

```
void boost::parallel::distributed_property_map::data_t::do_reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732100"></a>

## boost::parallel::distributed_property_map::prune_ghost_cells

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 479 · prototype

```
void boost::parallel::distributed_property_map::prune_ghost_cells() const
```

Комментарий исходника

```
Prunes the least recently used ghost cells until we have @c
max_ghost_cells or fewer ghost cells.
```

<a id="sym-1732101"></a>

## boost::parallel::distributed_property_map::handle_message::handle_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 489 · function

```
boost::parallel::distributed_property_map::handle_message::handle_message(const shared_ptr<data_t> & data,const Reduce & reduce=Reduce ())
```

AST · строки 489–491

```
491 Инициализирует — : data_ptr(data), reduce(reduce)
491 Пустое тело функции.
```

<a id="sym-1732102"></a>

## boost::parallel::distributed_property_map::handle_message::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 493 · prototype

```
void boost::parallel::distributed_property_map::handle_message::operator ()(process_id_type source,int tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732103"></a>

## boost::parallel::distributed_property_map::handle_message::handle_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 497 · prototype

```
void boost::parallel::distributed_property_map::handle_message::handle_put(int source,int tag,const boost::parallel::detail::untracked_pair<key_type,value_type> & data,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732104"></a>

## boost::parallel::distributed_property_map::handle_message::handle_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 502 · prototype

```
value_type boost::parallel::distributed_property_map::handle_message::handle_get(int source,int tag,const key_type & data,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732105"></a>

## boost::parallel::distributed_property_map::handle_message::handle_multiget

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 506 · prototype

```
void boost::parallel::distributed_property_map::handle_message::handle_multiget(int source,int tag,const std::vector<key_type> & data,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732106"></a>

## boost::parallel::distributed_property_map::handle_message::handle_multiget_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 511 · prototype

```
void boost::parallel::distributed_property_map::handle_message::handle_multiget_reply(int source,int tag,const std::vector<boost::parallel::detail::untracked_pair<key_type,value_type>> & msg,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732107"></a>

## boost::parallel::distributed_property_map::handle_message::handle_multiput

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 517 · prototype

```
void boost::parallel::distributed_property_map::handle_message::handle_multiput(int source,int tag,const std::vector<unsafe_pair<local_key_type,value_type>> & data,trigger_receive_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732108"></a>

## boost::parallel::distributed_property_map::handle_message::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 522 · prototype

```
void boost::parallel::distributed_property_map::handle_message::setup_triggers(process_group_type & pg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732109"></a>

## boost::parallel::distributed_property_map::on_synchronize::on_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 533 · function

```
boost::parallel::distributed_property_map::on_synchronize::on_synchronize(const shared_ptr<data_t> & data)
```

AST · строки 533–533

```
533 Инициализирует — : data_ptr(data)
533 Пустое тело функции.
```

<a id="sym-1732110"></a>

## boost::parallel::distributed_property_map::on_synchronize::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 535 · prototype

```
void boost::parallel::distributed_property_map::on_synchronize::operator ()()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732111"></a>

## boost::parallel::request

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 552 · function

```
void boost::parallel::request(const PBGL_DISTRIB_PMAP & pm,typename PBGL_DISTRIB_PMAP::key_type const & key)
```

AST · строки 552–557

```
555 Если (get(pm.data->global, key).first != process_id(pm.data->process_group))
556   Вызывает pm.cell(key, false)
```

<a id="sym-1732112"></a>

## boost::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 572 · function

```
PBGL_DISTRIB_PMAP::value_type boost::parallel::get(const PBGL_DISTRIB_PMAP & pm,typename PBGL_DISTRIB_PMAP::key_type const & key)
```

AST · строки 572–585

```
575 Объявляет — using boost::get;
577 Объявляет — typename property_traits<GlobalMap>::value_type p = get(pm.data->global, key);
580 Если (p.first == process_id(pm.data->process_group))
581   Возвращает get(pm.data->storage, p.second)
582 Иначе
583   Возвращает pm.cell(key)
```

<a id="sym-1732113"></a>

## boost::parallel::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 599 · function

```
void boost::parallel::put(const PBGL_DISTRIB_PMAP & pm,typename PBGL_DISTRIB_PMAP::key_type const & key,typename PBGL_DISTRIB_PMAP::value_type const & value)
```

AST · строки 599–616

```
603 Объявляет — using boost::put;
605 Объявляет — typename property_traits<GlobalMap>::value_type p = get(pm.data->global, key);
608 Если (p.first == process_id(pm.data->process_group))
609   Вызывает put(pm.data->storage, p.second, value)
610 Иначе
611   Если (pm.data->model & cm_forward)
612     Вызывает pm.request_put(p.first, key, value)
614   Записывает в pm.cell(key, false) значение value
```

<a id="sym-1732114"></a>

## boost::parallel::local_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 627 · function

```
void boost::parallel::local_put(const PBGL_DISTRIB_PMAP & pm,typename PBGL_DISTRIB_PMAP::key_type const & key,typename PBGL_DISTRIB_PMAP::value_type const & value)
```

AST · строки 627–639

```
631 Объявляет — using boost::put;
633 Объявляет — typename property_traits<GlobalMap>::value_type p = get(pm.data->global, key);
636 Если (p.first == process_id(pm.data->process_group))
637   Вызывает put(pm.data->storage, p.second, value)
638 Иначе
638   Записывает в pm.cell(key, false) значение value
```

<a id="sym-1732115"></a>

## boost::parallel::cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 645 · function

```
void boost::parallel::cache(const PBGL_DISTRIB_PMAP & pm,typename PBGL_DISTRIB_PMAP::key_type const & key,typename PBGL_DISTRIB_PMAP::value_type const & value)
```

AST · строки 645–652

```
649 Объявляет — typename ProcessGroup::process_id_type id = get(pm.data->global, key).first;
651 Если (id != process_id(pm.data->process_group))
651   Записывает в pm.cell(key, false) значение value
```

<a id="sym-1732116"></a>

## boost::parallel::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 657 · function

```
void boost::parallel::synchronize(PBGL_DISTRIB_PMAP & pm)
```

Передаёт управление pm.do_synchronize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–660

```
659 Вызывает pm.do_synchronize()
```

<a id="sym-1732117"></a>

## boost::parallel::make_distributed_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 665 · function

```
distributed_property_map<ProcessGroup,GlobalMap,StorageMap> boost::parallel::make_distributed_property_map(const ProcessGroup & pg,GlobalMap global,StorageMap storage)
```

AST · строки 665–671

```
668 Операция — typedef distributed_property_map<ProcessGroup, GlobalMap, StorageMap> result_type;
670 Возвращает result_type(pg, global, storage)
```

<a id="sym-1732118"></a>

## boost::parallel::make_distributed_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/distributed_property_map.hpp, строка 679 · function

```
distributed_property_map<ProcessGroup,GlobalMap,StorageMap> boost::parallel::make_distributed_property_map(const ProcessGroup & pg,GlobalMap global,StorageMap storage,Reduce reduce)
```

AST · строки 679–685

```
682 Операция — typedef distributed_property_map<ProcessGroup, GlobalMap, StorageMap> result_type;
684 Возвращает result_type(pg, global, storage, reduce)
```

<a id="sym-1732119"></a>

## boost::parallel::global_index_map::global_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/global_index_map.hpp, строка 28 · function

```
boost::parallel::global_index_map::global_index_map(ProcessGroup pg,value_type num_local_indices,IndexMap index_map,GlobalMap global)
```

AST · строки 28–52

```
30 Инициализирует — : index_map(index_map), global(global)
32 Операция — typedef typename ProcessGroup::process_id_type process_id_type;
33 Вызывает starting_index.reset(new std::vector<value_type>(num_processes(pg) + 1))
34 Вызывает send(pg, 0, 0, num_local_indices)
35 Вызывает synchronize(pg)
38 Если (process_id(pg) == 0)
39   Записывает в (*starting_index)[0] значение 0
40   Цикл — for (process_id_type src = 0; src < num_processes(pg); ++src)
41     Объявляет — value_type n;
42     Вызывает receive(pg, src, 0, n)
43     Записывает в (*starting_index)[src + 1] значение (*starting_index)[src] + n
45   Цикл — for (process_id_type dest = 1; dest < num_processes(pg); ++dest)
46     Вызывает send(pg, dest, 1, &starting_index->front(), num_processes(pg))
47   Вызывает synchronize(pg)
48 Иначе
49   Вызывает synchronize(pg)
50   Вызывает receive(pg, 0, 1, &starting_index->front(), num_processes(pg))
```

<a id="sym-1732120"></a>

## boost::parallel::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/global_index_map.hpp, строка 55 · function

```
value_type boost::parallel::get(const global_index_map & gim,const key_type & x)
```

AST · строки 55–60

```
57 Объявляет — using boost::get;
58 Возвращает (*gim.starting_index)[get(gim.global, x).first] + get(gim.index_map, x)
```

<a id="sym-1732121"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::distributed_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 21 · function

```
boost::parallel::PBGL_DISTRIB_PMAP::distributed_property_map(const ProcessGroup & pg,const GlobalMap & global,const StorageMap & pm,const Reduce & reduce)
```

AST · строки 21–32

```
23 Инициализирует — : data(new data_t(pg, global, pm, reduce, Reduce::non_default_resolver))
25 Операция — typedef handle_message<Reduce> Handler;
27 Вызывает data->ghost_cells.reset(new ghost_cells_type())
28 Записывает в data->reset значение &data_t::template do_reset<Reduce>
29 Вызывает data->process_group.replace_handler(Handler(data, reduce))
30 Вызывает data->process_group.template get_receiver<Handler>() ->setup_triggers(data->process_group)
```

<a id="sym-1732122"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::~distributed_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 35 · function

```
boost::parallel::PBGL_DISTRIB_PMAP::~distributed_property_map()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1732123"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::set_reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 40 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::set_reduce(const Reduce & reduce)
```

AST · строки 40–52

```
42 Операция — typedef handle_message<Reduce> Handler;
43 Вызывает data->process_group.replace_handler(Handler(data, reduce))
44 Объявляет — Handler* handler = data->process_group.template get_receiver<Handler>();
45 Вызывает BOOST_ASSERT(handler)
46 Вызывает handler->setup_triggers(data->process_group)
47 Записывает в data->get_default_value значение reduce
48 Записывает в data->has_default_resolver значение Reduce::non_default_resolver
49 Объявляет — int model = data->model;
50 Записывает в data->reset значение &data_t::template do_reset<Reduce>
51 Вызывает set_consistency_model(model)
```

<a id="sym-1732124"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::prune_ghost_cells

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 55 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::prune_ghost_cells() const
```

AST · строки 55–74

```
57 Если (data->max_ghost_cells == 0)
58   Завершает вызов без значения
60 Цикл с условием — while (data->ghost_cells->size() > data->max_ghost_cells)
63   Если (data->model & cm_flush)
65     Объявляет — boost::parallel::detail::untracked_pair<key_type, value_type> const& victim = data->ghost_cells->back();
67     Вызывает send(data->process_group, get(data->global, victim.first).first, property_map_put, victim)
72   Вызывает data->ghost_cells->pop_back()
```

<a id="sym-1732125"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::cell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 78 · function

```
PBGL_DISTRIB_PMAP::value_type & boost::parallel::PBGL_DISTRIB_PMAP::cell(const key_type & key,bool request_if_missing) const
```

AST · строки 78–112

```
81 Объявляет — ghost_cells_key_index_type const& key_index = data->ghost_cells->template get<1>();
85 Объявляет — iterator ghost_cell = data->ghost_cells->template project<0>(key_index.find(key));
87 Если (ghost_cell == data->ghost_cells->end())
88   Объявляет — value_type value;
89   Если (data->has_default_resolver)
92     Записывает в value значение data->get_default_value(key)
93   Иначе
93     Если (request_if_missing)
95       Вызывает send_oob_with_reply(data->process_group, get(data->global, key).first, property_map_get, key, value)
97     Иначе
98       Записывает в value значение value_type()
101   Записывает в ghost_cell значение data->ghost_cells->push_front(std::make_pair(key, value)).first
105   Если (data->max_ghost_cells > 0)
106     Вызывает prune_ghost_cells()
107 Иначе
107   Если (data->max_ghost_cells > 0)
109     Вызывает data->ghost_cells->relocate(data->ghost_cells->begin(), ghost_cell)
111 Возвращает const_cast<value_type&>(ghost_cell->second)
```

<a id="sym-1732126"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::handle_message::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 118 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::handle_message::operator ()(process_id_type source,int tag)
```

Передаёт управление BOOST_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 118–121

```
120 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1732127"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 127 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_put(int,int,const boost::parallel::detail::untracked_pair<key_type,value_type> & req,trigger_receive_context)
```

AST · строки 127–141

```
130 Объявляет — using boost::get;
132 Объявляет — shared_ptr<data_t> data(data_ptr);
134 Объявляет — owner_local_pair p = get(data->global, req.first);
135 Вызывает BOOST_ASSERT(p.first == process_id(data->process_group))
137 Вызывает detail::maybe_put(data->storage, p.second, reduce(req.first, get(data->storage, p.second), req.second))
```

<a id="sym-1732128"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 147 · function

```
PBGL_DISTRIB_PMAP::value_type boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_get(int source,int,const key_type & key,trigger_receive_context)
```

AST · строки 147–157

```
150 Объявляет — using boost::get;
152 Объявляет — shared_ptr<data_t> data(data_ptr);
153 Вызывает BOOST_ASSERT(data)
155 Объявляет — owner_local_pair p = get(data->global, key);
156 Возвращает get(data->storage, p.second)
```

<a id="sym-1732129"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_multiget

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 163 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_multiget(int source,int tag,const std::vector<key_type> & keys,trigger_receive_context)
```

AST · строки 163–181

```
166 Объявляет — shared_ptr<data_t> data(data_ptr);
167 Вызывает BOOST_ASSERT(data)
169 Операция — typedef boost::parallel::detail::untracked_pair<key_type, value_type> key_value;
170 Объявляет — std::vector<key_value> results;
171 Объявляет — std::size_t n = keys.size();
172 Вызывает results.reserve(n)
174 Объявляет — using boost::get;
176 Цикл — for (std::size_t i = 0; i < n; ++i)
177   Объявляет — local_key_type local_key = get(data->global, keys[i]).second;
178   Вызывает results.push_back(key_value(keys[i], get(data->storage, local_key)))
180 Вызывает send(data->process_group, source, property_map_multiget_reply, results)
```

<a id="sym-1732130"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_multiget_reply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 187 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_multiget_reply(int source,int tag,const std::vector<boost::parallel::detail::untracked_pair<key_type,value_type>> & msg,trigger_receive_context)
```

AST · строки 187–208

```
192 Объявляет — shared_ptr<data_t> data(data_ptr);
193 Вызывает BOOST_ASSERT(data)
196 Объявляет — ghost_cells_key_index_type const& key_index = data->ghost_cells->template get<1>();
199 Объявляет — std::size_t n = msg.size();
200 Цикл — for (std::size_t i = 0; i < n; ++i)
202   Объявляет — iterator position = data->ghost_cells->template project<0>(key_index.find(msg[i].first));
205   Если (position != data->ghost_cells->end())
206     Записывает в const_cast<value_type&>(position->second) значение msg[i].second
```

<a id="sym-1732131"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_multiput

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 214 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::handle_message::handle_multiput(int source,int tag,const std::vector<unsafe_pair<local_key_type,value_type>> & values,trigger_receive_context)
```

AST · строки 214–233

```
219 Объявляет — using boost::get;
221 Объявляет — shared_ptr<data_t> data(data_ptr);
222 Вызывает BOOST_ASSERT(data)
224 Объявляет — std::size_t n = values.size();
225 Цикл — for (std::size_t i = 0; i < n; ++i)
226   Объявляет — local_key_type local_key = values[i].first;
227   Объявляет — value_type local_value = get(data->storage, local_key);
228   Вызывает detail::maybe_put(data->storage, values[i].first, reduce(values[i].first, local_value, values[i].second))
```

<a id="sym-1732132"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::handle_message::setup_triggers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 239 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::handle_message::setup_triggers(process_group_type & pg)
```

AST · строки 239–251

```
241 Объявляет — using boost::parallel::simple_trigger;
243 Вызывает simple_trigger(pg, property_map_put, this, &handle_message::handle_put)
244 Вызывает simple_trigger(pg, property_map_get, this, &handle_message::handle_get)
245 Вызывает simple_trigger(pg, property_map_multiget, this, &handle_message::handle_multiget)
247 Вызывает simple_trigger(pg, property_map_multiget_reply, this, &handle_message::handle_multiget_reply)
249 Вызывает simple_trigger(pg, property_map_multiput, this, &handle_message::handle_multiput)
```

<a id="sym-1732133"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::on_synchronize::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 256 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::on_synchronize::operator ()()
```

Границы Ctags · строки 256–285

```
258 Объявляет — int stage=0;
259 Объявляет — shared_ptr<data_t> data(data_ptr);
260 Вызывает BOOST_ASSERT(data)
263 Объявляет — int backward_stage = -1;
264 Если (data->model & cm_backward)
265   Если (data->model & cm_flush)
265     Записывает в backward_stage значение 1
266   Иначе
266     Записывает в backward_stage значение 0
270 Если (stage == 0 && data->model & cm_flush)
271   Вызывает data->flush()
274 Если (stage == backward_stage && !(data->model & (cm_clear | cm_reset)))
275   Вызывает data->refresh_ghost_cells()
278 Если (data->model & cm_clear)
279   Вызывает data->clear()
282 Если (data->model & cm_reset)
283   Если (data->reset)
283     Вызывает ((*data).*data->reset)()
```

<a id="sym-1732134"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::set_consistency_model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 290 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::set_consistency_model(int model)
```

AST · строки 290–306

```
292 Записывает в data->model значение model
294 Объявляет — bool need_on_synchronize = (model != cm_forward);
297 Если (model & cm_backward)
300   Записывает в data->max_ghost_cells значение 0
304 Если (need_on_synchronize)
305   Вызывает data->process_group.replace_on_synchronize_handler(on_synchronize(data))
```

<a id="sym-1732135"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::set_max_ghost_cells

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 310 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::set_max_ghost_cells(std::size_t max_ghost_cells)
```

AST · строки 310–324

```
312 Если ((data->model & cm_backward) && max_ghost_cells > 0)
313   Вызывает boost::throw_exception(std::runtime_error("distributed_property_map::set_max_ghost_cells: " "cannot limit ghost-cell usage with a backward " "consistency model"))
317 Если (max_ghost_cells == 1)
320   Записывает в max_ghost_cells значение 2
322 Записывает в data->max_ghost_cells значение max_ghost_cells
323 Вызывает prune_ghost_cells()
```

<a id="sym-1732136"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 327 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::clear()
```

Передаёт управление data->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает data->clear()
```

<a id="sym-1732137"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::data_t::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 333 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::data_t::clear()
```

Передаёт управление ghost_cells->clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 333–336

```
335 Вызывает ghost_cells->clear()
```

<a id="sym-1732138"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 339 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::reset()
```

AST · строки 339–342

```
341 Если (data->reset)
341   Вызывает ((*data).*data->reset)()
```

<a id="sym-1732139"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 345 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::flush()
```

Передаёт управление data->flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает data->flush()
```

<a id="sym-1732140"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::data_t::refresh_ghost_cells

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 351 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::data_t::refresh_ghost_cells()
```

Границы Ctags · строки 351–370

```
353 Объявляет — using boost::get;
355 Объявляет — std::vector<std::vector<key_type> > keys;
356 Вызывает keys.resize(num_processes(process_group))
359 Цикл — for (iterator i = ghost_cells->begin(); i != ghost_cells->end(); ++i)
360   Вызывает keys[get(global, i->first).first].push_back(i->first)
363 Операция — typedef typename ProcessGroup::process_size_type process_size_type;
364 Объявляет — process_size_type n = num_processes(process_group);
365 Объявляет — process_id_type id = process_id(process_group);
366 Цикл — for (process_size_type p = (id + 1) % n ; p != id ; p = (p + 1) % n)
367   Если (!keys[p].empty())
368     Вызывает send(process_group, p, property_map_multiget, keys[p])
```

<a id="sym-1732141"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::data_t::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 373 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::data_t::flush()
```

Границы Ctags · строки 373–392

```
375 Объявляет — using boost::get;
377 Объявляет — int n = num_processes(process_group);
378 Объявляет — std::vector<std::vector<unsafe_pair<local_key_type, value_type> > > values;
379 Вызывает values.resize(n)
382 Цикл — for (iterator i = ghost_cells->begin(); i != ghost_cells->end(); ++i)
383   Объявляет — std::pair<int, local_key_type> g = get(global, i->first);
384   Вызывает values[g.first].push_back(std::make_pair(g.second, i->second))
388 Цикл — for (int p = 0; p < n; ++p)
389   Если (!values[p].empty())
390     Вызывает send(process_group, p, property_map_multiput, values[p])
```

<a id="sym-1732142"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::do_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 395 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::do_synchronize()
```

AST · строки 395–410

```
397 Если (data->model & cm_backward)
398   Вызывает synchronize(data->process_group)
399   Завершает вызов без значения
403 Вызывает data->refresh_ghost_cells()
406 Вызывает synchronize(data->process_group)
409 Вызывает synchronize(data->process_group)
```

<a id="sym-1732143"></a>

## boost::parallel::PBGL_DISTRIB_PMAP::data_t::do_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/impl/distributed_property_map.ipp, строка 414 · function

```
void boost::parallel::PBGL_DISTRIB_PMAP::data_t::do_reset()
```

Границы Ctags · строки 414–421

```
416 Объявляет — Resolver* resolver = get_default_value.template target<Resolver>();
417 Вызывает BOOST_ASSERT(resolver)
419 Цикл — for (iterator i = ghost_cells->begin(); i != ghost_cells->end(); ++i)
420   Записывает в const_cast<value_type&>(i->second) значение (*resolver)(i->first)
```

<a id="sym-1732144"></a>

## boost::local_property_map::local_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 37 · function

```
boost::local_property_map::local_property_map()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1732145"></a>

## boost::local_property_map::local_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 39 · function

```
boost::local_property_map::local_property_map(const ProcessGroup & process_group,const GlobalMap & global,const StorageMap & storage)
```

AST · строки 39–41

```
41 Инициализирует — : process_group_(process_group), global_(global), storage(storage)
41 Пустое тело функции.
```

<a id="sym-1732146"></a>

## boost::local_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 43 · function

```
reference boost::local_property_map::operator [](const key_type & key)
```

AST · строки 43–48

```
45 Объявляет — owner_local_pair p = get(global_, key);
46 Вызывает BOOST_ASSERT(p.first == process_id(process_group_))
47 Возвращает storage[p.second]
```

<a id="sym-1732147"></a>

## boost::local_property_map::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 50 · function

```
GlobalMap & boost::local_property_map::global() const
```

Границы Ctags · строки 50–50

```
50 Возвращает global_
```

<a id="sym-1732148"></a>

## boost::local_property_map::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 51 · function

```
StorageMap & boost::local_property_map::base() const
```

Границы Ctags · строки 51–51

```
51 Возвращает storage
```

<a id="sym-1732149"></a>

## boost::local_property_map::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 53 · function

```
ProcessGroup & boost::local_property_map::process_group()
```

Границы Ctags · строки 53–53

```
53 Возвращает process_group_
```

<a id="sym-1732150"></a>

## boost::local_property_map::process_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 54 · function

```
const ProcessGroup & boost::local_property_map::process_group() const
```

Границы Ctags · строки 54–54

```
54 Возвращает process_group_
```

<a id="sym-1732151"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 65 · function

```
local_property_map<ProcessGroup,GlobalMap,StorageMap>::reference boost::get(const local_property_map<ProcessGroup,GlobalMap,StorageMap> & pm,typename local_property_map<ProcessGroup,GlobalMap,StorageMap>::key_type const & key)
```

AST · строки 65–72

```
70 Объявляет — typename property_traits<GlobalMap>::value_type p = get(pm.global(), key);
71 Возвращает get(pm.base(), p.second)
```

<a id="sym-1732152"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/local_property_map.hpp, строка 76 · function

```
void boost::put(const local_property_map<ProcessGroup,GlobalMap,StorageMap> & pm,typename local_property_map<ProcessGroup,GlobalMap,StorageMap>::key_type const & key,typename local_property_map<ProcessGroup,GlobalMap,StorageMap>::value_type const & v)
```

AST · строки 76–85

```
82 Объявляет — typename property_traits<GlobalMap>::value_type p = get(pm.global(), key);
83 Вызывает BOOST_ASSERT(p.first == process_id(pm.process_group()))
84 Вызывает put(pm.base(), p.second, v)
```

<a id="sym-1732153"></a>

## boost::iterator_property_map::iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 69 · function

```
boost::iterator_property_map::iterator_property_map()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1732154"></a>

## boost::iterator_property_map::iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 71 · function

```
boost::iterator_property_map::iterator_property_map(RandomAccessIterator cc,const index_map_type & id)
```

AST · строки 71–73

```
72 Инициализирует — : inherited(id.process_group(), id.global(), local_iterator_map(cc, id.base()))
73 Пустое тело функции.
```

<a id="sym-1732155"></a>

## boost::iterator_property_map::iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 112 · function

```
boost::iterator_property_map::iterator_property_map()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1732156"></a>

## boost::iterator_property_map::iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 114 · function

```
boost::iterator_property_map::iterator_property_map(RandomAccessIterator cc,const index_map_type & id)
```

AST · строки 114–116

```
115 Инициализирует — : inherited(id.process_group(), id.global(), local_iterator_map(cc, id.base()))
116 Пустое тело функции.
```

<a id="sym-1732157"></a>

## boost::parallel::make_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 128 · function

```
distributed_property_map<ProcessGroup,GlobalMap,iterator_property_map<RandomAccessIterator,StorageMap>> boost::parallel::make_iterator_property_map(RandomAccessIterator cc,local_property_map<ProcessGroup,GlobalMap,StorageMap> index_map)
```

AST · строки 128–138

```
132 Операция — typedef distributed_property_map< ProcessGroup, GlobalMap, iterator_property_map<RandomAccessIterator, StorageMap> > result_type;
136 Возвращает result_type(index_map.process_group(), index_map.global(), make_iterator_property_map(cc, index_map.base()))
```

<a id="sym-1732158"></a>

## boost::safe_iterator_property_map::safe_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 175 · function

```
boost::safe_iterator_property_map::safe_iterator_property_map()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1732159"></a>

## boost::safe_iterator_property_map::safe_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 177 · function

```
boost::safe_iterator_property_map::safe_iterator_property_map(RandomAccessIterator cc,std::size_t n,const index_map_type & id)
```

AST · строки 177–180

```
179 Инициализирует — : inherited(id.process_group(), id.global(), local_iterator_map(cc, n, id.base()))
180 Пустое тело функции.
```

<a id="sym-1732160"></a>

## boost::safe_iterator_property_map::safe_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 218 · function

```
boost::safe_iterator_property_map::safe_iterator_property_map()
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1732161"></a>

## boost::safe_iterator_property_map::safe_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/parallel_property_maps.hpp, строка 220 · function

```
boost::safe_iterator_property_map::safe_iterator_property_map(RandomAccessIterator cc,std::size_t n,const index_map_type & id)
```

AST · строки 220–223

```
222 Инициализирует — : inherited(id.process_group(), id.global(), local_iterator_map(cc, n, id.base()))
223 Пустое тело функции.
```

<a id="sym-1732162"></a>

## boost::parallel::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/process_group.hpp, строка 63 · prototype

```
void boost::parallel::wait(process_group_archetype &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732163"></a>

## boost::parallel::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/process_group.hpp, строка 64 · prototype

```
void boost::parallel::synchronize(process_group_archetype &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 40](symbols-1664.md#sym-1663471)

<a id="sym-1732164"></a>

## boost::parallel::process_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/process_group.hpp, строка 65 · prototype

```
int boost::parallel::process_id(const process_group_archetype &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732165"></a>

## boost::parallel::num_processes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/process_group.hpp, строка 66 · prototype

```
int boost::parallel::num_processes(const process_group_archetype &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732166"></a>

## boost::parallel::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/process_group.hpp, строка 68 · prototype

```
void boost::parallel::send(process_group_archetype &,int,int,const T &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 45](symbols-1664.md#sym-1663471)

<a id="sym-1732167"></a>

## boost::parallel::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/process_group.hpp, строка 72 · prototype

```
process_group_archetype::process_id_type boost::parallel::receive(const process_group_archetype & pg,process_group_archetype::process_id_type source,int tag,T & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1664.md#sym-1663471)

<a id="sym-1732168"></a>

## boost::parallel::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/process_group.hpp, строка 77 · prototype

```
std::pair<process_group_archetype::process_id_type,std::size_t> boost::parallel::receive(const process_group_archetype & pg,int tag,T values[],std::size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1664.md#sym-1663471)

<a id="sym-1732169"></a>

## boost::parallel::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/process_group.hpp, строка 81 · prototype

```
std::pair<process_group_archetype::process_id_type,std::size_t> boost::parallel::receive(const process_group_archetype & pg,process_group_archetype::process_id_type source,int tag,T values[],std::size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1664.md#sym-1663471)

<a id="sym-1732170"></a>

## boost::parallel::detail::simple_trigger_t::simple_trigger_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/simple_trigger.hpp, строка 33 · function

```
boost::parallel::detail::simple_trigger_t::simple_trigger_t(Class * self,Result (Class::* pmf)(int,int,const T &,trigger_receive_context))
```

AST · строки 33–36

```
36 Инициализирует — : self(self), pmf(pmf)
36 Пустое тело функции.
```

<a id="sym-1732171"></a>

## boost::parallel::detail::simple_trigger_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/simple_trigger.hpp, строка 39 · function

```
Result boost::parallel::detail::simple_trigger_t::operator ()(int source,int tag,const T & data,trigger_receive_context context) const
```

AST с фрагментами · строки 39–43

```
42 Возвращает (self->*pmf)(source, tag, data, context)
```

<a id="sym-1732172"></a>

## boost::parallel::detail::simple_trigger_t::Result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/simple_trigger.hpp, строка 47 · prototype

```
boost::parallel::detail::simple_trigger_t::Result(Class::* pmf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732173"></a>

## boost::parallel::simple_trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/simple_trigger.hpp, строка 61 · function

```
void boost::parallel::simple_trigger(ProcessGroup & pg,int tag,Class * self,void (Class::* pmf)(int source,int tag,const T & data,trigger_receive_context context),int)
```

AST · строки 61–67

```
65 Вызывает pg.template trigger<T>(tag, detail::simple_trigger_t<Class, T, void>(self, pmf))
```

<a id="sym-1732174"></a>

## boost::parallel::simple_trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/simple_trigger.hpp, строка 78 · function

```
void boost::parallel::simple_trigger(ProcessGroup & pg,int tag,Class * self,Result (Class::* pmf)(int source,int tag,const T & data,trigger_receive_context context),long)
```

AST · строки 78–84

```
82 Вызывает pg.template trigger_with_reply<T> (tag, detail::simple_trigger_t<Class, T, Result>(self, pmf))
```

<a id="sym-1732175"></a>

## boost::parallel::simple_trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/simple_trigger.hpp, строка 93 · function

```
void boost::parallel::simple_trigger(ProcessGroup & pg,int tag,Class * self,Result (Class::* pmf)(int source,int tag,const T & data,trigger_receive_context context))
```

Передаёт управление simple_trigger с аргументами pg, tag, self, pmf, 0. Сам вызов записан как отдельная инструкция.

AST · строки 93–100

```
99 Вызывает simple_trigger(pg, tag, self, pmf, 0)
```

<a id="sym-1732176"></a>

## boost::unsafe_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/unsafe_serialize.hpp, строка 43 · function

```
T & boost::unsafe_serialize(T & x)
```

Границы Ctags · строки 43–43

```
43 Возвращает x
```

<a id="sym-1732177"></a>

## boost::unsafe_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/unsafe_serialize.hpp, строка 45 · function

```
ptr_serialize_type & boost::unsafe_serialize(void * & x)
```

Границы Ctags · строки 45–46

```
46 Возвращает reinterpret_cast<ptr_serialize_type&>(x)
```

<a id="sym-1732178"></a>

## boost::mpi::get_mpi_datatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/unsafe_serialize.hpp, строка 50 · function

```
MPI_Datatype boost::mpi::get_mpi_datatype(void * const & x)
```

AST · строки 50–53

```
52 Возвращает get_mpi_datatype<ptr_serialize_type>()
```

<a id="sym-1732179"></a>

## boost::unsafe_pair::unsafe_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/unsafe_serialize.hpp, строка 59 · function

```
boost::unsafe_pair::unsafe_pair()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1732180"></a>

## boost::unsafe_pair::unsafe_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/unsafe_serialize.hpp, строка 60 · function

```
boost::unsafe_pair::unsafe_pair(const T & t,const U & u)
```

AST · строки 60–60

```
60 Инициализирует — : first(t), second(u)
60 Пустое тело функции.
```

<a id="sym-1732181"></a>

## boost::unsafe_pair::unsafe_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/unsafe_serialize.hpp, строка 61 · function

```
boost::unsafe_pair::unsafe_pair(const std::pair<T,U> & p)
```

AST · строки 61–61

```
61 Инициализирует — : first(p.first), second(p.second)
61 Пустое тело функции.
```

<a id="sym-1732182"></a>

## boost::unsafe_pair::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/unsafe_serialize.hpp, строка 66 · function

```
void boost::unsafe_pair::serialize(Archiver & ar,const unsigned)
```

AST · строки 66–69

```
68 Операция — ar & unsafe_serialize(first) & unsafe_serialize(second)
```

<a id="sym-1732183"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/unsafe_serialize.hpp, строка 73 · function

```
bool boost::operator <(unsafe_pair<T,U> const & x,unsafe_pair<T,U> const & y)
```

AST · строки 73–77

```
75 Возвращает std::make_pair(x.first, x.second) < std::make_pair(y.first, y.second)
```

<a id="sym-1732184"></a>

## boost::vector_property_map::vector_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/vector_property_map.hpp, строка 48 · function

```
boost::vector_property_map::vector_property_map(const index_map_type & index=index_map_type ())
```

AST · строки 48–50

```
49 Инициализирует — : inherited(index.process_group(), index.global(), local_iterator_map(index.base()))
50 Пустое тело функции.
```

<a id="sym-1732185"></a>

## boost::vector_property_map::vector_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/vector_property_map.hpp, строка 52 · function

```
boost::vector_property_map::vector_property_map(unsigned inital_size,const index_map_type & index=index_map_type ())
```

AST · строки 52–55

```
54 Инициализирует — : inherited(index.process_group(), index.global(), local_iterator_map(inital_size, index.base()))
55 Пустое тело функции.
```

<a id="sym-1732186"></a>

## boost::vector_property_map::vector_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/vector_property_map.hpp, строка 92 · function

```
boost::vector_property_map::vector_property_map(const index_map_type & index=index_map_type ())
```

AST · строки 92–94

```
93 Инициализирует — : inherited(index.process_group(), index.global(), local_iterator_map(index.base()))
94 Пустое тело функции.
```

<a id="sym-1732187"></a>

## boost::vector_property_map::vector_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/parallel/vector_property_map.hpp, строка 96 · function

```
boost::vector_property_map::vector_property_map(unsigned inital_size,const index_map_type & index=index_map_type ())
```

AST · строки 96–99

```
98 Инициализирует — : inherited(index.process_group(), index.global(), local_iterator_map(inital_size, index.base()))
99 Пустое тело функции.
```

<a id="sym-1732188"></a>

## put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 126 · function

```
void put(T * pa,std::ptrdiff_t k,const V & val)
```

AST · строки 126–126

```
126 Записывает в pa[k] значение val
```

<a id="sym-1732189"></a>

## get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 129 · function

```
const T & get(const T * pa,std::ptrdiff_t k)
```

Возвращает результат индексирования pa значением k. Проверка допустимости индекса внутри оператора [] зависит от типа pa.

Границы Ctags · строки 129–129

```
129 Возвращает pa[k]
```

<a id="sym-1732190"></a>

## boost::ReadablePropertyMapConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 147 · function

```
void boost::ReadablePropertyMapConcept::constraints()
```

AST · строки 147–151

```
148 Вызывает BOOST_CONCEPT_ASSERT((ConvertibleConcept<Category, ReadableTag>))
150 Записывает в val значение get(pmap, k)
```

<a id="sym-1732191"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 165 · function

```
const typename readable_property_map_archetype<K,V>::reference & boost::get(const readable_property_map_archetype<K,V> &,const typename readable_property_map_archetype<K,V>::key_type &)
```

AST · строки 165–170

```
168 Операция — typedef typename readable_property_map_archetype<K,V>::reference R;
169 Возвращает static_object<R>::get()
```

<a id="sym-1732192"></a>

## boost::WritablePropertyMapConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 179 · function

```
void boost::WritablePropertyMapConcept::constraints()
```

AST · строки 179–182

```
180 Вызывает BOOST_CONCEPT_ASSERT((ConvertibleConcept<Category, WritableTag>))
181 Вызывает put(pmap, k, val)
```

<a id="sym-1732193"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 195 · function

```
void boost::put(const writable_property_map_archetype<K,V> &,const typename writable_property_map_archetype<K,V>::key_type &,const typename writable_property_map_archetype<K,V>::value_type &)
```

AST · строки 195–197

```
197 Пустое тело функции.
```

<a id="sym-1732194"></a>

## boost::ReadWritePropertyMapConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 205 · function

```
void boost::ReadWritePropertyMapConcept::constraints()
```

AST · строки 205–209

```
206 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept<PMap, Key>))
207 Вызывает BOOST_CONCEPT_ASSERT((WritablePropertyMapConcept<PMap, Key>))
208 Вызывает BOOST_CONCEPT_ASSERT((ConvertibleConcept<Category, ReadWriteTag>))
```

<a id="sym-1732195"></a>

## boost::LvaluePropertyMapConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 230 · function

```
void boost::LvaluePropertyMapConcept::constraints()
```

AST · строки 230–241

```
231 Вызывает BOOST_CONCEPT_ASSERT((ReadablePropertyMapConcept<PMap, Key>))
232 Вызывает BOOST_CONCEPT_ASSERT((ConvertibleConcept<Category, LvalueTag>))
234 Операция — typedef typename property_traits<PMap>::value_type value_type;
235 Вызывает BOOST_MPL_ASSERT((boost::mpl::or_< boost::is_same<const value_type&, reference>, boost::is_same<value_type&, reference> >))
239 Объявляет — reference ref = pmap[k];
240 Вызывает ignore_unused_variable_warning(ref)
```

<a id="sym-1732196"></a>

## boost::lvalue_property_map_archetype::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 253 · function

```
const value_type & boost::lvalue_property_map_archetype::operator [](const key_type &) const
```

Границы Ctags · строки 253–255

```
254 Возвращает static_object<value_type>::get()
```

<a id="sym-1732197"></a>

## boost::Mutable_LvaluePropertyMapConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 264 · function

```
void boost::Mutable_LvaluePropertyMapConcept::constraints()
```

AST · строки 264–273

```
265 Вызывает BOOST_CONCEPT_ASSERT((ReadWritePropertyMapConcept<PMap, Key>))
266 Вызывает BOOST_CONCEPT_ASSERT((ConvertibleConcept<Category, LvalueTag>))
268 Операция — typedef typename property_traits<PMap>::value_type value_type;
269 Вызывает BOOST_MPL_ASSERT((boost::is_same<value_type&, reference>))
271 Объявляет — reference ref = pmap[k];
272 Вызывает ignore_unused_variable_warning(ref)
```

<a id="sym-1732198"></a>

## boost::mutable_lvalue_property_map_archetype::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 286 · function

```
value_type & boost::mutable_lvalue_property_map_archetype::operator [](const key_type &) const
```

Границы Ctags · строки 286–288

```
287 Возвращает static_object<value_type>::get()
```

<a id="sym-1732199"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 302 · function

```
Reference boost::get(const put_get_helper<Reference,PropertyMap> & pa,const K & k)
```

AST · строки 302–306

```
304 Объявляет — Reference v = static_cast<const PropertyMap&>(pa)[k];
305 Возвращает v
```

<a id="sym-1732200"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 309 · function

```
void boost::put(const put_get_helper<Reference,PropertyMap> & pa,K k,const V & v)
```

AST · строки 309–312

```
311 Записывает в static_cast<const PropertyMap&>(pa)[k] значение v
```

<a id="sym-1732201"></a>

## boost::iterator_property_map::iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 337 · function

```
boost::iterator_property_map::iterator_property_map(RandomAccessIterator cc=RandomAccessIterator (),const IndexMap & _id=IndexMap ())
```

AST · строки 337–340

```
340 Инициализирует — : iter(cc), index(_id)
340 Пустое тело функции.
```

<a id="sym-1732202"></a>

## boost::iterator_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 341 · function

```
R boost::iterator_property_map::operator [](key_type v) const
```

AST · строки 341–341

```
341 Возвращает *(iter + get(index, v))
```

<a id="sym-1732203"></a>

## boost::make_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 353 · function

```
iterator_property_map<RAIter,ID,typename std::iterator_traits<RAIter>::value_type,typename std::iterator_traits<RAIter>::reference> boost::make_iterator_property_map(RAIter iter,ID id)
```

AST · строки 353–360

```
354 Вызывает BOOST_CONCEPT_ASSERT((RandomAccessIteratorConcept<RAIter>))
355 Операция — typedef iterator_property_map< RAIter, ID, typename std::iterator_traits<RAIter>::value_type, typename std::iterator_traits<RAIter>::reference> PA;
359 Возвращает PA(iter, id)
```

<a id="sym-1732204"></a>

## boost::make_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 364 · function

```
iterator_property_map<RAIter,ID,Value,Value &> boost::make_iterator_property_map(RAIter iter,ID id,Value)
```

AST · строки 364–368

```
365 Вызывает BOOST_CONCEPT_ASSERT((RandomAccessIteratorConcept<RAIter>))
366 Операция — typedef iterator_property_map<RAIter, ID, Value, Value&> PMap;
367 Возвращает PMap(iter, id)
```

<a id="sym-1732205"></a>

## boost::safe_iterator_property_map::safe_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 390 · function

```
boost::safe_iterator_property_map::safe_iterator_property_map(RandomAccessIterator first,std::size_t n_=0,const IndexMap & _id=IndexMap ())
```

AST · строки 390–394

```
394 Инициализирует — : iter(first), n(n_), index(_id)
394 Пустое тело функции.
```

<a id="sym-1732206"></a>

## boost::safe_iterator_property_map::safe_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 395 · function

```
boost::safe_iterator_property_map::safe_iterator_property_map()
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-1732207"></a>

## boost::safe_iterator_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 396 · function

```
R boost::safe_iterator_property_map::operator [](key_type v) const
```

AST · строки 396–399

```
397 Вызывает BOOST_ASSERT(get(index, v) < n)
398 Возвращает *(iter + get(index, v))
```

<a id="sym-1732208"></a>

## boost::safe_iterator_property_map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 400 · function

```
property_traits<IndexMap>::value_type boost::safe_iterator_property_map::size() const
```

AST · строки 400–400

```
400 Возвращает n
```

<a id="sym-1732209"></a>

## boost::make_safe_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 412 · function

```
safe_iterator_property_map<RAIter,ID,typename std::iterator_traits<RAIter>::value_type,typename std::iterator_traits<RAIter>::reference> boost::make_safe_iterator_property_map(RAIter iter,std::size_t n,ID id)
```

AST · строки 412–419

```
413 Вызывает BOOST_CONCEPT_ASSERT((RandomAccessIteratorConcept<RAIter>))
414 Операция — typedef safe_iterator_property_map< RAIter, ID, typename std::iterator_traits<RAIter>::value_type, typename std::iterator_traits<RAIter>::reference> PA;
418 Возвращает PA(iter, n, id)
```

<a id="sym-1732210"></a>

## boost::make_safe_iterator_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 422 · function

```
safe_iterator_property_map<RAIter,ID,Value,Value &> boost::make_safe_iterator_property_map(RAIter iter,std::size_t n,ID id,Value)
```

AST · строки 422–426

```
423 Вызывает BOOST_CONCEPT_ASSERT((RandomAccessIteratorConcept<RAIter>))
424 Операция — typedef safe_iterator_property_map<RAIter, ID, Value, Value&> PMap;
425 Возвращает PMap(iter, n, id)
```

<a id="sym-1732211"></a>

## boost::associative_property_map::associative_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 444 · function

```
boost::associative_property_map::associative_property_map()
```

AST · строки 444–444

```
444 Инициализирует — : m_c(0)
444 Пустое тело функции.
```

<a id="sym-1732212"></a>

## boost::associative_property_map::associative_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 445 · function

```
boost::associative_property_map::associative_property_map(C & c)
```

AST · строки 445–445

```
445 Инициализирует — : m_c(&c)
445 Пустое тело функции.
```

<a id="sym-1732213"></a>

## boost::associative_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 446 · function

```
reference boost::associative_property_map::operator [](const key_type & k) const
```

AST · строки 446–448

```
447 Возвращает (*m_c)[k]
```

<a id="sym-1732214"></a>

## boost::make_assoc_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 455 · function

```
associative_property_map<UniquePairAssociativeContainer> boost::make_assoc_property_map(UniquePairAssociativeContainer & c)
```

AST · строки 455–458

```
457 Возвращает associative_property_map<UniquePairAssociativeContainer>(c)
```

<a id="sym-1732215"></a>

## boost::const_associative_property_map::const_associative_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 472 · function

```
boost::const_associative_property_map::const_associative_property_map()
```

AST · строки 472–472

```
472 Инициализирует — : m_c(0)
472 Пустое тело функции.
```

<a id="sym-1732216"></a>

## boost::const_associative_property_map::const_associative_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 473 · function

```
boost::const_associative_property_map::const_associative_property_map(const C & c)
```

AST · строки 473–473

```
473 Инициализирует — : m_c(&c)
473 Пустое тело функции.
```

<a id="sym-1732217"></a>

## boost::const_associative_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 474 · function

```
reference boost::const_associative_property_map::operator [](const key_type & k) const
```

AST · строки 474–476

```
475 Возвращает m_c->find(k)->second
```

<a id="sym-1732218"></a>

## boost::make_assoc_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 483 · function

```
const_associative_property_map<UniquePairAssociativeContainer> boost::make_assoc_property_map(const UniquePairAssociativeContainer & c)
```

AST · строки 483–486

```
485 Возвращает const_associative_property_map<UniquePairAssociativeContainer>(c)
```

<a id="sym-1732219"></a>

## boost::static_property_map::static_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 502 · function

```
boost::static_property_map::static_property_map(ValueType v)
```

AST · строки 502–502

```
502 Инициализирует — : value(v)
502 Пустое тело функции.
```

<a id="sym-1732220"></a>

## boost::static_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 505 · function

```
reference boost::static_property_map::operator [](T) const
```

AST · строки 505–505

```
505 Возвращает value
```

<a id="sym-1732221"></a>

## boost::make_static_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 510 · function

```
static_property_map<ValueType,KeyType> boost::make_static_property_map(const ValueType & v)
```

AST · строки 510–512

```
511 Возвращает static_property_map<ValueType, KeyType>(v)
```

<a id="sym-1732222"></a>

## boost::ref_property_map::ref_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 528 · function

```
boost::ref_property_map::ref_property_map(ValueType & v)
```

AST · строки 528–528

```
528 Инициализирует — : value(&v)
528 Пустое тело функции.
```

<a id="sym-1732223"></a>

## boost::ref_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 529 · function

```
ValueType & boost::ref_property_map::operator [](key_type const &) const
```

Границы Ctags · строки 529–529

```
529 Возвращает *value
```

<a id="sym-1732224"></a>

## boost::typed_identity_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 543 · function

```
value_type boost::typed_identity_property_map::operator [](const key_type & v) const
```

AST · строки 543–543

```
543 Возвращает v
```

<a id="sym-1732225"></a>

## boost::detail::dummy_pmap_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 556 · function

```
dummy_pmap_reference & boost::detail::dummy_pmap_reference::operator =(const T &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 556–556

```
556 Возвращает *this
```

<a id="sym-1732226"></a>

## boost::detail::dummy_pmap_reference::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 557 · function

```
boost::detail::dummy_pmap_reference::operator int()
```

Границы Ctags · строки 557–557

```
557 Возвращает 0
```

<a id="sym-1732227"></a>

## boost::dummy_property_map::dummy_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 569 · function

```
boost::dummy_property_map::dummy_property_map()
```

AST · строки 569–569

```
569 Инициализирует — : c(0)
569 Пустое тело функции.
```

<a id="sym-1732228"></a>

## boost::dummy_property_map::dummy_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 570 · function

```
boost::dummy_property_map::dummy_property_map(value_type cc)
```

AST · строки 570–570

```
570 Инициализирует — : c(cc)
570 Пустое тело функции.
```

<a id="sym-1732229"></a>

## boost::dummy_property_map::dummy_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 571 · function

```
boost::dummy_property_map::dummy_property_map(const dummy_property_map & x)
```

AST · строки 571–572

```
572 Инициализирует — : c(x.c)
572 Пустое тело функции.
```

<a id="sym-1732230"></a>

## boost::dummy_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 574 · function

```
reference boost::dummy_property_map::operator [](Vertex) const
```

Возвращает результат reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–574

```
574 Возвращает reference()
```

<a id="sym-1732231"></a>

## boost::property_map_function::property_map_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 585 · function

```
boost::property_map_function::property_map_function(const PropMap & pm)
```

AST · строки 585–585

```
585 Инициализирует — : pm(pm)
585 Пустое тело функции.
```

<a id="sym-1732232"></a>

## boost::property_map_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 587 · function

```
result_type boost::property_map_function::operator ()(const param_type & k) const
```

Возвращает результат get с аргументами pm, k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–587

```
587 Возвращает get(pm, k)
```

<a id="sym-1732233"></a>

## boost::make_property_map_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map.hpp, строка 592 · function

```
property_map_function<PropMap> boost::make_property_map_function(const PropMap & pm)
```

AST · строки 592–594

```
593 Возвращает property_map_function<PropMap>(pm)
```

<a id="sym-1732234"></a>

## boost::detail::lvalue_pmap_iter::lvalue_pmap_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map_iterator.hpp, строка 40 · function

```
boost::detail::lvalue_pmap_iter::lvalue_pmap_iter()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1732235"></a>

## boost::detail::lvalue_pmap_iter::lvalue_pmap_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map_iterator.hpp, строка 41 · function

```
boost::detail::lvalue_pmap_iter::lvalue_pmap_iter(Iterator const & it,LvaluePropertyMap m)
```

AST · строки 41–44

```
43 Инициализирует — : super_t(it), m_map(m)
44 Пустое тело функции.
```

<a id="sym-1732236"></a>

## boost::detail::lvalue_pmap_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map_iterator.hpp, строка 48 · function

```
super_t::reference boost::detail::lvalue_pmap_iter::dereference() const
```

AST · строки 48–51

```
50 Возвращает m_map[*(this->base_reference())]
```

<a id="sym-1732237"></a>

## boost::detail::readable_pmap_iter::readable_pmap_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map_iterator.hpp, строка 75 · function

```
boost::detail::readable_pmap_iter::readable_pmap_iter()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1732238"></a>

## boost::detail::readable_pmap_iter::readable_pmap_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map_iterator.hpp, строка 76 · function

```
boost::detail::readable_pmap_iter::readable_pmap_iter(Iterator const & it,ReadablePropertyMap m)
```

AST · строки 76–79

```
78 Инициализирует — : super_t(it), m_map(m)
79 Пустое тело функции.
```

<a id="sym-1732239"></a>

## boost::detail::readable_pmap_iter::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map_iterator.hpp, строка 83 · function

```
super_t::reference boost::detail::readable_pmap_iter::dereference() const
```

AST · строки 83–86

```
85 Возвращает get(m_map, *(this->base_reference()))
```

<a id="sym-1732240"></a>

## boost::make_property_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/property_map_iterator.hpp, строка 103 · function

```
property_map_iterator_generator<PropertyMap,Iterator>::type boost::make_property_map_iterator(PropertyMap pmap,Iterator iter)
```

AST · строки 103–108

```
105 Операция — typedef typename property_map_iterator_generator<PropertyMap, Iterator>::type Iter;
107 Возвращает Iter(iter, pmap)
```

<a id="sym-1732241"></a>

## boost::shared_array_property_map::shared_array_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/shared_array_property_map.hpp, строка 28 · function

```
boost::shared_array_property_map::shared_array_property_map()
```

AST · строки 28–28

```
28 Инициализирует — : data(), index()
28 Пустое тело функции.
```

<a id="sym-1732242"></a>

## boost::shared_array_property_map::shared_array_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/shared_array_property_map.hpp, строка 30 · function

```
boost::shared_array_property_map::shared_array_property_map(size_t n,const IndexMap & _id=IndexMap ())
```

AST · строки 30–33

```
33 Инициализирует — : data(new T[n]), index(_id)
33 Пустое тело функции.
```

<a id="sym-1732243"></a>

## boost::shared_array_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/shared_array_property_map.hpp, строка 35 · function

```
T & boost::shared_array_property_map::operator [](key_type v) const
```

Границы Ctags · строки 35–37

```
36 Возвращает data[get(index, v)]
```

<a id="sym-1732244"></a>

## boost::make_shared_array_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/shared_array_property_map.hpp, строка 46 · function

```
shared_array_property_map<T,IndexMap> boost::make_shared_array_property_map(size_t n,const T &,const IndexMap & index)
```

AST · строки 46–48

```
47 Возвращает shared_array_property_map<T, IndexMap>(n, index)
```

<a id="sym-1732245"></a>

## boost::transform_value_property_map::transform_value_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/transform_value_property_map.hpp, строка 42 · function

```
boost::transform_value_property_map::transform_value_property_map(Func f,PM pm)
```

AST · строки 42–42

```
42 Инициализирует — : f(f), pm(pm)
42 Пустое тело функции.
```

<a id="sym-1732246"></a>

## boost::transform_value_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/transform_value_property_map.hpp, строка 44 · function

```
reference boost::transform_value_property_map::operator [](const key_type & k) const
```

AST · строки 44–46

```
45 Возвращает f(get(pm, k))
```

<a id="sym-1732247"></a>

## boost::make_transform_value_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/transform_value_property_map.hpp, строка 55 · function

```
transform_value_property_map<Func,PM> boost::make_transform_value_property_map(const Func & f,const PM & pm)
```

AST · строки 55–57

```
56 Возвращает transform_value_property_map<Func, PM>(f, pm)
```

<a id="sym-1732248"></a>

## boost::make_transform_value_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/transform_value_property_map.hpp, строка 61 · function

```
transform_value_property_map<Func,PM,Ret> boost::make_transform_value_property_map(const Func & f,const PM & pm)
```

AST · строки 61–63

```
62 Возвращает transform_value_property_map<Func, PM, Ret>(f, pm)
```

<a id="sym-1732249"></a>

## boost::vector_property_map::vector_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 33 · function

```
boost::vector_property_map::vector_property_map(const IndexMap & index=IndexMap ())
```

AST · строки 33–35

```
34 Инициализирует — : store(new std::vector<T>()), index(index)
35 Пустое тело функции.
```

<a id="sym-1732250"></a>

## boost::vector_property_map::vector_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 37 · function

```
boost::vector_property_map::vector_property_map(unsigned initial_size,const IndexMap & index=IndexMap ())
```

AST · строки 37–40

```
39 Инициализирует — : store(new std::vector<T>(initial_size)), index(index)
40 Пустое тело функции.
```

<a id="sym-1732251"></a>

## boost::vector_property_map::storage_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 42 · function

```
std::vector<T>::iterator boost::vector_property_map::storage_begin()
```

Возвращает результат store->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает store->begin()
```

<a id="sym-1732252"></a>

## boost::vector_property_map::storage_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 47 · function

```
std::vector<T>::iterator boost::vector_property_map::storage_end()
```

Возвращает результат store->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает store->end()
```

<a id="sym-1732253"></a>

## boost::vector_property_map::storage_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 52 · function

```
std::vector<T>::const_iterator boost::vector_property_map::storage_begin() const
```

Возвращает результат store->begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает store->begin()
```

<a id="sym-1732254"></a>

## boost::vector_property_map::storage_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 57 · function

```
std::vector<T>::const_iterator boost::vector_property_map::storage_end() const
```

Возвращает результат store->end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает store->end()
```

<a id="sym-1732255"></a>

## boost::vector_property_map::get_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 62 · function

```
IndexMap & boost::vector_property_map::get_index_map()
```

Границы Ctags · строки 62–62

```
62 Возвращает index
```

<a id="sym-1732256"></a>

## boost::vector_property_map::get_index_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 63 · function

```
const IndexMap & boost::vector_property_map::get_index_map() const
```

Границы Ctags · строки 63–63

```
63 Возвращает index
```

<a id="sym-1732257"></a>

## boost::vector_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 70 · function

```
reference boost::vector_property_map::operator [](const key_type & v) const
```

AST · строки 70–76

```
71 Объявляет — typename property_traits<IndexMap>::value_type i = get(index, v);
72 Если (static_cast<unsigned>(i) >= store->size())
73   Вызывает store->resize(i + 1, T())
75 Возвращает (*store)[i]
```

<a id="sym-1732258"></a>

## boost::make_vector_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/vector_property_map.hpp, строка 90 · function

```
vector_property_map<T,IndexMap> boost::make_vector_property_map(IndexMap index)
```

AST · строки 90–93

```
92 Возвращает vector_property_map<T, IndexMap>(index)
```

<a id="sym-1732259"></a>

## boost::property_tree::detail::prepare_bad_path_what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/exception_implementation.hpp, строка 26 · function

```
std::string boost::property_tree::detail::prepare_bad_path_what(const std::string & what,const P & path)
```

AST · строки 26–30

```
29 Возвращает what + " (" + path.dump() + ")"
```

<a id="sym-1732260"></a>

## boost::property_tree::ptree_error::ptree_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/exception_implementation.hpp, строка 37 · function

```
boost::property_tree::ptree_error::ptree_error(const std::string & w)
```

AST · строки 37–40

```
37 Инициализирует — : std::runtime_error(w)
39 Пустое тело функции.
```

<a id="sym-1732261"></a>

## boost::property_tree::ptree_bad_data::ptree_bad_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/exception_implementation.hpp, строка 46 · function

```
boost::property_tree::ptree_bad_data::ptree_bad_data(const std::string & w,const D & d)
```

AST · строки 46–49

```
46 Инициализирует — : ptree_error(w), m_data(d)
48 Пустое тело функции.
```

<a id="sym-1732262"></a>

## boost::property_tree::ptree_bad_data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/exception_implementation.hpp, строка 52 · function

```
D boost::property_tree::ptree_bad_data::data() const
```

AST · строки 52–55

```
54 Возвращает boost::any_cast<D>(m_data)
```

<a id="sym-1732263"></a>

## boost::property_tree::ptree_bad_path::ptree_bad_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/exception_implementation.hpp, строка 61 · function

```
boost::property_tree::ptree_bad_path::ptree_bad_path(const std::string & w,const P & p)
```

AST · строки 61–65

```
61 Инициализирует — : ptree_error(detail::prepare_bad_path_what(w, p)), m_path(p)
63 Пустое тело функции.
```

<a id="sym-1732264"></a>

## boost::property_tree::ptree_bad_path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/exception_implementation.hpp, строка 68 · function

```
P boost::property_tree::ptree_bad_path::path() const
```

AST · строки 68–71

```
70 Возвращает boost::any_cast<P>(m_path)
```

<a id="sym-1732265"></a>

## boost::property_tree::file_parser_error::file_parser_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/file_parser_error.hpp, строка 30 · function

```
boost::property_tree::file_parser_error::file_parser_error(const std::string & msg,const std::string & file,unsigned long l)
```

AST · строки 30–36

```
32 Инициализирует — : ptree_error(format_what(msg, file, l)), m_message(msg), m_filename(file), m_line(l)
35 Пустое тело функции.
```

<a id="sym-1732266"></a>

## boost::property_tree::file_parser_error::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/file_parser_error.hpp, строка 43 · function

```
std::string boost::property_tree::file_parser_error::message() const
```

AST · строки 43–46

```
45 Возвращает m_message
```

<a id="sym-1732267"></a>

## boost::property_tree::file_parser_error::filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/file_parser_error.hpp, строка 49 · function

```
std::string boost::property_tree::file_parser_error::filename() const
```

AST · строки 49–52

```
51 Возвращает m_filename
```

<a id="sym-1732268"></a>

## boost::property_tree::file_parser_error::line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/file_parser_error.hpp, строка 55 · function

```
unsigned long boost::property_tree::file_parser_error::line() const
```

AST · строки 55–58

```
57 Возвращает m_line
```

<a id="sym-1732269"></a>

## boost::property_tree::file_parser_error::format_what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/file_parser_error.hpp, строка 67 · function

```
std::string boost::property_tree::file_parser_error::format_what(const std::string & msg,const std::string & file,unsigned long l)
```

AST · строки 67–77

```
71 Объявляет — std::stringstream stream;
72 Операция — stream << (file.empty() ? "<unspecified file>" : file.c_str())
73 Если (l > 0)
74   Операция — stream << '(' << l << ')'
75 Операция — stream << ": " << msg
76 Возвращает stream.str()
```

<a id="sym-1732270"></a>

## boost::property_tree::info_parser::info_parser_error::info_parser_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_error.hpp, строка 22 · function

```
boost::property_tree::info_parser::info_parser_error::info_parser_error(const std::string & message,const std::string & filename,unsigned long line)
```

AST · строки 22–27

```
24 Инициализирует — : file_parser_error(message, filename, line)
26 Пустое тело функции.
```

<a id="sym-1732271"></a>

## boost::property_tree::info_parser::expand_escapes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 28 · function

```
std::basic_string<typename std::iterator_traits<It>::value_type> boost::property_tree::info_parser::expand_escapes(It b,It e)
```

AST · строки 28–62

```
30 Операция — typedef typename std::iterator_traits<It>::value_type Ch;
31 Объявляет — std::basic_string<Ch> result;
32 Цикл с условием — while (b != e)
34   Если (*b == Ch('\\'))
36     Операция — ++b
37     Если (b == e)
39       Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "character expected after backslash", "", 0))
42     Иначе
42       Если (*b == Ch('0'))
42         Обновляет result операцией += с Ch('\0')
43       Иначе
43         Если (*b == Ch('a'))
43           Обновляет result операцией += с Ch('\a')
44         Иначе
44           Если (*b == Ch('b'))
44             Обновляет result операцией += с Ch('\b')
45           Иначе
45             Если (*b == Ch('f'))
45               Обновляет result операцией += с Ch('\f')
46             Иначе
46               Если (*b == Ch('n'))
46                 Обновляет result операцией += с Ch('\n')
47               Иначе
47                 Если (*b == Ch('r'))
47                   Обновляет result операцией += с Ch('\r')
48                 Иначе
48                   Если (*b == Ch('t'))
48                     Обновляет result операцией += с Ch('\t')
49                   Иначе
49                     Если (*b == Ch('v'))
49                       Обновляет result операцией += с Ch('\v')
50                     Иначе
50                       Если (*b == Ch('"'))
50                         Обновляет result операцией += с Ch('"')
51                       Иначе
51                         Если (*b == Ch('\''))
51                           Обновляет result операцией += с Ch('\'')
52                         Иначе
52                           Если (*b == Ch('\\'))
52                             Обновляет result операцией += с Ch('\\')
53                           Иначе
54                             Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "unknown escape sequence", "", 0))
57   Иначе
58     Обновляет result операцией += с *b
59   Операция — ++b
61 Возвращает result
```

<a id="sym-1732272"></a>

## boost::property_tree::info_parser::is_ascii_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 66 · function

```
bool boost::property_tree::info_parser::is_ascii_space(Ch c)
```

AST · строки 66–73

```
69 Объявляет — unsigned n = c;
70 Если (n > 127)
71   Возвращает false
72 Возвращает std::isspace(c) != 0
```

<a id="sym-1732273"></a>

## boost::property_tree::info_parser::skip_whitespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 77 · function

```
void boost::property_tree::info_parser::skip_whitespace(const Ch * & text)
```

AST · строки 77–82

```
79 Объявляет — using namespace std;
80 Цикл с условием — while (is_ascii_space(*text))
81   Операция — ++text
```

<a id="sym-1732274"></a>

## boost::property_tree::info_parser::read_word

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 86 · function

```
std::basic_string<Ch> boost::property_tree::info_parser::read_word(const Ch * & text)
```

AST · строки 86–94

```
88 Объявляет — using namespace std;
89 Вызывает skip_whitespace(text)
90 Объявляет — const Ch *start = text;
91 Цикл с условием — while (!is_ascii_space(*text) && *text != Ch(';') && *text != Ch('\0'))
92   Операция — ++text
93 Возвращает expand_escapes(start, text)
```

<a id="sym-1732275"></a>

## boost::property_tree::info_parser::read_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 98 · function

```
std::basic_string<Ch> boost::property_tree::info_parser::read_line(const Ch * & text)
```

AST · строки 98–108

```
100 Объявляет — using namespace std;
101 Вызывает skip_whitespace(text)
102 Объявляет — const Ch *start = text;
103 Цикл с условием — while (*text != Ch('\0') && *text != Ch(';'))
104   Операция — ++text
105 Цикл с условием — while (text > start && is_ascii_space(*(text - 1)))
106   Операция — --text
107 Возвращает expand_escapes(start, text)
```

<a id="sym-1732276"></a>

## boost::property_tree::info_parser::read_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 113 · function

```
std::basic_string<Ch> boost::property_tree::info_parser::read_string(const Ch * & text,bool * need_more_lines)
```

AST · строки 113–161

```
115 Вызывает skip_whitespace(text)
116 Если (*text == Ch('\"'))
120   Операция — ++text
123   Объявляет — bool escaped = false;
124   Объявляет — const Ch *start = text;
125   Цикл с условием — while ((escaped || *text != Ch('\"')) && *text != Ch('\0'))
127     Записывает в escaped значение (!escaped && *text == Ch('\\'))
128     Операция — ++text
132   Если (*text == Ch('\"'))
134     Объявляет — std::basic_string<Ch> result = expand_escapes(start, text++);
135     Вызывает skip_whitespace(text)
136     Если (*text == Ch('\\'))
138       Если (!need_more_lines)
139         Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "unexpected \\", "", 0))
141       Операция — ++text
142       Вызывает skip_whitespace(text)
143       Если (*text == Ch('\0') || *text == Ch(';'))
144         Записывает в *need_more_lines значение true
145       Иначе
146         Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "expected end of line after \\", "", 0))
149     Иначе
150       Если (need_more_lines)
151         Записывает в *need_more_lines значение false
152     Возвращает result
154   Иначе
155     Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "unexpected end of line", "", 0))
159 Иначе
160   Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error("expected \"", "", 0))
```

<a id="sym-1732277"></a>

## boost::property_tree::info_parser::read_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 165 · function

```
std::basic_string<Ch> boost::property_tree::info_parser::read_key(const Ch * & text)
```

AST · строки 165–172

```
167 Вызывает skip_whitespace(text)
168 Если (*text == Ch('\"'))
169   Возвращает read_string(text, NULL)
170 Иначе
171   Возвращает read_word(text)
```

<a id="sym-1732278"></a>

## boost::property_tree::info_parser::read_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 176 · function

```
std::basic_string<Ch> boost::property_tree::info_parser::read_data(const Ch * & text,bool * need_more_lines)
```

AST · строки 176–186

```
178 Вызывает skip_whitespace(text)
179 Если (*text == Ch('\"'))
180   Возвращает read_string(text, need_more_lines)
181 Иначе
183   Записывает в *need_more_lines значение false
184   Возвращает read_word(text)
```

<a id="sym-1732279"></a>

## boost::property_tree::info_parser::read_info_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_read.hpp, строка 190 · function

```
void boost::property_tree::info_parser::read_info_internal(std::basic_istream<Ch> & stream,Ptree & pt,const std::string & filename,int include_depth)
```

AST · строки 190–387

```
195 Операция — typedef std::basic_string<Ch> str_t;
197 Операция — enum state_t { s_key, // Parser expects key s_data, // Parser expects data s_data_cont // Parser expects data continuation }
203 Объявляет — unsigned long line_no = 0;
204 Объявляет — state_t state = s_key;
205 Объявляет — Ptree *last = NULL;
207 Объявляет — str_t line;
210 Объявляет — std::stack<Ptree *> stack;
211 Вызывает stack.push(&pt)
213 Защищённый блок — try
215   Цикл с условием — while (stream.good())
217     Операция — ++line_no
218     Вызывает std::getline(stream, line)
219     Если (!stream.good() && !stream.eof())
220       Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "read error", filename, line_no))
222     Объявляет — const Ch *text = line.c_str();
225     Вызывает skip_whitespace(text)
226     Если (*text == Ch('#'))
228       Операция — ++text
229       Объявляет — std::basic_string<Ch> directive = read_word(text);
230       Если (directive == convert_chtype<Ch, char>("include"))
232         Если (include_depth > 100)
233           Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "include depth too large, " "probably recursive include", filename, line_no))
238         Объявляет — str_t s = read_string(text, NULL);
239         Объявляет — std::string inc_name = convert_chtype<char, Ch>(s.c_str());
241         Объявляет — std::basic_ifstream<Ch> inc_stream(inc_name.c_str());
242         Если (!inc_stream.good())
243           Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "cannot open include file " + inc_name, filename, line_no))
246         Вызывает read_info_internal(inc_stream, *stack.top(), inc_name, include_depth + 1)
248       Иначе
249         Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "unknown directive", filename, line_no))
254       Вызывает skip_whitespace(text)
255       Если (*text != Ch('\0'))
256         Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "expected end of line", filename, line_no))
261       Переходит к следующей итерации — continue;
265     Цикл с условием — while (1)
268       Вызывает skip_whitespace(text)
269       Если (*text == Ch('\0') || *text == Ch(';'))
270         Если (state == s_data)
271           Записывает в state значение s_key
272         Выходит из ближайшего цикла или switch — break;
276       Выбор ветви — switch (state)
280         Ветка s_key
283           Если (*text == Ch('{'))
285             Если (!last)
286               Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error("unexpected {", "", 0))
287             Вызывает stack.push(last)
288             Записывает в last значение NULL
289             Операция — ++text
291           Иначе
291             Если (*text == Ch('}'))
293               Если (stack.size() <= 1)
294                 Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error("unmatched }", "", 0))
295               Вызывает stack.pop()
296               Записывает в last значение NULL
297               Операция — ++text
299             Иначе
301               Объявляет — std::basic_string<Ch> key = read_key(text);
302               Записывает в last значение &stack.top()->push_back( std::make_pair(key, Ptree()))->second
304               Записывает в state значение s_data
307           Операция — ;
307           Выходит из ближайшего цикла или switch — break;
310         Ветка s_data
314           Вызывает BOOST_ASSERT(last)
316           Если (*text == Ch('{'))
318             Вызывает stack.push(last)
319             Записывает в last значение NULL
320             Операция — ++text
321             Записывает в state значение s_key
323           Иначе
323             Если (*text == Ch('}'))
325               Если (stack.size() <= 1)
326                 Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error("unmatched }", "", 0))
327               Вызывает stack.pop()
328               Записывает в last значение NULL
329               Операция — ++text
330               Записывает в state значение s_key
332             Иначе
334               Объявляет — bool need_more_lines;
335               Объявляет — std::basic_string<Ch> data = read_data(text, &need_more_lines);
336               Записывает в last->data() значение data
337               Записывает в state значение need_more_lines ? s_data_cont : s_key
341           Операция — ;
341           Выходит из ближайшего цикла или switch — break;
344         Ветка s_data_cont
348           Вызывает BOOST_ASSERT(last)
350           Если (*text == Ch('\"'))
352             Объявляет — bool need_more_lines;
353             Объявляет — std::basic_string<Ch> data = read_string(text, &need_more_lines);
354             Вызывает last->put_value(last->template get_value<std::basic_string<Ch> >() + data)
355             Записывает в state значение need_more_lines ? s_data_cont : s_key
357           Иначе
358             Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error("expected \" after \\ in previous line", "", 0))
360           Операция — ;
360           Выходит из ближайшего цикла или switch — break;
363         Ветка default
364           Вызывает BOOST_ASSERT(0)
371   Если (stack.size() != 1)
372     Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error("unmatched {", "", 0))
375   Обработчик исключения — catch (info_parser_error &e)
378     Если (e.line() == 0)
380       Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error(e.message(), filename, line_no))
382     Иначе
383       Вызывает BOOST_PROPERTY_TREE_THROW(e)
```

<a id="sym-1732280"></a>

## boost::property_tree::info_parser::convert_chtype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_utils.hpp, строка 19 · function

```
std::basic_string<ChDest> boost::property_tree::info_parser::convert_chtype(const ChSrc * text)
```

AST · строки 19–28

```
21 Объявляет — std::basic_string<ChDest> result;
22 Цикл с условием — while (*text)
24   Обновляет result операцией += с ChDest(*text)
25   Операция — ++text
27 Возвращает result
```

<a id="sym-1732281"></a>

## boost::property_tree::info_parser::write_info_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_write.hpp, строка 23 · function

```
void boost::property_tree::info_parser::write_info_indent(std::basic_ostream<Ch> & stream,int indent,const info_writer_settings<Ch> & settings)
```

AST · строки 23–29

```
28 Операция — stream << std::basic_string<Ch>(indent * settings.indent_count, settings.indent_char)
```

<a id="sym-1732282"></a>

## boost::property_tree::info_parser::create_escapes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_write.hpp, строка 33 · function

```
std::basic_string<Ch> boost::property_tree::info_parser::create_escapes(const std::basic_string<Ch> & s)
```

AST · строки 33–54

```
35 Объявляет — std::basic_string<Ch> result;
36 Объявляет — typename std::basic_string<Ch>::const_iterator b = s.begin();
37 Объявляет — typename std::basic_string<Ch>::const_iterator e = s.end();
38 Цикл с условием — while (b != e)
40   Если (*b == Ch('\0'))
40     Операция — result += Ch('\\'), result += Ch('0')
41   Иначе
41     Если (*b == Ch('\a'))
41       Операция — result += Ch('\\'), result += Ch('a')
42     Иначе
42       Если (*b == Ch('\b'))
42         Операция — result += Ch('\\'), result += Ch('b')
43       Иначе
43         Если (*b == Ch('\f'))
43           Операция — result += Ch('\\'), result += Ch('f')
44         Иначе
44           Если (*b == Ch('\n'))
44             Операция — result += Ch('\\'), result += Ch('n')
45           Иначе
45             Если (*b == Ch('\r'))
45               Операция — result += Ch('\\'), result += Ch('r')
46             Иначе
46               Если (*b == Ch('\v'))
46                 Операция — result += Ch('\\'), result += Ch('v')
47               Иначе
47                 Если (*b == Ch('"'))
47                   Операция — result += Ch('\\'), result += Ch('"')
48                 Иначе
48                   Если (*b == Ch('\\'))
48                     Операция — result += Ch('\\'), result += Ch('\\')
49                   Иначе
50                     Обновляет result операцией += с *b
51   Операция — ++b
53 Возвращает result
```

<a id="sym-1732283"></a>

## boost::property_tree::info_parser::is_simple_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_write.hpp, строка 57 · function

```
bool boost::property_tree::info_parser::is_simple_key(const std::basic_string<Ch> & key)
```

AST · строки 57–61

```
59 Объявляет — const static std::basic_string<Ch> chars = convert_chtype<Ch, char>(" \t{};\n\"");
60 Возвращает !key.empty() && key.find_first_of(chars) == key.npos
```

<a id="sym-1732284"></a>

## boost::property_tree::info_parser::is_simple_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_write.hpp, строка 64 · function

```
bool boost::property_tree::info_parser::is_simple_data(const std::basic_string<Ch> & data)
```

AST · строки 64–68

```
66 Объявляет — const static std::basic_string<Ch> chars = convert_chtype<Ch, char>(" \t{};\n\"");
67 Возвращает !data.empty() && data.find_first_of(chars) == data.npos
```

<a id="sym-1732285"></a>

## boost::property_tree::info_parser::write_info_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_write.hpp, строка 71 · function

```
void boost::property_tree::info_parser::write_info_helper(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,int indent,const info_writer_settings<typename Ptree::key_type::value_type> & settings)
```

AST · строки 71–134

```
78 Операция — typedef typename Ptree::key_type::value_type Ch;
81 Если (indent >= 0)
83   Если (!pt.data().empty())
85     Объявляет — std::basic_string<Ch> data = create_escapes(pt.template get_value<std::basic_string<Ch> >());
86     Если (is_simple_data(data))
87       Операция — stream << Ch(' ') << data << Ch('\n')
88     Иначе
89       Операция — stream << Ch(' ') << Ch('\"') << data << Ch('\"') << Ch('\n')
91   Иначе
91     Если (pt.empty())
92       Операция — stream << Ch(' ') << Ch('\"') << Ch('\"') << Ch('\n')
93     Иначе
94       Операция — stream << Ch('\n')
98 Если (!pt.empty())
102   Если (indent >= 0)
104     Вызывает write_info_indent( stream, indent, settings)
105     Операция — stream << Ch('{') << Ch('\n')
109   Объявляет — typename Ptree::const_iterator it = pt.begin();
110   Цикл — for (; it != pt.end(); ++it)
114     Объявляет — std::basic_string<Ch> key = create_escapes(it->first);
115     Вызывает write_info_indent( stream, indent+1, settings)
116     Если (is_simple_key(key))
117       Операция — stream << key
118     Иначе
119       Операция — stream << Ch('\"') << key << Ch('\"')
122     Вызывает write_info_helper(stream, it->second, indent + 1, settings)
127   Если (indent >= 0)
129     Вызывает write_info_indent( stream, indent, settings)
130     Операция — stream << Ch('}') << Ch('\n')
```

<a id="sym-1732286"></a>

## boost::property_tree::info_parser::write_info_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_write.hpp, строка 138 · function

```
void boost::property_tree::info_parser::write_info_internal(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,const std::string & filename,const info_writer_settings<typename Ptree::key_type::value_type> & settings)
```

AST · строки 138–147

```
143 Вызывает write_info_helper(stream, pt, -1, settings)
144 Вызывает stream.flush()
145 Если (!stream.good())
146   Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error("write error", filename, 0))
```

<a id="sym-1732287"></a>

## boost::property_tree::info_parser::info_writer_settings::info_writer_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_writer_settings.hpp, строка 23 · function

```
boost::property_tree::info_parser::info_writer_settings::info_writer_settings(Ch indent_char=Ch (' '),unsigned indent_count=4)
```

AST · строки 23–27

```
23 Инициализирует — : indent_char(indent_char), indent_count(indent_count)
26 Пустое тело функции.
```

<a id="sym-1732288"></a>

## boost::property_tree::info_parser::info_writer_make_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/info_parser_writer_settings.hpp, строка 33 · function

```
info_writer_settings<Ch> boost::property_tree::info_parser::info_writer_make_settings(Ch indent_char=Ch (' '),unsigned indent_count=4)
```

AST · строки 33–36

```
35 Возвращает info_writer_settings<Ch>(indent_char, indent_count)
```

<a id="sym-1732289"></a>

## boost::property_tree::basic_ptree::subs::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 39 · prototype

```
boost::property_tree::basic_ptree::subs::BOOST_STATIC_CONSTANT(unsigned,first_offset=offsetof (value_type,first))
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
MSVC 10 has moved std::pair's members to a base
class. Unfortunately this does break the interface.
```

<a id="sym-1732290"></a>

## boost::property_tree::basic_ptree::subs::ch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 63 · function

```
base_container & boost::property_tree::basic_ptree::subs::ch(self_type * s)
```

Границы Ctags · строки 63–65

```
64 Возвращает *static_cast<base_container*>(s->m_children)
```

<a id="sym-1732291"></a>

## boost::property_tree::basic_ptree::subs::ch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 66 · function

```
const base_container & boost::property_tree::basic_ptree::subs::ch(const self_type * s)
```

Границы Ctags · строки 66–68

```
67 Возвращает *static_cast<const base_container*>(s->m_children)
```

<a id="sym-1732292"></a>

## boost::property_tree::basic_ptree::subs::assoc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 69 · function

```
by_name_index & boost::property_tree::basic_ptree::subs::assoc(self_type * s)
```

Границы Ctags с фрагментами · строки 69–71

```
70 Возвращает ch(s).BOOST_NESTED_TEMPLATE
70 Вызывает get<by_name>()
```

<a id="sym-1732293"></a>

## boost::property_tree::basic_ptree::subs::assoc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 72 · function

```
const by_name_index & boost::property_tree::basic_ptree::subs::assoc(const self_type * s)
```

Границы Ctags с фрагментами · строки 72–74

```
73 Возвращает ch(s).BOOST_NESTED_TEMPLATE
73 Вызывает get<by_name>()
```

<a id="sym-1732294"></a>

## boost::property_tree::basic_ptree::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 86 · function

```
boost::property_tree::basic_ptree::iterator::iterator()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1732295"></a>

## boost::property_tree::basic_ptree::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 87 · function

```
boost::property_tree::basic_ptree::iterator::iterator(typename iterator::base_type b)
```

AST · строки 87–89

```
88 Инициализирует — : iterator::iterator_adaptor_(b)
89 Пустое тело функции.
```

<a id="sym-1732296"></a>

## boost::property_tree::basic_ptree::iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 90 · function

```
reference boost::property_tree::basic_ptree::iterator::dereference() const
```

AST · строки 90–97

```
96 Возвращает const_cast<reference>(*this->base_reference())
```

<a id="sym-1732297"></a>

## boost::property_tree::basic_ptree::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 104 · function

```
boost::property_tree::basic_ptree::const_iterator::const_iterator()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1732298"></a>

## boost::property_tree::basic_ptree::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 105 · function

```
boost::property_tree::basic_ptree::const_iterator::const_iterator(typename const_iterator::base_type b)
```

AST · строки 105–107

```
106 Инициализирует — : const_iterator::iterator_adaptor_(b)
107 Пустое тело функции.
```

<a id="sym-1732299"></a>

## boost::property_tree::basic_ptree::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 108 · function

```
boost::property_tree::basic_ptree::const_iterator::const_iterator(iterator b)
```

AST · строки 108–110

```
109 Инициализирует — : const_iterator::iterator_adaptor_(b.base())
110 Пустое тело функции.
```

<a id="sym-1732300"></a>

## boost::property_tree::basic_ptree::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 117 · function

```
boost::property_tree::basic_ptree::reverse_iterator::reverse_iterator()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1732301"></a>

## boost::property_tree::basic_ptree::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 118 · function

```
boost::property_tree::basic_ptree::reverse_iterator::reverse_iterator(iterator b)
```

AST · строки 118–120

```
119 Инициализирует — : boost::reverse_iterator<iterator>(b)
120 Пустое тело функции.
```

<a id="sym-1732302"></a>

## boost::property_tree::basic_ptree::const_reverse_iterator::const_reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 127 · function

```
boost::property_tree::basic_ptree::const_reverse_iterator::const_reverse_iterator()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1732303"></a>

## boost::property_tree::basic_ptree::const_reverse_iterator::const_reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 128 · function

```
boost::property_tree::basic_ptree::const_reverse_iterator::const_reverse_iterator(const_iterator b)
```

AST · строки 128–130

```
129 Инициализирует — : boost::reverse_iterator<const_iterator>(b)
130 Пустое тело функции.
```

<a id="sym-1732304"></a>

## boost::property_tree::basic_ptree::const_reverse_iterator::const_reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 131 · function

```
boost::property_tree::basic_ptree::const_reverse_iterator::const_reverse_iterator(typename basic_ptree<K,D,C>::reverse_iterator b)
```

AST · строки 131–134

```
133 Инициализирует — : boost::reverse_iterator<const_iterator>(b)
134 Пустое тело функции.
```

<a id="sym-1732305"></a>

## boost::property_tree::basic_ptree::assoc_iterator::assoc_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 149 · function

```
boost::property_tree::basic_ptree::assoc_iterator::assoc_iterator()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1732306"></a>

## boost::property_tree::basic_ptree::assoc_iterator::assoc_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 150 · function

```
boost::property_tree::basic_ptree::assoc_iterator::assoc_iterator(typename assoc_iterator::base_type b)
```

AST · строки 150–152

```
151 Инициализирует — : assoc_iterator::iterator_adaptor_(b)
152 Пустое тело функции.
```

<a id="sym-1732307"></a>

## boost::property_tree::basic_ptree::assoc_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 153 · function

```
reference boost::property_tree::basic_ptree::assoc_iterator::dereference() const
```

AST · строки 153–156

```
155 Возвращает const_cast<reference>(*this->base_reference())
```

<a id="sym-1732308"></a>

## boost::property_tree::basic_ptree::const_assoc_iterator::const_assoc_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 164 · function

```
boost::property_tree::basic_ptree::const_assoc_iterator::const_assoc_iterator()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1732309"></a>

## boost::property_tree::basic_ptree::const_assoc_iterator::const_assoc_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 165 · function

```
boost::property_tree::basic_ptree::const_assoc_iterator::const_assoc_iterator(typename const_assoc_iterator::base_type b)
```

AST · строки 165–168

```
167 Инициализирует — : const_assoc_iterator::iterator_adaptor_(b)
168 Пустое тело функции.
```

<a id="sym-1732310"></a>

## boost::property_tree::basic_ptree::const_assoc_iterator::const_assoc_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 169 · function

```
boost::property_tree::basic_ptree::const_assoc_iterator::const_assoc_iterator(assoc_iterator b)
```

AST · строки 169–171

```
170 Инициализирует — : const_assoc_iterator::iterator_adaptor_(b.base())
171 Пустое тело функции.
```

<a id="sym-1732311"></a>

## boost::property_tree::basic_ptree::basic_ptree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 181 · function

```
boost::property_tree::basic_ptree::basic_ptree()
```

AST · строки 181–184

```
182 Инициализирует — : m_children(new typename subs::base_container)
183 Пустое тело функции.
```

<a id="sym-1732312"></a>

## boost::property_tree::basic_ptree::basic_ptree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 187 · function

```
boost::property_tree::basic_ptree::basic_ptree(const data_type & d)
```

AST · строки 187–190

```
188 Инициализирует — : m_data(d), m_children(new typename subs::base_container)
189 Пустое тело функции.
```

<a id="sym-1732313"></a>

## boost::property_tree::basic_ptree::basic_ptree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 193 · function

```
boost::property_tree::basic_ptree::basic_ptree(const basic_ptree<K,D,C> & rhs)
```

AST · строки 193–197

```
194 Инициализирует — : m_data(rhs.m_data), m_children(new typename subs::base_container(subs::ch(&rhs)))
196 Пустое тело функции.
```

<a id="sym-1732314"></a>

## boost::property_tree::basic_ptree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 201 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::operator =(const basic_ptree<K,D,C> & rhs)
```

AST · строки 201–205

```
203 Вызывает self_type(rhs).swap(*this)
204 Возвращает *this
```

<a id="sym-1732315"></a>

## boost::property_tree::basic_ptree::~basic_ptree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 208 · function

```
boost::property_tree::basic_ptree::~basic_ptree()
```

AST · строки 208–211

```
210 Операция — delete &subs::ch(this)
```

<a id="sym-1732316"></a>

## boost::property_tree::basic_ptree::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 214 · function

```
void boost::property_tree::basic_ptree::swap(basic_ptree<K,D,C> & rhs)
```

AST · строки 214–219

```
216 Вызывает boost::core::invoke_swap(m_data, rhs.m_data)
218 Вызывает std::swap(m_children, rhs.m_children)
```

<a id="sym-1732317"></a>

## boost::property_tree::basic_ptree::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 225 · function

```
basic_ptree<K,D,C>::size_type boost::property_tree::basic_ptree::size() const
```

AST · строки 225–228

```
227 Возвращает subs::ch(this).size()
```

<a id="sym-1732318"></a>

## boost::property_tree::basic_ptree::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 232 · function

```
basic_ptree<K,D,C>::size_type boost::property_tree::basic_ptree::max_size() const
```

AST · строки 232–235

```
234 Возвращает subs::ch(this).max_size()
```

<a id="sym-1732319"></a>

## boost::property_tree::basic_ptree::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 238 · function

```
bool boost::property_tree::basic_ptree::empty() const
```

AST · строки 238–241

```
240 Возвращает subs::ch(this).empty()
```

<a id="sym-1732320"></a>

## boost::property_tree::basic_ptree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 245 · function

```
basic_ptree<K,D,C>::iterator boost::property_tree::basic_ptree::begin()
```

AST · строки 245–248

```
247 Возвращает iterator(subs::ch(this).begin())
```

<a id="sym-1732321"></a>

## boost::property_tree::basic_ptree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 252 · function

```
basic_ptree<K,D,C>::const_iterator boost::property_tree::basic_ptree::begin() const
```

AST · строки 252–255

```
254 Возвращает const_iterator(subs::ch(this).begin())
```

<a id="sym-1732322"></a>

## boost::property_tree::basic_ptree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 259 · function

```
basic_ptree<K,D,C>::iterator boost::property_tree::basic_ptree::end()
```

AST · строки 259–262

```
261 Возвращает iterator(subs::ch(this).end())
```

<a id="sym-1732323"></a>

## boost::property_tree::basic_ptree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 266 · function

```
basic_ptree<K,D,C>::const_iterator boost::property_tree::basic_ptree::end() const
```

AST · строки 266–269

```
268 Возвращает const_iterator(subs::ch(this).end())
```

<a id="sym-1732324"></a>

## boost::property_tree::basic_ptree::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 273 · function

```
basic_ptree<K,D,C>::reverse_iterator boost::property_tree::basic_ptree::rbegin()
```

AST · строки 273–276

```
275 Возвращает reverse_iterator(this->end())
```

<a id="sym-1732325"></a>

## boost::property_tree::basic_ptree::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 280 · function

```
basic_ptree<K,D,C>::const_reverse_iterator boost::property_tree::basic_ptree::rbegin() const
```

AST · строки 280–283

```
282 Возвращает const_reverse_iterator(this->end())
```

<a id="sym-1732326"></a>

## boost::property_tree::basic_ptree::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 287 · function

```
basic_ptree<K,D,C>::reverse_iterator boost::property_tree::basic_ptree::rend()
```

AST · строки 287–290

```
289 Возвращает reverse_iterator(this->begin())
```

<a id="sym-1732327"></a>

## boost::property_tree::basic_ptree::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 294 · function

```
basic_ptree<K,D,C>::const_reverse_iterator boost::property_tree::basic_ptree::rend() const
```

AST · строки 294–297

```
296 Возвращает const_reverse_iterator(this->begin())
```

<a id="sym-1732328"></a>

## boost::property_tree::basic_ptree::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 301 · function

```
basic_ptree<K,D,C>::value_type & boost::property_tree::basic_ptree::front()
```

AST · строки 301–304

```
303 Возвращает const_cast<value_type&>(subs::ch(this).front())
```

<a id="sym-1732329"></a>

## boost::property_tree::basic_ptree::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 308 · function

```
const typename basic_ptree<K,D,C>::value_type & boost::property_tree::basic_ptree::front() const
```

AST · строки 308–311

```
310 Возвращает subs::ch(this).front()
```

<a id="sym-1732330"></a>

## boost::property_tree::basic_ptree::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 315 · function

```
basic_ptree<K,D,C>::value_type & boost::property_tree::basic_ptree::back()
```

AST · строки 315–318

```
317 Возвращает const_cast<value_type&>(subs::ch(this).back())
```

<a id="sym-1732331"></a>

## boost::property_tree::basic_ptree::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 322 · function

```
const typename basic_ptree<K,D,C>::value_type & boost::property_tree::basic_ptree::back() const
```

AST · строки 322–325

```
324 Возвращает subs::ch(this).back()
```

<a id="sym-1732332"></a>

## boost::property_tree::basic_ptree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 329 · function

```
basic_ptree<K,D,C>::iterator boost::property_tree::basic_ptree::insert(iterator where,const value_type & value)
```

AST · строки 329–332

```
331 Возвращает iterator(subs::ch(this).insert(where.base(), value).first)
```

<a id="sym-1732333"></a>

## boost::property_tree::basic_ptree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 336 · function

```
void boost::property_tree::basic_ptree::insert(iterator where,It first,It last)
```

AST · строки 336–339

```
338 Вызывает subs::ch(this).insert(where.base(), first, last)
```

<a id="sym-1732334"></a>

## boost::property_tree::basic_ptree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 343 · function

```
basic_ptree<K,D,C>::iterator boost::property_tree::basic_ptree::erase(iterator where)
```

AST · строки 343–346

```
345 Возвращает iterator(subs::ch(this).erase(where.base()))
```

<a id="sym-1732335"></a>

## boost::property_tree::basic_ptree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 350 · function

```
basic_ptree<K,D,C>::iterator boost::property_tree::basic_ptree::erase(iterator first,iterator last)
```

AST · строки 350–353

```
352 Возвращает iterator(subs::ch(this).erase(first.base(), last.base()))
```

<a id="sym-1732336"></a>

## boost::property_tree::basic_ptree::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 357 · function

```
basic_ptree<K,D,C>::iterator boost::property_tree::basic_ptree::push_front(const value_type & value)
```

AST · строки 357–360

```
359 Возвращает iterator(subs::ch(this).push_front(value).first)
```

<a id="sym-1732337"></a>

## boost::property_tree::basic_ptree::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 364 · function

```
basic_ptree<K,D,C>::iterator boost::property_tree::basic_ptree::push_back(const value_type & value)
```

AST · строки 364–367

```
366 Возвращает iterator(subs::ch(this).push_back(value).first)
```

<a id="sym-1732338"></a>

## boost::property_tree::basic_ptree::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 370 · function

```
void boost::property_tree::basic_ptree::pop_front()
```

AST · строки 370–373

```
372 Вызывает subs::ch(this).pop_front()
```

<a id="sym-1732339"></a>

## boost::property_tree::basic_ptree::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 376 · function

```
void boost::property_tree::basic_ptree::pop_back()
```

AST · строки 376–379

```
378 Вызывает subs::ch(this).pop_back()
```

<a id="sym-1732340"></a>

## boost::property_tree::basic_ptree::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 382 · function

```
void boost::property_tree::basic_ptree::reverse()
```

AST · строки 382–385

```
384 Вызывает subs::ch(this).reverse()
```

<a id="sym-1732341"></a>

## boost::property_tree::impl::by_first::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 392 · function

```
bool boost::property_tree::impl::by_first::operator ()(const P & lhs,const P & rhs) const
```

Результат определяет оператор < для левого операнда lhs.first и правого операнда rhs.first.

AST · строки 392–394

```
393 Возвращает lhs.first < rhs.first
```

<a id="sym-1732342"></a>

## boost::property_tree::impl::equal_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 401 · function

```
bool boost::property_tree::impl::equal_pred::operator ()(const P & lhs,const P & rhs) const
```

AST · строки 401–406

```
402 Объявляет — C c;
403 Возвращает !c(lhs.first, rhs.first) && !c(rhs.first, lhs.first) && lhs.second == rhs.second
```

<a id="sym-1732343"></a>

## boost::property_tree::impl::equal_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 410 · function

```
bool boost::property_tree::impl::equal_children(const MI & ch1,const MI & ch2)
```

AST · строки 410–414

```
412 Возвращает std::equal(ch1.begin(), ch1.end(), ch2.begin(), equal_pred<C>())
```

<a id="sym-1732344"></a>

## boost::property_tree::basic_ptree::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 418 · function

```
void boost::property_tree::basic_ptree::sort()
```

AST · строки 418–421

```
420 Вызывает sort(impl::by_first())
```

<a id="sym-1732345"></a>

## boost::property_tree::basic_ptree::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 425 · function

```
void boost::property_tree::basic_ptree::sort(Compare comp)
```

AST · строки 425–428

```
427 Вызывает subs::ch(this).sort(comp)
```

<a id="sym-1732346"></a>

## boost::property_tree::basic_ptree::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 433 · function

```
bool boost::property_tree::basic_ptree::operator ==(const basic_ptree<K,D,C> & rhs) const
```

AST · строки 433–439

```
437 Возвращает size() == rhs.size() && data() == rhs.data() && impl::equal_children<C>(subs::ch(this), subs::ch(&rhs))
```

<a id="sym-1732347"></a>

## boost::property_tree::basic_ptree::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 442 · function

```
bool boost::property_tree::basic_ptree::operator !=(const basic_ptree<K,D,C> & rhs) const
```

AST · строки 442–446

```
445 Возвращает !(*this == rhs)
```

<a id="sym-1732348"></a>

## boost::property_tree::basic_ptree::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 452 · function

```
basic_ptree<K,D,C>::assoc_iterator boost::property_tree::basic_ptree::ordered_begin()
```

AST · строки 452–455

```
454 Возвращает assoc_iterator(subs::assoc(this).begin())
```

<a id="sym-1732349"></a>

## boost::property_tree::basic_ptree::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 459 · function

```
basic_ptree<K,D,C>::const_assoc_iterator boost::property_tree::basic_ptree::ordered_begin() const
```

AST · строки 459–462

```
461 Возвращает const_assoc_iterator(subs::assoc(this).begin())
```

<a id="sym-1732350"></a>

## boost::property_tree::basic_ptree::not_found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 466 · function

```
basic_ptree<K,D,C>::assoc_iterator boost::property_tree::basic_ptree::not_found()
```

AST · строки 466–469

```
468 Возвращает assoc_iterator(subs::assoc(this).end())
```

<a id="sym-1732351"></a>

## boost::property_tree::basic_ptree::not_found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 473 · function

```
basic_ptree<K,D,C>::const_assoc_iterator boost::property_tree::basic_ptree::not_found() const
```

AST · строки 473–476

```
475 Возвращает const_assoc_iterator(subs::assoc(this).end())
```

<a id="sym-1732352"></a>

## boost::property_tree::basic_ptree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 480 · function

```
basic_ptree<K,D,C>::assoc_iterator boost::property_tree::basic_ptree::find(const key_type & key)
```

AST · строки 480–483

```
482 Возвращает assoc_iterator(subs::assoc(this).find(key))
```

<a id="sym-1732353"></a>

## boost::property_tree::basic_ptree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 487 · function

```
basic_ptree<K,D,C>::const_assoc_iterator boost::property_tree::basic_ptree::find(const key_type & key) const
```

AST · строки 487–490

```
489 Возвращает const_assoc_iterator(subs::assoc(this).find(key))
```

<a id="sym-1732354"></a>

## boost::property_tree::basic_ptree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 496 · function

```
std::pair<typename basic_ptree<K,D,C>::assoc_iterator,typename basic_ptree<K,D,C>::assoc_iterator> boost::property_tree::basic_ptree::equal_range(const key_type & key)
```

AST · строки 496–503

```
498 Объявляет — std::pair<typename subs::by_name_index::iterator, typename subs::by_name_index::iterator> r( subs::assoc(this).equal_range(key));
501 Возвращает std::pair<assoc_iterator, assoc_iterator>( assoc_iterator(r.first), assoc_iterator(r.second))
```

<a id="sym-1732355"></a>

## boost::property_tree::basic_ptree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 509 · function

```
std::pair<typename basic_ptree<K,D,C>::const_assoc_iterator,typename basic_ptree<K,D,C>::const_assoc_iterator> boost::property_tree::basic_ptree::equal_range(const key_type & key) const
```

AST · строки 509–516

```
511 Объявляет — std::pair<typename subs::by_name_index::const_iterator, typename subs::by_name_index::const_iterator> r( subs::assoc(this).equal_range(key));
514 Возвращает std::pair<const_assoc_iterator, const_assoc_iterator>( const_assoc_iterator(r.first), const_assoc_iterator(r.second))
```

<a id="sym-1732356"></a>

## boost::property_tree::basic_ptree::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 520 · function

```
basic_ptree<K,D,C>::size_type boost::property_tree::basic_ptree::count(const key_type & key) const
```

AST · строки 520–523

```
522 Возвращает subs::assoc(this).count(key)
```

<a id="sym-1732357"></a>

## boost::property_tree::basic_ptree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 527 · function

```
basic_ptree<K,D,C>::size_type boost::property_tree::basic_ptree::erase(const key_type & key)
```

AST · строки 527–530

```
529 Возвращает subs::assoc(this).erase(key)
```

<a id="sym-1732358"></a>

## boost::property_tree::basic_ptree::to_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 534 · function

```
basic_ptree<K,D,C>::iterator boost::property_tree::basic_ptree::to_iterator(assoc_iterator ai)
```

AST с фрагментами · строки 534–538

```
536 Возвращает iterator(subs::ch(this). BOOST_NESTED_TEMPLATE project<0>(ai.base()))
```

<a id="sym-1732359"></a>

## boost::property_tree::basic_ptree::to_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 542 · function

```
basic_ptree<K,D,C>::const_iterator boost::property_tree::basic_ptree::to_iterator(const_assoc_iterator ai) const
```

AST с фрагментами · строки 542–546

```
544 Возвращает const_iterator(subs::ch(this). BOOST_NESTED_TEMPLATE project<0>(ai.base()))
```

<a id="sym-1732360"></a>

## boost::property_tree::basic_ptree::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 552 · function

```
basic_ptree<K,D,C>::data_type & boost::property_tree::basic_ptree::data()
```

AST · строки 552–555

```
554 Возвращает m_data
```

<a id="sym-1732361"></a>

## boost::property_tree::basic_ptree::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 559 · function

```
const typename basic_ptree<K,D,C>::data_type & boost::property_tree::basic_ptree::data() const
```

AST · строки 559–562

```
561 Возвращает m_data
```

<a id="sym-1732362"></a>

## boost::property_tree::basic_ptree::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 565 · function

```
void boost::property_tree::basic_ptree::clear()
```

AST · строки 565–569

```
567 Записывает в m_data значение data_type()
568 Вызывает subs::ch(this).clear()
```

<a id="sym-1732363"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 573 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::get_child(const path_type & path)
```

AST · строки 573–581

```
575 Объявляет — path_type p(path);
576 Объявляет — self_type *n = walk_path(p);
577 Если (!n)
578   Вызывает BOOST_PROPERTY_TREE_THROW(ptree_bad_path("No such node", path))
580 Возвращает *n
```

<a id="sym-1732364"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 585 · function

```
const basic_ptree<K,D,C> & boost::property_tree::basic_ptree::get_child(const path_type & path) const
```

AST · строки 585–588

```
587 Возвращает const_cast<self_type*>(this)->get_child(path)
```

<a id="sym-1732365"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 592 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::get_child(const path_type & path,self_type & default_value)
```

AST · строки 592–598

```
595 Объявляет — path_type p(path);
596 Объявляет — self_type *n = walk_path(p);
597 Возвращает n ? *n : default_value
```

<a id="sym-1732366"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 602 · function

```
const basic_ptree<K,D,C> & boost::property_tree::basic_ptree::get_child(const path_type & path,const self_type & default_value) const
```

AST · строки 602–607

```
605 Возвращает const_cast<self_type*>(this)->get_child(path, const_cast<self_type&>(default_value))
```

<a id="sym-1732367"></a>

## boost::property_tree::basic_ptree::get_child_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 612 · function

```
optional<basic_ptree<K,D,C> &> boost::property_tree::basic_ptree::get_child_optional(const path_type & path)
```

AST · строки 612–620

```
614 Объявляет — path_type p(path);
615 Объявляет — self_type *n = walk_path(p);
616 Если (!n)
617   Возвращает optional<self_type&>()
619 Возвращает *n
```

<a id="sym-1732368"></a>

## boost::property_tree::basic_ptree::get_child_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 624 · function

```
optional<const basic_ptree<K,D,C> &> boost::property_tree::basic_ptree::get_child_optional(const path_type & path) const
```

AST · строки 624–632

```
626 Объявляет — path_type p(path);
627 Объявляет — self_type *n = walk_path(p);
628 Если (!n)
629   Возвращает optional<const self_type&>()
631 Возвращает *n
```

<a id="sym-1732369"></a>

## boost::property_tree::basic_ptree::put_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 636 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::put_child(const path_type & path,const self_type & value)
```

AST · строки 636–650

```
639 Объявляет — path_type p(path);
640 Объявляет — self_type &parent = force_path(p);
642 Объявляет — key_type fragment = p.reduce();
643 Объявляет — assoc_iterator el = parent.find(fragment);
645 Если (el != parent.not_found())
646   Возвращает el->second = value
647 Иначе
648   Возвращает parent.push_back(value_type(fragment, value))->second
```

<a id="sym-1732370"></a>

## boost::property_tree::basic_ptree::add_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 654 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::add_child(const path_type & path,const self_type & value)
```

AST · строки 654–662

```
657 Объявляет — path_type p(path);
658 Объявляет — self_type &parent = force_path(p);
660 Объявляет — key_type fragment = p.reduce();
661 Возвращает parent.push_back(value_type(fragment, value))->second
```

<a id="sym-1732371"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 667 · function

```
boost::enable_if<detail::is_translator<Translator>,Type>::type boost::property_tree::basic_ptree::get_value(Translator tr) const
```

AST · строки 667–675

```
669 Если (boost::optional<Type> o = get_value_optional<Type>(tr))
670   Возвращает *o
672 Вызывает BOOST_PROPERTY_TREE_THROW(ptree_bad_data( std::string("conversion of data to type \"") + boost::core::type_name<Type>() + "\" failed", data()))
```

<a id="sym-1732372"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 679 · function

```
Type boost::property_tree::basic_ptree::get_value() const
```

AST с фрагментами · строки 679–683

```
681 Возвращает get_value<Type>( typename translator_between<data_type, Type>::type())
```

<a id="sym-1732373"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 687 · function

```
Type boost::property_tree::basic_ptree::get_value(const Type & default_value,Translator tr) const
```

AST · строки 687–691

```
690 Возвращает get_value_optional<Type>(tr).get_value_or(default_value)
```

<a id="sym-1732374"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 699 · function

```
boost::enable_if<detail::is_character<Ch>,std::basic_string<Ch>>::type boost::property_tree::basic_ptree::get_value(const Ch * default_value,Translator tr) const
```

AST · строки 699–702

```
701 Возвращает get_value<std::basic_string<Ch>, Translator>(default_value, tr)
```

<a id="sym-1732375"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 707 · function

```
boost::disable_if<detail::is_translator<Type>,Type>::type boost::property_tree::basic_ptree::get_value(const Type & default_value) const
```

AST с фрагментами · строки 707–711

```
709 Возвращает get_value(default_value, typename translator_between<data_type, Type>::type())
```

<a id="sym-1732376"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 719 · function

```
boost::enable_if<detail::is_character<Ch>,std::basic_string<Ch>>::type boost::property_tree::basic_ptree::get_value(const Ch * default_value) const
```

AST · строки 719–722

```
721 Возвращает get_value< std::basic_string<Ch> >(default_value)
```

<a id="sym-1732377"></a>

## boost::property_tree::basic_ptree::get_value_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 726 · function

```
optional<Type> boost::property_tree::basic_ptree::get_value_optional(Translator tr) const
```

AST · строки 726–730

```
729 Возвращает tr.get_value(data())
```

<a id="sym-1732378"></a>

## boost::property_tree::basic_ptree::get_value_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 734 · function

```
optional<Type> boost::property_tree::basic_ptree::get_value_optional() const
```

AST с фрагментами · строки 734–738

```
736 Возвращает get_value_optional<Type>( typename translator_between<data_type, Type>::type())
```

<a id="sym-1732379"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 743 · function

```
boost::enable_if<detail::is_translator<Translator>,Type>::type boost::property_tree::basic_ptree::get(const path_type & path,Translator tr) const
```

AST с фрагментами · строки 743–747

```
746 Возвращает get_child(path).BOOST_NESTED_TEMPLATE get_value<Type>(tr)
```

<a id="sym-1732380"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 751 · function

```
Type boost::property_tree::basic_ptree::get(const path_type & path) const
```

AST с фрагментами · строки 751–754

```
753 Возвращает get_child(path).BOOST_NESTED_TEMPLATE
753 Вызывает get_value<Type>()
```

<a id="sym-1732381"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 758 · function

```
Type boost::property_tree::basic_ptree::get(const path_type & path,const Type & default_value,Translator tr) const
```

AST · строки 758–763

```
762 Возвращает get_optional<Type>(path, tr).get_value_or(default_value)
```

<a id="sym-1732382"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 771 · function

```
boost::enable_if<detail::is_character<Ch>,std::basic_string<Ch>>::type boost::property_tree::basic_ptree::get(const path_type & path,const Ch * default_value,Translator tr) const
```

AST · строки 771–775

```
774 Возвращает get<std::basic_string<Ch>, Translator>(path, default_value, tr)
```

<a id="sym-1732383"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 780 · function

```
boost::disable_if<detail::is_translator<Type>,Type>::type boost::property_tree::basic_ptree::get(const path_type & path,const Type & default_value) const
```

AST · строки 780–784

```
783 Возвращает get_optional<Type>(path).get_value_or(default_value)
```

<a id="sym-1732384"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 792 · function

```
boost::enable_if<detail::is_character<Ch>,std::basic_string<Ch>>::type boost::property_tree::basic_ptree::get(const path_type & path,const Ch * default_value) const
```

AST · строки 792–796

```
795 Возвращает get< std::basic_string<Ch> >(path, default_value)
```

<a id="sym-1732385"></a>

## boost::property_tree::basic_ptree::get_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 800 · function

```
optional<Type> boost::property_tree::basic_ptree::get_optional(const path_type & path,Translator tr) const
```

AST с фрагментами · строки 800–808

```
803 Если (optional<const self_type&> child = get_child_optional(path))
804   Возвращает child.get(). BOOST_NESTED_TEMPLATE get_value_optional<Type>(tr)
806 Иначе
807   Возвращает optional<Type>()
```

<a id="sym-1732386"></a>

## boost::property_tree::basic_ptree::get_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 812 · function

```
optional<Type> boost::property_tree::basic_ptree::get_optional(const path_type & path) const
```

AST с фрагментами · строки 812–819

```
815 Если (optional<const self_type&> child = get_child_optional(path))
816   Возвращает child.get().BOOST_NESTED_TEMPLATE get_value_optional<Type>()
817 Иначе
818   Возвращает optional<Type>()
```

<a id="sym-1732387"></a>

## boost::property_tree::basic_ptree::put_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 823 · function

```
void boost::property_tree::basic_ptree::put_value(const Type & value,Translator tr)
```

AST · строки 823–832

```
825 Если (optional<data_type> o = tr.put_value(value))
826   Записывает в data() значение *o
827 Иначе
828   Вызывает BOOST_PROPERTY_TREE_THROW(ptree_bad_data( std::string("conversion of type \"") + boost::core::type_name<Type>() + "\" to data failed", boost::any()))
```

<a id="sym-1732388"></a>

## boost::property_tree::basic_ptree::put_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 836 · function

```
void boost::property_tree::basic_ptree::put_value(const Type & value)
```

AST с фрагментами · строки 836–839

```
838 Фрагмент с неоднозначным синтаксисом — put_value(value, typename translator_between<data_type, Type>::type())
838 Операция — ;
```

<a id="sym-1732389"></a>

## boost::property_tree::basic_ptree::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 843 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::put(const path_type & path,const Type & value,Translator tr)
```

Границы Ctags · строки 843–854

```
846 Если (optional<self_type &> child = get_child_optional(path))
847   Вызывает child.get().put_value(value, tr)
848   Возвращает *child
849 Иначе
850   Объявляет — self_type &child2 = put_child(path, self_type());
851   Вызывает child2.put_value(value, tr)
852   Возвращает child2
```

<a id="sym-1732390"></a>

## boost::property_tree::basic_ptree::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 858 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::put(const path_type & path,const Type & value)
```

Границы Ctags с фрагментами · строки 858–863

```
861 Возвращает put(path, value, typename translator_between<data_type, Type>::type())
```

<a id="sym-1732391"></a>

## boost::property_tree::basic_ptree::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 867 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::add(const path_type & path,const Type & value,Translator tr)
```

Границы Ctags · строки 867–873

```
870 Объявляет — self_type &child = add_child(path, self_type());
871 Вызывает child.put_value(value, tr)
872 Возвращает child
```

<a id="sym-1732392"></a>

## boost::property_tree::basic_ptree::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 877 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::add(const path_type & path,const Type & value)
```

Границы Ctags с фрагментами · строки 877–882

```
880 Возвращает add(path, value, typename translator_between<data_type, Type>::type())
```

<a id="sym-1732393"></a>

## boost::property_tree::basic_ptree::walk_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 887 · function

```
basic_ptree<K,D,C> * boost::property_tree::basic_ptree::walk_path(path_type & p) const
```

AST · строки 887–902

```
889 Если (p.empty())
891   Возвращает const_cast<basic_ptree*>(this)
894 Объявляет — key_type fragment = p.reduce();
895 Объявляет — const_assoc_iterator el = find(fragment);
896 Если (el == not_found())
898   Возвращает 0
901 Возвращает el->second.walk_path(p)
```

<a id="sym-1732394"></a>

## boost::property_tree::basic_ptree::force_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 905 · function

```
basic_ptree<K,D,C> & boost::property_tree::basic_ptree::force_path(path_type & p)
```

Границы Ctags · строки 905–919

```
907 Вызывает BOOST_ASSERT(!p.empty() && "Empty path not allowed for put_child.")
908 Если (p.single())
910   Возвращает *this
912 Объявляет — key_type fragment = p.reduce();
913 Объявляет — assoc_iterator el = find(fragment);
916 Объявляет — self_type& child = el == not_found() ? push_back(value_type(fragment, self_type()))->second : el->second;
918 Возвращает child.force_path(p)
```

<a id="sym-1732395"></a>

## boost::property_tree::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_implementation.hpp, строка 924 · function

```
void boost::property_tree::swap(basic_ptree<K,D,C> & pt1,basic_ptree<K,D,C> & pt2)
```

Передаёт управление pt1.swap с аргументами pt2. Сам вызов записан как отдельная инструкция.

AST · строки 924–927

```
926 Вызывает pt1.swap(pt2)
```

<a id="sym-1732396"></a>

## boost::property_tree::detail::less_nocase::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_utils.hpp, строка 29 · function

```
bool boost::property_tree::detail::less_nocase::operator ()(Ch c1,Ch c2) const
```

AST · строки 29–32

```
31 Возвращает std::toupper(c1, m_locale) < std::toupper(c2, m_locale)
```

<a id="sym-1732397"></a>

## boost::property_tree::detail::less_nocase::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_utils.hpp, строка 33 · function

```
bool boost::property_tree::detail::less_nocase::operator ()(const T & t1,const T & t2) const
```

AST · строки 33–37

```
35 Возвращает std::lexicographical_compare(t1.begin(), t1.end(), t2.begin(), t2.end(), *this)
```

<a id="sym-1732398"></a>

## boost::property_tree::detail::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_utils.hpp, строка 58 · function

```
Str boost::property_tree::detail::widen(const char * text)
```

AST с фрагментами · строки 58–67

```
60 Объявляет — Str result;
61 Цикл с условием — while (*text)
63   Обновляет result операцией += с typename Str::value_type(*text)
64   Операция — ++text
66 Возвращает result
```

<a id="sym-1732399"></a>

## boost::property_tree::detail::narrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_utils.hpp, строка 71 · function

```
Str boost::property_tree::detail::narrow(const char_type * text)
```

AST с фрагментами · строки 71–83

```
73 Объявляет — Str result;
74 Цикл с условием — while (*text)
76   Если (*text < 0 || *text > static_cast<char_type>((std::numeric_limits<char>::max)()))
77     Обновляет result операцией += с '*'
78   Иначе
79     Обновляет result операцией += с typename Str::value_type(*text)
80   Операция — ++text
82 Возвращает result
```

<a id="sym-1732400"></a>

## boost::property_tree::detail::trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/ptree_utils.hpp, строка 87 · function

```
Str boost::property_tree::detail::trim(const Str & s,const std::locale & loc=std::locale ())
```

AST · строки 87–101

```
89 Объявляет — typename Str::const_iterator first = s.begin();
90 Объявляет — typename Str::const_iterator end = s.end();
91 Цикл с условием — while (first != end && std::isspace(*first, loc))
92   Операция — ++first
93 Если (first == end)
94   Возвращает Str()
95 Объявляет — typename Str::const_iterator last = end;
96 Тело цикла — do
96   Операция — --last
96 Условие продолжения — (std::isspace(*last, loc))
97 Если (first != s.begin() || last + 1 != end)
98   Возвращает Str(first, last + 1)
99 Иначе
100   Возвращает s
```

<a id="sym-1732401"></a>

## boost::property_tree::detail::rapidxml::parse_error::parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 54 · function

```
boost::property_tree::detail::rapidxml::parse_error::parse_error(const char * wa,void * we)
```

AST · строки 54–58

```
55 Инициализирует — : m_what(wa) , m_where(we)
57 Пустое тело функции.
```

<a id="sym-1732402"></a>

## boost::property_tree::detail::rapidxml::parse_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 62 · function

```
const char * boost::property_tree::detail::rapidxml::parse_error::what() const
```

AST · строки 62–65

```
64 Возвращает m_what
```

<a id="sym-1732403"></a>

## boost::property_tree::detail::rapidxml::parse_error::where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 71 · function

```
Ch * boost::property_tree::detail::rapidxml::parse_error::where() const
```

AST · строки 71–74

```
73 Возвращает reinterpret_cast<Ch *>(m_where)
```

<a id="sym-1732404"></a>

## boost::property_tree::detail::rapidxml::internal::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 285 · function

```
std::size_t boost::property_tree::detail::rapidxml::internal::measure(const Ch * p)
```

AST · строки 285–291

```
287 Объявляет — const Ch *tmp = p;
288 Цикл с условием — while (*tmp)
289   Операция — ++tmp
290 Возвращает tmp - p
```

<a id="sym-1732405"></a>

## boost::property_tree::detail::rapidxml::internal::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 295 · function

```
bool boost::property_tree::detail::rapidxml::internal::compare(const Ch * p1,std::size_t size1,const Ch * p2,std::size_t size2,bool case_sensitive)
```

AST · строки 295–312

```
297 Если (size1 != size2)
298   Возвращает false
299 Если (case_sensitive)
301   Цикл — for (const Ch *end = p1 + size1; p1 < end; ++p1, ++p2)
302     Если (*p1 != *p2)
303       Возвращает false
305 Иначе
307   Цикл — for (const Ch *end = p1 + size1; p1 < end; ++p1, ++p2)
308     Если (lookup_tables<0>::lookup_upcase[static_cast<unsigned char>(*p1)] != lookup_tables<0>::lookup_upcase[static_cast<unsigned char>(*p2)])
309       Возвращает false
311 Возвращает true
```

<a id="sym-1732406"></a>

## boost::property_tree::detail::rapidxml::internal::get_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 315 · function

```
size_t boost::property_tree::detail::rapidxml::internal::get_index(const Ch c)
```

AST · строки 315–325

```
319 Объявляет — unsigned n = c;
320 Если (n > 127)
322   Возвращает 'z'
324 Возвращает c
```

<a id="sym-1732407"></a>

## boost::property_tree::detail::rapidxml::memory_pool::memory_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 379 · function

```
boost::property_tree::detail::rapidxml::memory_pool::memory_pool()
```

AST · строки 379–384

```
380 Инициализирует — : m_alloc_func(0) , m_free_func(0)
383 Вызывает init()
```

<a id="sym-1732408"></a>

## boost::property_tree::detail::rapidxml::memory_pool::~memory_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 389 · function

```
boost::property_tree::detail::rapidxml::memory_pool::~memory_pool()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает clear()
```

<a id="sym-1732409"></a>

## boost::property_tree::detail::rapidxml::memory_pool::allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 404 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::memory_pool::allocate_node(node_type type,const Ch * name=0,const Ch * value=0,std::size_t name_size=0,std::size_t value_size=0)
```

AST · строки 404–425

```
408 Объявляет — void *memory = allocate_aligned(sizeof(xml_node<Ch>));
409 Объявляет — xml_node<Ch> *node = new(memory) xml_node<Ch>(type);
410 Если (name)
412   Если (name_size > 0)
413     Вызывает node->name(name, name_size)
414   Иначе
415     Вызывает node->name(name)
417 Если (value)
419   Если (value_size > 0)
420     Вызывает node->value(value, value_size)
421   Иначе
422     Вызывает node->value(value)
424 Возвращает node
```

<a id="sym-1732410"></a>

## boost::property_tree::detail::rapidxml::memory_pool::allocate_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 436 · function

```
xml_attribute<Ch> * boost::property_tree::detail::rapidxml::memory_pool::allocate_attribute(const Ch * name=0,const Ch * value=0,std::size_t name_size=0,std::size_t value_size=0)
```

AST · строки 436–456

```
439 Объявляет — void *memory = allocate_aligned(sizeof(xml_attribute<Ch>));
440 Объявляет — xml_attribute<Ch> *attribute = new(memory) xml_attribute<Ch>;
441 Если (name)
443   Если (name_size > 0)
444     Вызывает attribute->name(name, name_size)
445   Иначе
446     Вызывает attribute->name(name)
448 Если (value)
450   Если (value_size > 0)
451     Вызывает attribute->value(value, value_size)
452   Иначе
453     Вызывает attribute->value(value)
455 Возвращает attribute
```

<a id="sym-1732411"></a>

## boost::property_tree::detail::rapidxml::memory_pool::allocate_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 465 · function

```
Ch * boost::property_tree::detail::rapidxml::memory_pool::allocate_string(const Ch * source=0,std::size_t size=0)
```

AST · строки 465–475

```
467 Вызывает BOOST_ASSERT(source || size)
468 Если (size == 0)
469   Записывает в size значение internal::measure(source) + 1
470 Объявляет — Ch *result = static_cast<Ch *>(allocate_aligned(size * sizeof(Ch)));
471 Если (source)
472   Цикл — for (std::size_t i = 0; i < size; ++i)
473     Записывает в result[i] значение source[i]
474 Возвращает result
```

<a id="sym-1732412"></a>

## boost::property_tree::detail::rapidxml::memory_pool::clone_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 486 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::memory_pool::clone_node(const xml_node<Ch> * source,xml_node<Ch> * result=0)
```

AST · строки 486–509

```
489 Если (result)
491   Вызывает result->remove_all_attributes()
492   Вызывает result->remove_all_nodes()
493   Вызывает result->type(source->type())
495 Иначе
496   Записывает в result значение allocate_node(source->type())
499 Вызывает result->name(source->name(), source->name_size())
500 Вызывает result->value(source->value(), source->value_size())
503 Цикл — for (xml_node<Ch> *child = source->first_node(); child; child = child->next_sibling())
504   Вызывает result->append_node(clone_node(child))
505 Цикл — for (xml_attribute<Ch> *attr = source->first_attribute(); attr; attr = attr->next_attribute())
506   Вызывает result->append_attribute(allocate_attribute(attr->name(), attr->value(), attr->name_size(), attr->value_size()))
508 Возвращает result
```

<a id="sym-1732413"></a>

## boost::property_tree::detail::rapidxml::memory_pool::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 514 · function

```
void boost::property_tree::detail::rapidxml::memory_pool::clear()
```

AST · строки 514–526

```
516 Цикл с условием — while (m_begin != m_static_memory)
518   Объявляет — char *previous_begin = reinterpret_cast<header *>(align(m_begin))->previous_begin;
519   Если (m_free_func)
520     Вызывает m_free_func(m_begin)
521   Иначе
522     Операция — delete[] m_begin
523   Записывает в m_begin значение previous_begin
525 Вызывает init()
```

<a id="sym-1732414"></a>

## boost::property_tree::detail::rapidxml::memory_pool::set_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 541 · function

```
void boost::property_tree::detail::rapidxml::memory_pool::set_allocator(boost_ptree_raw_alloc_func * af,boost_ptree_raw_free_func * ff)
```

AST · строки 541–546

```
543 Вызывает BOOST_ASSERT(m_begin == m_static_memory && m_ptr == align(m_begin))
544 Записывает в m_alloc_func значение af
545 Записывает в m_free_func значение ff
```

<a id="sym-1732415"></a>

## boost::property_tree::detail::rapidxml::memory_pool::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 555 · function

```
void boost::property_tree::detail::rapidxml::memory_pool::init()
```

AST · строки 555–560

```
557 Записывает в m_begin значение m_static_memory
558 Записывает в m_ptr значение align(m_begin)
559 Записывает в m_end значение m_static_memory + sizeof(m_static_memory)
```

<a id="sym-1732416"></a>

## boost::property_tree::detail::rapidxml::memory_pool::align

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 562 · function

```
char * boost::property_tree::detail::rapidxml::memory_pool::align(char * ptr)
```

AST · строки 562–566

```
564 Объявляет — std::size_t alignment = ((BOOST_PROPERTY_TREE_RAPIDXML_ALIGNMENT - (std::size_t(ptr) & (BOOST_PROPERTY_TREE_RAPIDXML_ALIGNMENT - 1))) & (BOOST_PROPERTY_TREE_RAPIDXML_ALIGNMENT - 1));
565 Возвращает ptr + alignment
```

<a id="sym-1732417"></a>

## boost::property_tree::detail::rapidxml::memory_pool::allocate_raw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 568 · function

```
char * boost::property_tree::detail::rapidxml::memory_pool::allocate_raw(std::size_t size)
```

AST · строки 568–582

```
571 Объявляет — void *memory;
572 Если (m_alloc_func)
574   Записывает в memory значение m_alloc_func(size)
575   Вызывает BOOST_ASSERT(memory)
577 Иначе
579   Записывает в memory значение new char[size]
581 Возвращает static_cast<char *>(memory)
```

<a id="sym-1732418"></a>

## boost::property_tree::detail::rapidxml::memory_pool::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 584 · function

```
void * boost::property_tree::detail::rapidxml::memory_pool::allocate_aligned(std::size_t size)
```

AST · строки 584–616

```
587 Объявляет — char *result = align(m_ptr);
590 Если (result + size > m_end)
593   Объявляет — std::size_t pool_size = BOOST_PROPERTY_TREE_RAPIDXML_DYNAMIC_POOL_SIZE;
594   Если (pool_size < size)
595     Записывает в pool_size значение size
598   Объявляет — std::size_t alloc_size = sizeof(header) + (2 * BOOST_PROPERTY_TREE_RAPIDXML_ALIGNMENT - 2) + pool_size;
599   Объявляет — char *raw_memory = allocate_raw(alloc_size);
602   Объявляет — char *pool = align(raw_memory);
603   Объявляет — header *new_header = reinterpret_cast<header *>(pool);
604   Записывает в new_header->previous_begin значение m_begin
605   Записывает в m_begin значение raw_memory
606   Записывает в m_ptr значение pool + sizeof(header)
607   Записывает в m_end значение raw_memory + alloc_size
610   Записывает в result значение align(m_ptr)
614 Записывает в m_ptr значение result + size
615 Возвращает result
```

<a id="sym-1732419"></a>

## boost::property_tree::detail::rapidxml::xml_base::xml_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 642 · function

```
boost::property_tree::detail::rapidxml::xml_base::xml_base()
```

AST · строки 642–647

```
643 Инициализирует — : m_name(0) , m_value(0) , m_parent(0)
646 Пустое тело функции.
```

<a id="sym-1732420"></a>

## boost::property_tree::detail::rapidxml::xml_base::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 658 · function

```
Ch * boost::property_tree::detail::rapidxml::xml_base::name() const
```

AST · строки 658–661

```
660 Возвращает m_name ? m_name : nullstr()
```

<a id="sym-1732421"></a>

## boost::property_tree::detail::rapidxml::xml_base::name_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 666 · function

```
std::size_t boost::property_tree::detail::rapidxml::xml_base::name_size() const
```

Выбирает возвращаемое выражение по условию m_name. При истинном условии вычисляется m_name_size, при ложном — 0.

AST · строки 666–669

```
668 Возвращает m_name ? m_name_size : 0
```

<a id="sym-1732422"></a>

## boost::property_tree::detail::rapidxml::xml_base::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 677 · function

```
Ch * boost::property_tree::detail::rapidxml::xml_base::value() const
```

AST · строки 677–680

```
679 Возвращает m_value ? m_value : nullstr()
```

<a id="sym-1732423"></a>

## boost::property_tree::detail::rapidxml::xml_base::value_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 685 · function

```
std::size_t boost::property_tree::detail::rapidxml::xml_base::value_size() const
```

Выбирает возвращаемое выражение по условию m_value. При истинном условии вычисляется m_value_size, при ложном — 0.

AST · строки 685–688

```
687 Возвращает m_value ? m_value_size : 0
```

<a id="sym-1732424"></a>

## boost::property_tree::detail::rapidxml::xml_base::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 706 · function

```
void boost::property_tree::detail::rapidxml::xml_base::name(const Ch * n,std::size_t size)
```

AST · строки 706–710

```
708 Записывает в m_name значение const_cast<Ch *>(n)
709 Записывает в m_name_size значение size
```

<a id="sym-1732425"></a>

## boost::property_tree::detail::rapidxml::xml_base::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 715 · function

```
void boost::property_tree::detail::rapidxml::xml_base::name(const Ch * n)
```

AST · строки 715–718

```
717 Вызывает name(n, internal::measure(n))
```

<a id="sym-1732426"></a>

## boost::property_tree::detail::rapidxml::xml_base::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 736 · function

```
void boost::property_tree::detail::rapidxml::xml_base::value(const Ch * val,std::size_t size)
```

AST · строки 736–740

```
738 Записывает в m_value значение const_cast<Ch *>(val)
739 Записывает в m_value_size значение size
```

<a id="sym-1732427"></a>

## boost::property_tree::detail::rapidxml::xml_base::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 745 · function

```
void boost::property_tree::detail::rapidxml::xml_base::value(const Ch * val)
```

AST · строки 745–748

```
747 Вызывает this->value(val, internal::measure(val))
```

<a id="sym-1732428"></a>

## boost::property_tree::detail::rapidxml::xml_base::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 755 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_base::parent() const
```

AST · строки 755–758

```
757 Возвращает m_parent
```

<a id="sym-1732429"></a>

## boost::property_tree::detail::rapidxml::xml_base::nullstr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 763 · function

```
Ch * boost::property_tree::detail::rapidxml::xml_base::nullstr()
```

AST · строки 763–767

```
765 Объявляет — static Ch zero = Ch('\0');
766 Возвращает &zero
```

<a id="sym-1732430"></a>

## boost::property_tree::detail::rapidxml::xml_attribute::xml_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 795 · function

```
boost::property_tree::detail::rapidxml::xml_attribute::xml_attribute()
```

AST · строки 795–797

```
796 Пустое тело функции.
```

<a id="sym-1732431"></a>

## boost::property_tree::detail::rapidxml::xml_attribute::document

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 804 · function

```
xml_document<Ch> * boost::property_tree::detail::rapidxml::xml_attribute::document() const
```

AST · строки 804–814

```
806 Если (xml_node<Ch> *node = this->parent())
808   Цикл с условием — while (node->parent())
809     Записывает в node значение node->parent()
810   Возвращает node->type() == node_document ? static_cast<xml_document<Ch> *>(node) : 0
812 Иначе
813   Возвращает 0
```

<a id="sym-1732432"></a>

## boost::property_tree::detail::rapidxml::xml_attribute::previous_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 821 · function

```
xml_attribute<Ch> * boost::property_tree::detail::rapidxml::xml_attribute::previous_attribute(const Ch * n=0,std::size_t nsize=0,bool case_sensitive=true) const
```

AST · строки 821–834

```
823 Если (n)
825   Если (nsize == 0)
826     Записывает в nsize значение internal::measure(n)
827   Цикл — for (xml_attribute<Ch> *attribute = m_prev_attribute; attribute; attribute = attribute->m_prev_attribute)
828     Если (internal::compare(attribute->name(), attribute->name_size(), n, nsize, case_sensitive))
829       Возвращает attribute
830   Возвращает 0
832 Иначе
833   Возвращает this->m_parent ? m_prev_attribute : 0
```

<a id="sym-1732433"></a>

## boost::property_tree::detail::rapidxml::xml_attribute::next_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 841 · function

```
xml_attribute<Ch> * boost::property_tree::detail::rapidxml::xml_attribute::next_attribute(const Ch * n=0,std::size_t nsize=0,bool case_sensitive=true) const
```

AST · строки 841–854

```
843 Если (n)
845   Если (nsize == 0)
846     Записывает в nsize значение internal::measure(n)
847   Цикл — for (xml_attribute<Ch> *attribute = m_next_attribute; attribute; attribute = attribute->m_next_attribute)
848     Если (internal::compare(attribute->name(), attribute->name_size(), n, nsize, case_sensitive))
849       Возвращает attribute
850   Возвращает 0
852 Иначе
853   Возвращает this->m_parent ? m_next_attribute : 0
```

<a id="sym-1732434"></a>

## boost::property_tree::detail::rapidxml::xml_node::xml_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 886 · function

```
boost::property_tree::detail::rapidxml::xml_node::xml_node(node_type t)
```

AST · строки 886–891

```
887 Инициализирует — : m_type(t) , m_first_node(0) , m_first_attribute(0)
890 Пустое тело функции.
```

<a id="sym-1732435"></a>

## boost::property_tree::detail::rapidxml::xml_node::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 898 · function

```
node_type boost::property_tree::detail::rapidxml::xml_node::type() const
```

AST · строки 898–901

```
900 Возвращает m_type
```

<a id="sym-1732436"></a>

## boost::property_tree::detail::rapidxml::xml_node::document

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 908 · function

```
xml_document<Ch> * boost::property_tree::detail::rapidxml::xml_node::document() const
```

AST · строки 908–914

```
910 Объявляет — xml_node<Ch> *node = const_cast<xml_node<Ch> *>(this);
911 Цикл с условием — while (node->parent())
912   Записывает в node значение node->parent()
913 Возвращает node->type() == node_document ? static_cast<xml_document<Ch> *>(node) : 0
```

<a id="sym-1732437"></a>

## boost::property_tree::detail::rapidxml::xml_node::first_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 921 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_node::first_node(const Ch * n=0,std::size_t nsize=0,bool case_sensitive=true) const
```

AST · строки 921–934

```
923 Если (n)
925   Если (nsize == 0)
926     Записывает в nsize значение internal::measure(n)
927   Цикл — for (xml_node<Ch> *child = m_first_node; child; child = child->next_sibling())
928     Если (internal::compare(child->name(), child->name_size(), n, nsize, case_sensitive))
929       Возвращает child
930   Возвращает 0
932 Иначе
933   Возвращает m_first_node
```

<a id="sym-1732438"></a>

## boost::property_tree::detail::rapidxml::xml_node::last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 943 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_node::last_node(const Ch * n=0,std::size_t nsize=0,bool case_sensitive=true) const
```

AST · строки 943–957

```
945 Вызывает BOOST_ASSERT(m_first_node)
946 Если (n)
948   Если (nsize == 0)
949     Записывает в nsize значение internal::measure(n)
950   Цикл — for (xml_node<Ch> *child = m_last_node; child; child = child->previous_sibling())
951     Если (internal::compare(child->name(), child->name_size(), n, nsize, case_sensitive))
952       Возвращает child
953   Возвращает 0
955 Иначе
956   Возвращает m_last_node
```

<a id="sym-1732439"></a>

## boost::property_tree::detail::rapidxml::xml_node::previous_sibling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 966 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_node::previous_sibling(const Ch * n=0,std::size_t nsize=0,bool case_sensitive=true) const
```

AST · строки 966–980

```
968 Вызывает BOOST_ASSERT(this->m_parent)
969 Если (n)
971   Если (nsize == 0)
972     Записывает в nsize значение internal::measure(n)
973   Цикл — for (xml_node<Ch> *sibling = m_prev_sibling; sibling; sibling = sibling->m_prev_sibling)
974     Если (internal::compare(sibling->name(), sibling->name_size(), n, nsize, case_sensitive))
975       Возвращает sibling
976   Возвращает 0
978 Иначе
979   Возвращает m_prev_sibling
```

<a id="sym-1732440"></a>

## boost::property_tree::detail::rapidxml::xml_node::next_sibling

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 989 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_node::next_sibling(const Ch * n=0,std::size_t nsize=0,bool case_sensitive=true) const
```

AST · строки 989–1003

```
991 Вызывает BOOST_ASSERT(this->m_parent)
992 Если (n)
994   Если (nsize == 0)
995     Записывает в nsize значение internal::measure(n)
996   Цикл — for (xml_node<Ch> *sibling = m_next_sibling; sibling; sibling = sibling->m_next_sibling)
997     Если (internal::compare(sibling->name(), sibling->name_size(), n, nsize, case_sensitive))
998       Возвращает sibling
999   Возвращает 0
1001 Иначе
1002   Возвращает m_next_sibling
```

<a id="sym-1732441"></a>

## boost::property_tree::detail::rapidxml::xml_node::first_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1010 · function

```
xml_attribute<Ch> * boost::property_tree::detail::rapidxml::xml_node::first_attribute(const Ch * n=0,std::size_t nsize=0,bool case_sensitive=true) const
```

AST · строки 1010–1023

```
1012 Если (n)
1014   Если (nsize == 0)
1015     Записывает в nsize значение internal::measure(n)
1016   Цикл — for (xml_attribute<Ch> *attribute = m_first_attribute; attribute; attribute = attribute->m_next_attribute)
1017     Если (internal::compare(attribute->name(), attribute->name_size(), n, nsize, case_sensitive))
1018       Возвращает attribute
1019   Возвращает 0
1021 Иначе
1022   Возвращает m_first_attribute
```

<a id="sym-1732442"></a>

## boost::property_tree::detail::rapidxml::xml_node::last_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1030 · function

```
xml_attribute<Ch> * boost::property_tree::detail::rapidxml::xml_node::last_attribute(const Ch * n=0,std::size_t nsize=0,bool case_sensitive=true) const
```

AST · строки 1030–1043

```
1032 Если (n)
1034   Если (nsize == 0)
1035     Записывает в nsize значение internal::measure(n)
1036   Цикл — for (xml_attribute<Ch> *attribute = m_last_attribute; attribute; attribute = attribute->m_prev_attribute)
1037     Если (internal::compare(attribute->name(), attribute->name_size(), n, nsize, case_sensitive))
1038       Возвращает attribute
1039   Возвращает 0
1041 Иначе
1042   Возвращает m_first_attribute ? m_last_attribute : 0
```

<a id="sym-1732443"></a>

## boost::property_tree::detail::rapidxml::xml_node::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1050 · function

```
void boost::property_tree::detail::rapidxml::xml_node::type(node_type t)
```

Выполняет присваивание m_type из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1050–1053

```
1052 Записывает в m_type значение t
```

<a id="sym-1732444"></a>

## boost::property_tree::detail::rapidxml::xml_node::prepend_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1061 · function

```
void boost::property_tree::detail::rapidxml::xml_node::prepend_node(xml_node<Ch> * child)
```

AST · строки 1061–1077

```
1063 Вызывает BOOST_ASSERT(child && !child->parent() && child->type() != node_document)
1064 Если (first_node())
1066   Записывает в child->m_next_sibling значение m_first_node
1067   Записывает в m_first_node->m_prev_sibling значение child
1069 Иначе
1071   Записывает в child->m_next_sibling значение 0
1072   Записывает в m_last_node значение child
1074 Записывает в m_first_node значение child
1075 Записывает в child->m_parent значение this
1076 Записывает в child->m_prev_sibling значение 0
```

<a id="sym-1732445"></a>

## boost::property_tree::detail::rapidxml::xml_node::append_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1082 · function

```
void boost::property_tree::detail::rapidxml::xml_node::append_node(xml_node<Ch> * child)
```

AST · строки 1082–1098

```
1084 Вызывает BOOST_ASSERT(child && !child->parent() && child->type() != node_document)
1085 Если (first_node())
1087   Записывает в child->m_prev_sibling значение m_last_node
1088   Записывает в m_last_node->m_next_sibling значение child
1090 Иначе
1092   Записывает в child->m_prev_sibling значение 0
1093   Записывает в m_first_node значение child
1095 Записывает в m_last_node значение child
1096 Записывает в child->m_parent значение this
1097 Записывает в child->m_next_sibling значение 0
```

<a id="sym-1732446"></a>

## boost::property_tree::detail::rapidxml::xml_node::insert_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1104 · function

```
void boost::property_tree::detail::rapidxml::xml_node::insert_node(xml_node<Ch> * where,xml_node<Ch> * child)
```

AST · строки 1104–1120

```
1106 Вызывает BOOST_ASSERT(!where || where->parent() == this)
1107 Вызывает BOOST_ASSERT(child && !child->parent() && child->type() != node_document)
1108 Если (where == m_first_node)
1109   Вызывает prepend_node(child)
1110 Иначе
1110   Если (where == 0)
1111     Вызывает append_node(child)
1112   Иначе
1114     Записывает в child->m_prev_sibling значение where->m_prev_sibling
1115     Записывает в child->m_next_sibling значение where
1116     Записывает в where->m_prev_sibling->m_next_sibling значение child
1117     Записывает в where->m_prev_sibling значение child
1118     Записывает в child->m_parent значение this
```

<a id="sym-1732447"></a>

## boost::property_tree::detail::rapidxml::xml_node::remove_first_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1125 · function

```
void boost::property_tree::detail::rapidxml::xml_node::remove_first_node()
```

AST · строки 1125–1135

```
1127 Вызывает BOOST_ASSERT(first_node())
1128 Объявляет — xml_node<Ch> *child = m_first_node;
1129 Записывает в m_first_node значение child->m_next_sibling
1130 Если (child->m_next_sibling)
1131   Записывает в child->m_next_sibling->m_prev_sibling значение 0
1132 Иначе
1133   Записывает в m_last_node значение 0
1134 Записывает в child->m_parent значение 0
```

<a id="sym-1732448"></a>

## boost::property_tree::detail::rapidxml::xml_node::remove_last_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1140 · function

```
void boost::property_tree::detail::rapidxml::xml_node::remove_last_node()
```

AST · строки 1140–1152

```
1142 Вызывает BOOST_ASSERT(first_node())
1143 Объявляет — xml_node<Ch> *child = m_last_node;
1144 Если (child->m_prev_sibling)
1146   Записывает в m_last_node значение child->m_prev_sibling
1147   Записывает в child->m_prev_sibling->m_next_sibling значение 0
1149 Иначе
1150   Записывает в m_first_node значение 0
1151 Записывает в child->m_parent значение 0
```

<a id="sym-1732449"></a>

## boost::property_tree::detail::rapidxml::xml_node::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1156 · function

```
void boost::property_tree::detail::rapidxml::xml_node::remove_node(xml_node<Ch> * where)
```

AST · строки 1156–1170

```
1158 Вызывает BOOST_ASSERT(where && where->parent() == this)
1159 Вызывает BOOST_ASSERT(first_node())
1160 Если (where == m_first_node)
1161   Вызывает remove_first_node()
1162 Иначе
1162   Если (where == m_last_node)
1163     Вызывает remove_last_node()
1164   Иначе
1166     Записывает в where->m_prev_sibling->m_next_sibling значение where->m_next_sibling
1167     Записывает в where->m_next_sibling->m_prev_sibling значение where->m_prev_sibling
1168     Записывает в where->m_parent значение 0
```

<a id="sym-1732450"></a>

## boost::property_tree::detail::rapidxml::xml_node::remove_all_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1173 · function

```
void boost::property_tree::detail::rapidxml::xml_node::remove_all_nodes()
```

AST · строки 1173–1178

```
1175 Цикл — for (xml_node<Ch> *node = first_node(); node; node = node->m_next_sibling)
1176   Записывает в node->m_parent значение 0
1177 Записывает в m_first_node значение 0
```

<a id="sym-1732451"></a>

## boost::property_tree::detail::rapidxml::xml_node::prepend_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1182 · function

```
void boost::property_tree::detail::rapidxml::xml_node::prepend_attribute(xml_attribute<Ch> * attribute)
```

AST · строки 1182–1198

```
1184 Вызывает BOOST_ASSERT(attribute && !attribute->parent())
1185 Если (first_attribute())
1187   Записывает в attribute->m_next_attribute значение m_first_attribute
1188   Записывает в m_first_attribute->m_prev_attribute значение attribute
1190 Иначе
1192   Записывает в attribute->m_next_attribute значение 0
1193   Записывает в m_last_attribute значение attribute
1195 Записывает в m_first_attribute значение attribute
1196 Записывает в attribute->m_parent значение this
1197 Записывает в attribute->m_prev_attribute значение 0
```

<a id="sym-1732452"></a>

## boost::property_tree::detail::rapidxml::xml_node::append_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1202 · function

```
void boost::property_tree::detail::rapidxml::xml_node::append_attribute(xml_attribute<Ch> * attribute)
```

AST · строки 1202–1218

```
1204 Вызывает BOOST_ASSERT(attribute && !attribute->parent())
1205 Если (first_attribute())
1207   Записывает в attribute->m_prev_attribute значение m_last_attribute
1208   Записывает в m_last_attribute->m_next_attribute значение attribute
1210 Иначе
1212   Записывает в attribute->m_prev_attribute значение 0
1213   Записывает в m_first_attribute значение attribute
1215 Записывает в m_last_attribute значение attribute
1216 Записывает в attribute->m_parent значение this
1217 Записывает в attribute->m_next_attribute значение 0
```

<a id="sym-1732453"></a>

## boost::property_tree::detail::rapidxml::xml_node::insert_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1224 · function

```
void boost::property_tree::detail::rapidxml::xml_node::insert_attribute(xml_attribute<Ch> * where,xml_attribute<Ch> * attribute)
```

AST · строки 1224–1240

```
1226 Вызывает BOOST_ASSERT(!where || where->parent() == this)
1227 Вызывает BOOST_ASSERT(attribute && !attribute->parent())
1228 Если (where == m_first_attribute)
1229   Вызывает prepend_attribute(attribute)
1230 Иначе
1230   Если (where == 0)
1231     Вызывает append_attribute(attribute)
1232   Иначе
1234     Записывает в attribute->m_prev_attribute значение where->m_prev_attribute
1235     Записывает в attribute->m_next_attribute значение where
1236     Записывает в where->m_prev_attribute->m_next_attribute значение attribute
1237     Записывает в where->m_prev_attribute значение attribute
1238     Записывает в attribute->m_parent значение this
```

<a id="sym-1732454"></a>

## boost::property_tree::detail::rapidxml::xml_node::remove_first_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1245 · function

```
void boost::property_tree::detail::rapidxml::xml_node::remove_first_attribute()
```

AST · строки 1245–1257

```
1247 Вызывает BOOST_ASSERT(first_attribute())
1248 Объявляет — xml_attribute<Ch> *attribute = m_first_attribute;
1249 Если (attribute->m_next_attribute)
1251   Записывает в attribute->m_next_attribute->m_prev_attribute значение 0
1253 Иначе
1254   Записывает в m_last_attribute значение 0
1255 Записывает в attribute->m_parent значение 0
1256 Записывает в m_first_attribute значение attribute->m_next_attribute
```

<a id="sym-1732455"></a>

## boost::property_tree::detail::rapidxml::xml_node::remove_last_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1262 · function

```
void boost::property_tree::detail::rapidxml::xml_node::remove_last_attribute()
```

AST · строки 1262–1274

```
1264 Вызывает BOOST_ASSERT(first_attribute())
1265 Объявляет — xml_attribute<Ch> *attribute = m_last_attribute;
1266 Если (attribute->m_prev_attribute)
1268   Записывает в attribute->m_prev_attribute->m_next_attribute значение 0
1269   Записывает в m_last_attribute значение attribute->m_prev_attribute
1271 Иначе
1272   Записывает в m_first_attribute значение 0
1273 Записывает в attribute->m_parent значение 0
```

<a id="sym-1732456"></a>

## boost::property_tree::detail::rapidxml::xml_node::remove_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1278 · function

```
void boost::property_tree::detail::rapidxml::xml_node::remove_attribute(xml_attribute<Ch> * where)
```

AST · строки 1278–1291

```
1280 Вызывает BOOST_ASSERT(first_attribute() && where->parent() == this)
1281 Если (where == m_first_attribute)
1282   Вызывает remove_first_attribute()
1283 Иначе
1283   Если (where == m_last_attribute)
1284     Вызывает remove_last_attribute()
1285   Иначе
1287     Записывает в where->m_prev_attribute->m_next_attribute значение where->m_next_attribute
1288     Записывает в where->m_next_attribute->m_prev_attribute значение where->m_prev_attribute
1289     Записывает в where->m_parent значение 0
```

<a id="sym-1732457"></a>

## boost::property_tree::detail::rapidxml::xml_node::remove_all_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1294 · function

```
void boost::property_tree::detail::rapidxml::xml_node::remove_all_attributes()
```

AST · строки 1294–1299

```
1296 Цикл — for (xml_attribute<Ch> *attribute = first_attribute(); attribute; attribute = attribute->m_next_attribute)
1297   Записывает в attribute->m_parent значение 0
1298 Записывает в m_first_attribute значение 0
```

<a id="sym-1732458"></a>

## boost::property_tree::detail::rapidxml::xml_node::xml_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1307 · prototype

```
boost::property_tree::detail::rapidxml::xml_node::xml_node(const xml_node &)
```

Комментарий исходника

```
No copying
```

<a id="sym-1732459"></a>

## boost::property_tree::detail::rapidxml::xml_node::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1308 · prototype

```
void boost::property_tree::detail::rapidxml::xml_node::operator =(const xml_node &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732460"></a>

## boost::property_tree::detail::rapidxml::xml_document::xml_document

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1349 · function

```
boost::property_tree::detail::rapidxml::xml_document::xml_document()
```

AST · строки 1349–1352

```
1350 Инициализирует — : xml_node<Ch>(node_document)
1351 Пустое тело функции.
```

<a id="sym-1732461"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1366 · function

```
void boost::property_tree::detail::rapidxml::xml_document::parse(Ch * text)
```

AST · строки 1366–1396

```
1368 Вызывает BOOST_ASSERT(text)
1371 Вызывает this->remove_all_nodes()
1372 Вызывает this->remove_all_attributes()
1375 Вызывает parse_bom<Flags>(text)
1378 Цикл с условием — while (true)
1381   Вызывает skip<whitespace_pred, Flags>(text)
1382   Если (*text == 0)
1383     Выходит из ближайшего цикла или switch — break;
1386   Если (*text == Ch('<'))
1388     Операция — ++text
1389     Если (xml_node<Ch> *node = parse_node<Flags>(text))
1390       Вызывает this->append_node(node)
1392   Иначе
1393     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected <", text)
```

<a id="sym-1732462"></a>

## boost::property_tree::detail::rapidxml::xml_document::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1400 · function

```
void boost::property_tree::detail::rapidxml::xml_document::clear()
```

AST · строки 1400–1405

```
1402 Вызывает this->remove_all_nodes()
1403 Вызывает this->remove_all_attributes()
1404 Вызывает memory_pool<Ch>::clear()
```

<a id="sym-1732463"></a>

## boost::property_tree::detail::rapidxml::xml_document::whitespace_pred::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1415 · function

```
unsigned char boost::property_tree::detail::rapidxml::xml_document::whitespace_pred::test(Ch ch)
```

AST · строки 1415–1418

```
1417 Возвращает internal::lookup_tables<0>::lookup_whitespace[internal::get_index(ch)]
```

<a id="sym-1732464"></a>

## boost::property_tree::detail::rapidxml::xml_document::node_name_pred::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1424 · function

```
unsigned char boost::property_tree::detail::rapidxml::xml_document::node_name_pred::test(Ch ch)
```

AST · строки 1424–1427

```
1426 Возвращает internal::lookup_tables<0>::lookup_node_name[internal::get_index(ch)]
```

<a id="sym-1732465"></a>

## boost::property_tree::detail::rapidxml::xml_document::attribute_name_pred::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1433 · function

```
unsigned char boost::property_tree::detail::rapidxml::xml_document::attribute_name_pred::test(Ch ch)
```

AST · строки 1433–1436

```
1435 Возвращает internal::lookup_tables<0>::lookup_attribute_name[internal::get_index(ch)]
```

<a id="sym-1732466"></a>

## boost::property_tree::detail::rapidxml::xml_document::text_pred::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1442 · function

```
unsigned char boost::property_tree::detail::rapidxml::xml_document::text_pred::test(Ch ch)
```

AST · строки 1442–1445

```
1444 Возвращает internal::lookup_tables<0>::lookup_text[internal::get_index(ch)]
```

<a id="sym-1732467"></a>

## boost::property_tree::detail::rapidxml::xml_document::text_pure_no_ws_pred::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1451 · function

```
unsigned char boost::property_tree::detail::rapidxml::xml_document::text_pure_no_ws_pred::test(Ch ch)
```

AST · строки 1451–1454

```
1453 Возвращает internal::lookup_tables<0>::lookup_text_pure_no_ws[internal::get_index(ch)]
```

<a id="sym-1732468"></a>

## boost::property_tree::detail::rapidxml::xml_document::text_pure_with_ws_pred::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1460 · function

```
unsigned char boost::property_tree::detail::rapidxml::xml_document::text_pure_with_ws_pred::test(Ch ch)
```

AST · строки 1460–1463

```
1462 Возвращает internal::lookup_tables<0>::lookup_text_pure_with_ws[internal::get_index(ch)]
```

<a id="sym-1732469"></a>

## boost::property_tree::detail::rapidxml::xml_document::attribute_value_pred::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1470 · function

```
unsigned char boost::property_tree::detail::rapidxml::xml_document::attribute_value_pred::test(Ch ch)
```

AST · строки 1470–1477

```
1472 Если (Quote == Ch('\''))
1473   Возвращает internal::lookup_tables<0>::lookup_attribute_data_1[internal::get_index(ch)]
1474 Если (Quote == Ch('\"'))
1475   Возвращает internal::lookup_tables<0>::lookup_attribute_data_2[internal::get_index(ch)]
1476 Возвращает 0
```

<a id="sym-1732470"></a>

## boost::property_tree::detail::rapidxml::xml_document::attribute_value_pure_pred::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1484 · function

```
unsigned char boost::property_tree::detail::rapidxml::xml_document::attribute_value_pure_pred::test(Ch ch)
```

AST · строки 1484–1491

```
1486 Если (Quote == Ch('\''))
1487   Возвращает internal::lookup_tables<0>::lookup_attribute_data_1_pure[internal::get_index(ch)]
1488 Если (Quote == Ch('\"'))
1489   Возвращает internal::lookup_tables<0>::lookup_attribute_data_2_pure[internal::get_index(ch)]
1490 Возвращает 0
```

<a id="sym-1732471"></a>

## boost::property_tree::detail::rapidxml::xml_document::insert_coded_character

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1496 · function

```
void boost::property_tree::detail::rapidxml::xml_document::insert_coded_character(Ch * & text,unsigned long code)
```

AST · строки 1496–1539

```
1498 Если (Flags & parse_no_utf8)
1502   Записывает в text[0] значение static_cast<unsigned char>(code)
1503   Обновляет text операцией += с 1
1505 Иначе
1508   Если (code < 0x80)
1510     Записывает в text[0] значение static_cast<unsigned char>(code)
1511     Обновляет text операцией += с 1
1513   Иначе
1513     Если (code < 0x800)
1515       Записывает в text[1] значение static_cast<unsigned char>((code | 0x80) & 0xBF)
1515       Обновляет code операцией >>= с 6
1516       Записывает в text[0] значение static_cast<unsigned char>(code | 0xC0)
1517       Обновляет text операцией += с 2
1519     Иначе
1519       Если (code < 0x10000)
1521         Записывает в text[2] значение static_cast<unsigned char>((code | 0x80) & 0xBF)
1521         Обновляет code операцией >>= с 6
1522         Записывает в text[1] значение static_cast<unsigned char>((code | 0x80) & 0xBF)
1522         Обновляет code операцией >>= с 6
1523         Записывает в text[0] значение static_cast<unsigned char>(code | 0xE0)
1524         Обновляет text операцией += с 3
1526       Иначе
1526         Если (code < 0x110000)
1528           Записывает в text[3] значение static_cast<unsigned char>((code | 0x80) & 0xBF)
1528           Обновляет code операцией >>= с 6
1529           Записывает в text[2] значение static_cast<unsigned char>((code | 0x80) & 0xBF)
1529           Обновляет code операцией >>= с 6
1530           Записывает в text[1] значение static_cast<unsigned char>((code | 0x80) & 0xBF)
1530           Обновляет code операцией >>= с 6
1531           Записывает в text[0] значение static_cast<unsigned char>(code | 0xF0)
1532           Обновляет text операцией += с 4
1534         Иначе
1536           Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("invalid numeric character entity", text)
```

<a id="sym-1732472"></a>

## boost::property_tree::detail::rapidxml::xml_document::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1543 · function

```
void boost::property_tree::detail::rapidxml::xml_document::skip(Ch * & text)
```

AST · строки 1543–1549

```
1545 Объявляет — Ch *tmp = text;
1546 Цикл с условием — while (StopPred::test(*tmp))
1547   Операция — ++tmp
1548 Записывает в text значение tmp
```

<a id="sym-1732473"></a>

## boost::property_tree::detail::rapidxml::xml_document::skip_and_expand_character_refs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1555 · function

```
Ch * boost::property_tree::detail::rapidxml::xml_document::skip_and_expand_character_refs(Ch * & text)
```

AST · строки 1555–1703

```
1558 Если (Flags & parse_no_entity_translation && !(Flags & parse_normalize_whitespace) && !(Flags & parse_trim_whitespace))
1562   Вызывает skip<StopPred, Flags>(text)
1563   Возвращает text
1567 Вызывает skip<StopPredPure, Flags>(text)
1570 Объявляет — Ch *src = text;
1571 Объявляет — Ch *dest = src;
1572 Цикл с условием — while (StopPred::test(*src))
1575   Если (!(Flags & parse_no_entity_translation))
1578     Если (src[0] == Ch('&'))
1580       Выбор ветви — switch (src[1])
1584         Ветка Ch('a')
1585           Если (src[2] == Ch('m') && src[3] == Ch('p') && src[4] == Ch(';'))
1587             Записывает в *dest значение Ch('&')
1588             Операция — ++dest
1589             Обновляет src операцией += с 5
1590             Переходит к следующей итерации — continue;
1592           Если (src[2] == Ch('p') && src[3] == Ch('o') && src[4] == Ch('s') && src[5] == Ch(';'))
1594             Записывает в *dest значение Ch('\'')
1595             Операция — ++dest
1596             Обновляет src операцией += с 6
1597             Переходит к следующей итерации — continue;
1599           Выходит из ближайшего цикла или switch — break;
1602         Ветка Ch('q')
1603           Если (src[2] == Ch('u') && src[3] == Ch('o') && src[4] == Ch('t') && src[5] == Ch(';'))
1605             Записывает в *dest значение Ch('"')
1606             Операция — ++dest
1607             Обновляет src операцией += с 6
1608             Переходит к следующей итерации — continue;
1610           Выходит из ближайшего цикла или switch — break;
1613         Ветка Ch('g')
1614           Если (src[2] == Ch('t') && src[3] == Ch(';'))
1616             Записывает в *dest значение Ch('>')
1617             Операция — ++dest
1618             Обновляет src операцией += с 4
1619             Переходит к следующей итерации — continue;
1621           Выходит из ближайшего цикла или switch — break;
1624         Ветка Ch('l')
1625           Если (src[2] == Ch('t') && src[3] == Ch(';'))
1627             Записывает в *dest значение Ch('<')
1628             Операция — ++dest
1629             Обновляет src операцией += с 4
1630             Переходит к следующей итерации — continue;
1632           Выходит из ближайшего цикла или switch — break;
1635         Ветка Ch('#')
1636           Если (src[2] == Ch('x'))
1638             Объявляет — unsigned long code = 0;
1639             Обновляет src операцией += с 3
1640             Цикл с условием — while (true)
1642               Объявляет — unsigned char digit = internal::lookup_tables<0>::lookup_digits[static_cast<unsigned char>(*src)];
1643               Если (digit == 0xFF)
1644                 Выходит из ближайшего цикла или switch — break;
1645               Записывает в code значение code * 16 + digit
1646               Операция — ++src
1648             Вызывает insert_coded_character<Flags>(dest, code)
1650           Иначе
1652             Объявляет — unsigned long code = 0;
1653             Обновляет src операцией += с 2
1654             Цикл с условием — while (true)
1656               Объявляет — unsigned char digit = internal::lookup_tables<0>::lookup_digits[static_cast<unsigned char>(*src)];
1657               Если (digit == 0xFF)
1658                 Выходит из ближайшего цикла или switch — break;
1659               Записывает в code значение code * 10 + digit
1660               Операция — ++src
1662             Вызывает insert_coded_character<Flags>(dest, code)
1664           Если (*src == Ch(';'))
1665             Операция — ++src
1666           Иначе
1667             Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected ;", src)
1668           Переходит к следующей итерации — continue;
1671         Ветка default
1673           Выходит из ближайшего цикла или switch — break;
1680   Если (Flags & parse_normalize_whitespace)
1683     Если (whitespace_pred::test(*src))
1685       Записывает в *dest значение Ch(' ')
1685       Операция — ++dest
1686       Операция — ++src
1688       Цикл с условием — while (whitespace_pred::test(*src))
1689         Операция — ++src
1690       Переходит к следующей итерации — continue;
1695   Записывает в *dest++ значение *src++
1700 Записывает в text значение src
1701 Возвращает dest
```

<a id="sym-1732474"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_bom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1710 · function

```
void boost::property_tree::detail::rapidxml::xml_document::parse_bom(char * & text)
```

AST · строки 1710–1718

```
1712 Если (static_cast<unsigned char>(text[0]) == 0xEF && static_cast<unsigned char>(text[1]) == 0xBB && static_cast<unsigned char>(text[2]) == 0xBF)
1716   Обновляет text операцией += с 3
```

<a id="sym-1732475"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_bom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1722 · function

```
void boost::property_tree::detail::rapidxml::xml_document::parse_bom(wchar_t * & text)
```

AST · строки 1722–1729

```
1724 Объявляет — const wchar_t bom = 0xFEFF;
1725 Если (text[0] == bom)
1727   Операция — ++text
```

<a id="sym-1732476"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_xml_declaration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1733 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_document::parse_xml_declaration(Ch * & text)
```

AST · строки 1733–1764

```
1736 Если (!(Flags & parse_declaration_node))
1739   Цикл с условием — while (text[0] != Ch('?') || text[1] != Ch('>'))
1741     Если (!text[0])
1742       Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
1743     Операция — ++text
1745   Обновляет text операцией += с 2
1746   Возвращает 0
1750 Объявляет — xml_node<Ch> *declaration = this->allocate_node(node_declaration);
1753 Вызывает skip<whitespace_pred, Flags>(text)
1756 Вызывает parse_node_attributes<Flags>(text, declaration)
1759 Если (text[0] != Ch('?') || text[1] != Ch('>'))
1760   Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected ?>", text)
1761 Обновляет text операцией += с 2
1763 Возвращает declaration
```

<a id="sym-1732477"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_comment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1768 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_document::parse_comment(Ch * & text)
```

AST · строки 1768–1805

```
1771 Если (!(Flags & parse_comment_nodes))
1774   Цикл с условием — while (text[0] != Ch('-') || text[1] != Ch('-') || text[2] != Ch('>'))
1776     Если (!text[0])
1777       Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
1778     Операция — ++text
1780   Обновляет text операцией += с 3
1781   Возвращает 0
1785 Объявляет — Ch *val = text;
1788 Цикл с условием — while (text[0] != Ch('-') || text[1] != Ch('-') || text[2] != Ch('>'))
1790   Если (!text[0])
1791     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
1792   Операция — ++text
1796 Объявляет — xml_node<Ch> *comment = this->allocate_node(node_comment);
1797 Вызывает comment->value(val, text - val)
1800 Если (!(Flags & parse_no_string_terminators))
1801   Записывает в *text значение Ch('\0')
1803 Обновляет text операцией += с 3
1804 Возвращает comment
```

<a id="sym-1732478"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_doctype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1809 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_document::parse_doctype(Ch * & text)
```

AST · строки 1809–1872

```
1812 Объявляет — Ch *val = text;
1815 Цикл с условием — while (*text != Ch('>'))
1818   Выбор ветви — switch (*text)
1823     Ветка Ch('[')
1825       Операция — ++text
1826       Объявляет — int depth = 1;
1827       Цикл с условием — while (depth > 0)
1829         Выбор ветви — switch (*text)
1831           Ветка Ch('[')
1831             Операция — ++depth
1831             Выходит из ближайшего цикла или switch — break;
1832           Ветка Ch(']')
1832             Операция — --depth
1832             Выходит из ближайшего цикла или switch — break;
1833           Ветка 0
1833             Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
1834           Ветка default
1834             Выходит из ближайшего цикла или switch — break;
1836         Операция — ++text
1838       Выходит из ближайшего цикла или switch — break;
1842     Ветка Ch('\0')
1843       Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
1846     Ветка default
1847       Операция — ++text
1853 Если (Flags & parse_doctype_node)
1856   Объявляет — xml_node<Ch> *doctype = this->allocate_node(node_doctype);
1857   Вызывает doctype->value(val, text - val)
1860   Если (!(Flags & parse_no_string_terminators))
1861     Записывает в *text значение Ch('\0')
1863   Обновляет text операцией += с 1
1864   Возвращает doctype
1866 Иначе
1868   Обновляет text операцией += с 1
1869   Возвращает 0
```

<a id="sym-1732479"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1876 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_document::parse_pi(Ch * & text)
```

AST · строки 1876–1930

```
1879 Если (Flags & parse_pi_nodes)
1882   Объявляет — xml_node<Ch> *pi = this->allocate_node(node_pi);
1885   Объявляет — Ch *n = text;
1886   Вызывает skip<node_name_pred, Flags>(text)
1887   Если (text == n)
1888     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected PI target", text)
1889   Вызывает pi->name(n, text - n)
1892   Вызывает skip<whitespace_pred, Flags>(text)
1895   Объявляет — Ch *val = text;
1898   Цикл с условием — while (text[0] != Ch('?') || text[1] != Ch('>'))
1900     Если (*text == Ch('\0'))
1901       Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
1902     Операция — ++text
1906   Вызывает pi->value(val, text - val)
1909   Если (!(Flags & parse_no_string_terminators))
1911     Записывает в pi->name()[pi->name_size()] значение Ch('\0')
1912     Записывает в pi->value()[pi->value_size()] значение Ch('\0')
1915   Обновляет text операцией += с 2
1916   Возвращает pi
1918 Иначе
1921   Цикл с условием — while (text[0] != Ch('?') || text[1] != Ch('>'))
1923     Если (*text == Ch('\0'))
1924       Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
1925     Операция — ++text
1927   Обновляет text операцией += с 2
1928   Возвращает 0
```

<a id="sym-1732480"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_and_append_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1936 · function

```
Ch boost::property_tree::detail::rapidxml::xml_document::parse_and_append_data(xml_node<Ch> * node,Ch * & text,Ch * contents_start)
```

AST · строки 1936–1990

```
1939 Если (!(Flags & parse_trim_whitespace))
1940   Записывает в text значение contents_start
1943 Объявляет — Ch *val = text, *end;
1944 Если (Flags & parse_normalize_whitespace)
1945   Записывает в end значение skip_and_expand_character_refs<text_pred, text_pure_with_ws_pred, Flags>(text)
1946 Иначе
1947   Записывает в end значение skip_and_expand_character_refs<text_pred, text_pure_no_ws_pred, Flags>(text)
1950 Если (Flags & parse_trim_whitespace)
1952   Если (Flags & parse_normalize_whitespace)
1955     Если (*(end - 1) == Ch(' '))
1956       Операция — --end
1958   Иначе
1961     Цикл с условием — while (whitespace_pred::test(*(end - 1)))
1962       Операция — --end
1968 Если (!(Flags & parse_no_data_nodes))
1970   Объявляет — xml_node<Ch> *data = this->allocate_node(node_data);
1971   Вызывает data->value(val, end - val)
1972   Вызывает node->append_node(data)
1976 Если (!(Flags & parse_no_element_values))
1977   Если (*node->value() == Ch('\0'))
1978     Вызывает node->value(val, end - val)
1981 Если (!(Flags & parse_no_string_terminators))
1983   Объявляет — Ch ch = *text;
1984   Записывает в *end значение Ch('\0')
1985   Возвращает ch
1989 Возвращает *text
```

<a id="sym-1732481"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_cdata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 1994 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_document::parse_cdata(Ch * & text)
```

AST · строки 1994–2029

```
1997 Если (Flags & parse_no_data_nodes)
2000   Цикл с условием — while (text[0] != Ch(']') || text[1] != Ch(']') || text[2] != Ch('>'))
2002     Если (!text[0])
2003       Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
2004     Операция — ++text
2006   Обновляет text операцией += с 3
2007   Возвращает 0
2011 Объявляет — Ch *val = text;
2012 Цикл с условием — while (text[0] != Ch(']') || text[1] != Ch(']') || text[2] != Ch('>'))
2014   Если (!text[0])
2015     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
2016   Операция — ++text
2020 Объявляет — xml_node<Ch> *cdata = this->allocate_node(node_cdata);
2021 Вызывает cdata->value(val, text - val)
2024 Если (!(Flags & parse_no_string_terminators))
2025   Записывает в *text значение Ch('\0')
2027 Обновляет text операцией += с 3
2028 Возвращает cdata
```

<a id="sym-1732482"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 2033 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_document::parse_element(Ch * & text)
```

AST · строки 2033–2073

```
2036 Объявляет — xml_node<Ch> *element = this->allocate_node(node_element);
2039 Объявляет — Ch *n = text;
2040 Вызывает skip<node_name_pred, Flags>(text)
2041 Если (text == n)
2042   Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected element name", text)
2043 Вызывает element->name(n, text - n)
2046 Вызывает skip<whitespace_pred, Flags>(text)
2049 Вызывает parse_node_attributes<Flags>(text, element)
2052 Если (*text == Ch('>'))
2054   Операция — ++text
2055   Вызывает parse_node_contents<Flags>(text, element)
2057 Иначе
2057   Если (*text == Ch('/'))
2059     Операция — ++text
2060     Если (*text != Ch('>'))
2061       Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected >", text)
2062     Операция — ++text
2064   Иначе
2065     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected >", text)
2068 Если (!(Flags & parse_no_string_terminators))
2069   Записывает в element->name()[element->name_size()] значение Ch('\0')
2072 Возвращает element
```

<a id="sym-1732483"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 2077 · function

```
xml_node<Ch> * boost::property_tree::detail::rapidxml::xml_document::parse_node(Ch * & text)
```

AST · строки 2077–2162

```
2080 Выбор ветви — switch (text[0])
2084   Ветка default
2086     Возвращает parse_element<Flags>(text)
2089   Ветка Ch('?')
2090     Операция — ++text
2091     Если ((text[0] == Ch('x') || text[0] == Ch('X')) && (text[1] == Ch('m') || text[1] == Ch('M')) && (text[2] == Ch('l') || text[2] == Ch('L')) && whitespace_pred::test(text[3]))
2097       Обновляет text операцией += с 4
2098       Возвращает parse_xml_declaration<Flags>(text)
2100     Иначе
2103       Возвращает parse_pi<Flags>(text)
2107   Ветка Ch('!')
2110     Выбор ветви — switch (text[1])
2114       Ветка Ch('-')
2115         Если (text[2] == Ch('-'))
2118           Обновляет text операцией += с 3
2119           Возвращает parse_comment<Flags>(text)
2121         Выходит из ближайшего цикла или switch — break;
2124       Ветка Ch('[')
2125         Если (text[2] == Ch('C') && text[3] == Ch('D') && text[4] == Ch('A') && text[5] == Ch('T') && text[6] == Ch('A') && text[7] == Ch('['))
2129           Обновляет text операцией += с 8
2130           Возвращает parse_cdata<Flags>(text)
2132         Выходит из ближайшего цикла или switch — break;
2135       Ветка Ch('D')
2136         Если (text[2] == Ch('O') && text[3] == Ch('C') && text[4] == Ch('T') && text[5] == Ch('Y') && text[6] == Ch('P') && text[7] == Ch('E') && whitespace_pred::test(text[8]))
2141           Обновляет text операцией += с 9
2142           Возвращает parse_doctype<Flags>(text)
2144         Выходит из ближайшего цикла или switch — break;
2146       Ветка default
2146         Выходит из ближайшего цикла или switch — break;
2151     Операция — ++text
2152     Цикл с условием — while (*text != Ch('>'))
2154       Если (*text == 0)
2155         Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text)
2156       Операция — ++text
2158     Операция — ++text
2159     Возвращает 0
```

<a id="sym-1732484"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_node_contents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 2166 · function

```
void boost::property_tree::detail::rapidxml::xml_document::parse_node_contents(Ch * & text,xml_node<Ch> * node)
```

AST · строки 2166–2233

```
2169 Цикл с условием — while (true)
2172   Объявляет — Ch *contents_start = text;
2173   Если (Flags & parse_trim_whitespace)
2174     Вызывает skip<whitespace_pred, Flags>(text)
2175   Объявляет — Ch next_char = *text;
2181   Операция — after_data_node: // Determine what comes next: node closing, child node, data node, or 0? switch (next_char) { // Node closing or child node case Ch('<'): if (text[1] == Ch('/')) { // Node closing text += 2; // Skip '</' if (Flags & parse_validate_closing_tags) { // Skip and validate closing tag name Ch *closing_name = text; skip<node_name_pred, Flags>(text); if (!internal::compare(node->name(), node->name_size(), closing_name, text - closing_name, true)) BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("invalid closing tag name", text); } else { // No validation, just skip name skip<node_name_pred, Flags>(text); } // Skip remaining whitespace after node name skip<whitespace_pred, Flags>(text); if (*text != Ch('>')) BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected >", text); ++text; // Skip '>' return; // Node closed, finished parsing contents } else { // Child node ++text; // Skip '<' if (xml_node<Ch> *child = parse_node<Flags>(text)) node->append_node(child); } break; // End of data - error case Ch('\0'): BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("unexpected end of data", text); // Data node default: next_char = parse_and_append_data<Flags>(node, text, contents_start); goto after_data_node; // Bypass regular processing after data nodes }
```

<a id="sym-1732485"></a>

## boost::property_tree::detail::rapidxml::xml_document::parse_node_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/rapidxml.hpp, строка 2237 · function

```
void boost::property_tree::detail::rapidxml::xml_document::parse_node_attributes(Ch * & text,xml_node<Ch> * node)
```

AST · строки 2237–2298

```
2240 Цикл с условием — while (attribute_name_pred::test(*text))
2243   Объявляет — Ch *n = text;
2244   Операция — ++text
2245   Вызывает skip<attribute_name_pred, Flags>(text)
2246   Если (text == n)
2247     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected attribute name", n)
2250   Объявляет — xml_attribute<Ch> *attribute = this->allocate_attribute();
2251   Вызывает attribute->name(n, text - n)
2252   Вызывает node->append_attribute(attribute)
2255   Вызывает skip<whitespace_pred, Flags>(text)
2258   Если (*text != Ch('='))
2259     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected =", text)
2260   Операция — ++text
2263   Если (!(Flags & parse_no_string_terminators))
2264     Записывает в attribute->name()[attribute->name_size()] значение 0
2267   Вызывает skip<whitespace_pred, Flags>(text)
2270   Объявляет — Ch quote = *text;
2271   Если (quote != Ch('\'') && quote != Ch('"'))
2272     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected ' or \"", text)
2273   Операция — ++text
2276   Объявляет — Ch *val = text, *end;
2277   Объявляет — const int AttFlags = Flags & ~parse_normalize_whitespace;
2278   Если (quote == Ch('\''))
2279     Записывает в end значение skip_and_expand_character_refs<attribute_value_pred<Ch('\'')>, attribute_value_pure_pred<Ch('\'')>, AttFlags>(text)
2280   Иначе
2281     Записывает в end значение skip_and_expand_character_refs<attribute_value_pred<Ch('"')>, attribute_value_pure_pred<Ch('"')>, AttFlags>(text)
2284   Вызывает attribute->value(val, end - val)
2287   Если (*text != quote)
2288     Вызывает BOOST_PROPERTY_TREE_RAPIDXML_PARSE_ERROR("expected ' or \"", text)
2289   Операция — ++text
2292   Если (!(Flags & parse_no_string_terminators))
2293     Записывает в attribute->value()[attribute->value_size()] значение 0
2296   Вызывает skip<whitespace_pred, Flags>(text)
```

<a id="sym-1732486"></a>

## boost::property_tree::xml_parser::xml_parser_error::xml_parser_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_error.hpp, строка 23 · function

```
boost::property_tree::xml_parser::xml_parser_error::xml_parser_error(const std::string & msg,const std::string & file,unsigned long l)
```

AST · строки 23–28

```
25 Инициализирует — : file_parser_error(msg, file, l)
27 Пустое тело функции.
```

<a id="sym-1732487"></a>

## boost::property_tree::xml_parser::validate_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_flags.hpp, строка 24 · function

```
bool boost::property_tree::xml_parser::validate_flags(int flags)
```

AST · строки 24–27

```
26 Возвращает (flags & ~(no_concat_text | no_comments | trim_whitespace)) == 0
```

<a id="sym-1732488"></a>

## boost::property_tree::xml_parser::read_xml_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_read_rapidxml.hpp, строка 24 · function

```
void boost::property_tree::xml_parser::read_xml_node(detail::rapidxml::xml_node<Ch> * node,Ptree & pt,int flags)
```

AST с фрагментами · строки 24–83

```
27 Объявляет — using namespace detail::rapidxml;
28 Выбор ветви — switch (node->type())
31   Ветка node_element
34     Объявляет — Ptree &pt_node = pt.push_back(std::make_pair(node->name(), Ptree()))->second;
38     Если (node->first_attribute())
40       Объявляет — Ptree &pt_attr_root = pt_node.push_back( std::make_pair(xmlattr<typename Ptree::key_type>(), Ptree()))->second;
42       Цикл — for (xml_attribute<Ch> *attr = node->first_attribute(); attr; attr = attr->next_attribute())
45         Объявляет — Ptree &pt_attr = pt_attr_root.push_back( std::make_pair(attr->name(), Ptree()))->second;
47         Записывает в pt_attr.data() значение typename Ptree::key_type(attr->value(), attr->value_size())
52     Цикл — for (xml_node<Ch> *child = node->first_node(); child; child = child->next_sibling())
54       Вызывает read_xml_node(child, pt_node, flags)
56     Выходит из ближайшего цикла или switch — break;
59   Ветка node_data
60   Ветка node_cdata
62     Если (flags & no_concat_text)
63       Вызывает pt.push_back(std::make_pair(xmltext<typename Ptree::key_type>(), Ptree(node->value())))
65     Иначе
66       Обновляет pt.data() операцией += с typename Ptree::key_type(node->value(), node->value_size())
68     Выходит из ближайшего цикла или switch — break;
71   Ветка node_comment
73     Если (!(flags & no_comments))
74       Вызывает pt.push_back(std::make_pair(xmlcomment<typename Ptree::key_type>(), Ptree(typename Ptree::key_type(node->value(), node->value_size()))))
77     Выходит из ближайшего цикла или switch — break;
79   Ветка default
81     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1732489"></a>

## boost::property_tree::xml_parser::read_xml_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_read_rapidxml.hpp, строка 86 · function

```
void boost::property_tree::xml_parser::read_xml_internal(std::basic_istream<typename Ptree::key_type::value_type> & stream,Ptree & pt,int flags,const std::string & filename)
```

AST с фрагментами · строки 86–140

```
92 Операция — typedef typename Ptree::key_type::value_type Ch;
93 Объявляет — using namespace detail::rapidxml;
96 Вызывает stream.unsetf(std::ios::skipws)
97 Объявляет — std::vector<Ch> v(std::istreambuf_iterator<Ch>(stream.rdbuf()), std::istreambuf_iterator<Ch>());
99 Если (!stream.good())
100   Вызывает BOOST_PROPERTY_TREE_THROW( xml_parser_error("read error", filename, 0))
102 Вызывает v.push_back(0)
104 Защищённый блок — try
106   Объявляет — const int f_tws = parse_normalize_whitespace | parse_trim_whitespace;
108   Объявляет — const int f_c = parse_comment_nodes;
110   Объявляет — const int f_tws_c = parse_normalize_whitespace | parse_trim_whitespace | parse_comment_nodes;
113   Объявляет — xml_document<Ch> doc;
114   Если (flags & no_comments)
115     Если (flags & trim_whitespace)
116       Операция — doc.BOOST_NESTED_TEMPLATE parse<f_tws>(&v.front())
117     Иначе
118       Операция — doc.BOOST_NESTED_TEMPLATE parse<0>(&v.front())
119   Иначе
120     Если (flags & trim_whitespace)
121       Операция — doc.BOOST_NESTED_TEMPLATE parse<f_tws_c>(&v.front())
122     Иначе
123       Операция — doc.BOOST_NESTED_TEMPLATE parse<f_c>(&v.front())
127   Объявляет — Ptree local;
128   Цикл — for (xml_node<Ch> *child = doc.first_node(); child; child = child->next_sibling())
130     Вызывает read_xml_node(child, local, flags)
133   Вызывает pt.swap(local)
134   Обработчик исключения — catch (parse_error &e)
135     Объявляет — long line = static_cast<long>( std::count(&v.front(), e.where<Ch>(), Ch('\n')) + 1);
137     Вызывает BOOST_PROPERTY_TREE_THROW( xml_parser_error(e.what(), filename, line))
```

<a id="sym-1732490"></a>

## boost::property_tree::xml_parser::condense

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_utils.hpp, строка 24 · function

```
Str boost::property_tree::xml_parser::condense(const Str & s)
```

AST · строки 24–43

```
26 Операция — typedef typename Str::value_type Ch;
27 Объявляет — Str r;
28 Объявляет — std::locale loc;
29 Объявляет — bool space = false;
30 Объявляет — typename Str::const_iterator end = s.end();
31 Цикл — for (typename Str::const_iterator it = s.begin(); it != end; ++it)
34   Если (isspace(*it, loc) || *it == Ch('\n'))
36     Если (!space)
37       Операция — r += Ch(' '), space = true
39   Иначе
40     Операция — r += *it, space = false
42 Возвращает r
```

<a id="sym-1732491"></a>

## boost::property_tree::xml_parser::encode_char_entities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_utils.hpp, строка 47 · function

```
Str boost::property_tree::xml_parser::encode_char_entities(const Str & s)
```

AST · строки 47–78

```
50 Если (s.empty())
50   Возвращает s
52 Операция — typedef typename Str::value_type Ch;
54 Объявляет — Str r;
57 Объявляет — Str sp(1, Ch(' '));
58 Если (s.find_first_not_of(sp) == Str::npos)
60   Записывает в r значение detail::widen<Str>("&#32;")
61   Обновляет r операцией += с Str(s.size() - 1, Ch(' '))
62 Иначе
63   Объявляет — typename Str::const_iterator end = s.end();
64   Цикл — for (typename Str::const_iterator it = s.begin(); it != end; ++it)
66     Выбор ветви — switch (*it)
68       Ветка Ch('<')
68         Обновляет r операцией += с detail::widen<Str>("&lt;")
68         Выходит из ближайшего цикла или switch — break;
69       Ветка Ch('>')
69         Обновляет r операцией += с detail::widen<Str>("&gt;")
69         Выходит из ближайшего цикла или switch — break;
70       Ветка Ch('&')
70         Обновляет r операцией += с detail::widen<Str>("&amp;")
70         Выходит из ближайшего цикла или switch — break;
71       Ветка Ch('"')
71         Обновляет r операцией += с detail::widen<Str>("&quot;")
71         Выходит из ближайшего цикла или switch — break;
72       Ветка Ch('\'')
72         Обновляет r операцией += с detail::widen<Str>("&apos;")
72         Выходит из ближайшего цикла или switch — break;
73       Ветка default
73         Обновляет r операцией += с *it
73         Выходит из ближайшего цикла или switch — break;
77 Возвращает r
```

<a id="sym-1732492"></a>

## boost::property_tree::xml_parser::decode_char_entities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_utils.hpp, строка 81 · function

```
Str boost::property_tree::xml_parser::decode_char_entities(const Str & s)
```

AST · строки 81–107

```
83 Операция — typedef typename Str::value_type Ch;
84 Объявляет — Str r;
85 Объявляет — typename Str::const_iterator end = s.end();
86 Цикл — for (typename Str::const_iterator it = s.begin(); it != end; ++it)
88   Если (*it == Ch('&'))
90     Объявляет — typename Str::const_iterator semicolon = std::find(it + 1, end, Ch(';'));
91     Если (semicolon == end)
92       Вызывает BOOST_PROPERTY_TREE_THROW(xml_parser_error("invalid character entity", "", 0))
93     Объявляет — Str ent(it + 1, semicolon);
94     Если (ent == detail::widen<Str>("lt"))
94       Обновляет r операцией += с Ch('<')
95     Иначе
95       Если (ent == detail::widen<Str>("gt"))
95         Обновляет r операцией += с Ch('>')
96       Иначе
96         Если (ent == detail::widen<Str>("amp"))
96           Обновляет r операцией += с Ch('&')
97         Иначе
97           Если (ent == detail::widen<Str>("quot"))
97             Обновляет r операцией += с Ch('"')
98           Иначе
98             Если (ent == detail::widen<Str>("apos"))
98               Обновляет r операцией += с Ch('\'')
99             Иначе
100               Вызывает BOOST_PROPERTY_TREE_THROW(xml_parser_error("invalid character entity", "", 0))
101     Записывает в it значение semicolon
103   Иначе
104     Обновляет r операцией += с *it
106 Возвращает r
```

<a id="sym-1732493"></a>

## boost::property_tree::xml_parser::xmldecl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_utils.hpp, строка 110 · function

```
const Str & boost::property_tree::xml_parser::xmldecl()
```

Границы Ctags · строки 110–114

```
112 Объявляет — static Str s = detail::widen<Str>("<?xml>");
113 Возвращает s
```

<a id="sym-1732494"></a>

## boost::property_tree::xml_parser::xmlattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_utils.hpp, строка 117 · function

```
const Str & boost::property_tree::xml_parser::xmlattr()
```

Границы Ctags · строки 117–121

```
119 Объявляет — static Str s = detail::widen<Str>("<xmlattr>");
120 Возвращает s
```

<a id="sym-1732495"></a>

## boost::property_tree::xml_parser::xmlcomment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_utils.hpp, строка 124 · function

```
const Str & boost::property_tree::xml_parser::xmlcomment()
```

Границы Ctags · строки 124–128

```
126 Объявляет — static Str s = detail::widen<Str>("<xmlcomment>");
127 Возвращает s
```

<a id="sym-1732496"></a>

## boost::property_tree::xml_parser::xmltext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_utils.hpp, строка 131 · function

```
const Str & boost::property_tree::xml_parser::xmltext()
```

Границы Ctags · строки 131–135

```
133 Объявляет — static Str s = detail::widen<Str>("<xmltext>");
134 Возвращает s
```

<a id="sym-1732497"></a>

## boost::property_tree::xml_parser::write_xml_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_write.hpp, строка 24 · function

```
void boost::property_tree::xml_parser::write_xml_indent(std::basic_ostream<typename Str::value_type> & stream,int indent,const xml_writer_settings<Str> & settings)
```

AST · строки 24–30

```
29 Операция — stream << std::basic_string<typename Str::value_type>(indent * settings.indent_count, settings.indent_char)
```

<a id="sym-1732498"></a>

## boost::property_tree::xml_parser::write_xml_comment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_write.hpp, строка 33 · function

```
void boost::property_tree::xml_parser::write_xml_comment(std::basic_ostream<typename Str::value_type> & stream,const Str & s,int indent,bool separate_line,const xml_writer_settings<Str> & settings)
```

AST · строки 33–48

```
40 Операция — typedef typename Str::value_type Ch;
41 Если (separate_line)
42   Вызывает write_xml_indent(stream,indent,settings)
43 Операция — stream << Ch('<') << Ch('!') << Ch('-') << Ch('-')
44 Операция — stream << s
45 Операция — stream << Ch('-') << Ch('-') << Ch('>')
46 Если (separate_line)
47   Операция — stream << Ch('\n')
```

<a id="sym-1732499"></a>

## boost::property_tree::xml_parser::write_xml_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_write.hpp, строка 51 · function

```
void boost::property_tree::xml_parser::write_xml_text(std::basic_ostream<typename Str::value_type> & stream,const Str & s,int indent,bool separate_line,const xml_writer_settings<Str> & settings)
```

AST · строки 51–64

```
58 Операция — typedef typename Str::value_type Ch;
59 Если (separate_line)
60   Вызывает write_xml_indent(stream,indent,settings)
61 Операция — stream << encode_char_entities(s)
62 Если (separate_line)
63   Операция — stream << Ch('\n')
```

<a id="sym-1732500"></a>

## boost::property_tree::xml_parser::write_xml_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_write.hpp, строка 67 · function

```
void boost::property_tree::xml_parser::write_xml_element(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const typename Ptree::key_type & key,const Ptree & pt,int indent,const xml_writer_settings<typename Ptree::key_type> & settings)
```

AST · строки 67–177

```
73 Операция — typedef typename Ptree::key_type::value_type Ch;
74 Операция — typedef typename Ptree::key_type Str;
75 Операция — typedef typename Ptree::const_iterator It;
77 Объявляет — bool want_pretty = settings.indent_count > 0;
79 Объявляет — bool has_elements = false;
80 Объявляет — bool has_attrs_only = pt.data().empty();
81 Цикл — for (It it = pt.begin(), end = pt.end(); it != end; ++it)
83   Если (it->first != xmlattr<Str>() )
85     Записывает в has_attrs_only значение false
86     Если (it->first != xmltext<Str>())
88       Записывает в has_elements значение true
89       Выходит из ближайшего цикла или switch — break;
95 Если (pt.data().empty() && pt.empty())
97   Если (indent >= 0)
99     Вызывает write_xml_indent(stream,indent,settings)
100     Операция — stream << Ch('<') << key << Ch('/') << Ch('>')
102     Если (want_pretty)
103       Операция — stream << Ch('\n')
106 Иначе
109   Если (indent >= 0)
112     Вызывает write_xml_indent(stream,indent,settings)
113     Операция — stream << Ch('<') << key
116     Если (optional<const Ptree &> attribs = pt.get_child_optional(xmlattr<Str>()))
117       Цикл — for (It it = attribs.get().begin(); it != attribs.get().end(); ++it)
118         Операция — stream << Ch(' ') << it->first << Ch('=') << Ch('"') << encode_char_entities( it->second.template get_value<Str>()) << Ch('"')
124     Если ( has_attrs_only )
127       Операция — stream << Ch('/') << Ch('>')
128       Если (want_pretty)
129         Операция — stream << Ch('\n')
131     Иначе
134       Операция — stream << Ch('>')
137       Если (has_elements && want_pretty)
138         Операция — stream << Ch('\n')
143   Если (!pt.data().empty())
144     Вызывает write_xml_text(stream, pt.template get_value<Str>(), indent + 1, has_elements && want_pretty, settings)
149   Цикл — for (It it = pt.begin(); it != pt.end(); ++it)
151     Если (it->first == xmlattr<Str>())
152       Переходит к следующей итерации — continue;
153     Иначе
153       Если (it->first == xmlcomment<Str>())
154         Вызывает write_xml_comment(stream, it->second.template get_value<Str>(), indent + 1, want_pretty, settings)
157       Иначе
157         Если (it->first == xmltext<Str>())
158           Вызывает write_xml_text(stream, it->second.template get_value<Str>(), indent + 1, has_elements && want_pretty, settings)
161         Иначе
162           Вызывает write_xml_element(stream, it->first, it->second, indent + 1, settings)
167   Если (indent >= 0 && !has_attrs_only)
169     Если (has_elements)
170       Вызывает write_xml_indent(stream,indent,settings)
171     Операция — stream << Ch('<') << Ch('/') << key << Ch('>')
172     Если (want_pretty)
173       Операция — stream << Ch('\n')
```

<a id="sym-1732501"></a>

## boost::property_tree::xml_parser::write_xml_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_write.hpp, строка 180 · function

```
void boost::property_tree::xml_parser::write_xml_internal(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,const std::string & filename,const xml_writer_settings<typename Ptree::key_type> & settings)
```

AST · строки 180–193

```
185 Операция — typedef typename Ptree::key_type Str;
186 Операция — stream << detail::widen<Str>("<?xml version=\"1.0\" encoding=\"") << settings.encoding << detail::widen<Str>("\"?>\n")
189 Вызывает write_xml_element(stream, Str(), pt, -1, settings)
190 Вызывает stream.flush()
191 Если (!stream)
192   Вызывает BOOST_PROPERTY_TREE_THROW(xml_parser_error("write error", filename, 0))
```

<a id="sym-1732502"></a>

## boost::property_tree::xml_parser::widen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_writer_settings.hpp, строка 22 · function

```
Str boost::property_tree::xml_parser::widen(const char * text)
```

AST · строки 22–32

```
24 Операция — typedef typename Str::value_type Ch;
25 Объявляет — Str result;
26 Цикл с условием — while (*text)
28   Обновляет result операцией += с Ch(*text)
29   Операция — ++text
31 Возвращает result
```

<a id="sym-1732503"></a>

## boost::property_tree::xml_parser::xml_writer_settings::xml_writer_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_writer_settings.hpp, строка 40 · function

```
boost::property_tree::xml_parser::xml_writer_settings::xml_writer_settings(Ch inchar=Ch (' '),typename Str::size_type incount=0,const Str & enc=widen<Str> ("utf-8"))
```

AST · строки 40–47

```
43 Инициализирует — : indent_char(inchar) , indent_count(incount) , encoding(enc)
46 Пустое тело функции.
```

<a id="sym-1732504"></a>

## boost::property_tree::xml_parser::xml_writer_make_settings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/detail/xml_parser_writer_settings.hpp, строка 55 · function

```
xml_writer_settings<Str> boost::property_tree::xml_parser::xml_writer_make_settings(typename Str::value_type indent_char=(typename Str::value_type)(' '),typename Str::size_type indent_count=0,const Str & encoding=widen<Str> ("utf-8"))
```

AST · строки 55–60

```
59 Возвращает xml_writer_settings<Str>(indent_char, indent_count, encoding)
```

<a id="sym-1732505"></a>

## boost::property_tree::ptree_error::ptree_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/exceptions.hpp, строка 32 · prototype

```
boost::property_tree::ptree_error::ptree_error(const std::string & what)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732260)

Комментарий исходника

```
Instantiate a ptree_error instance with the given message.
@param what The message to associate with this error.
```

<a id="sym-1732506"></a>

## boost::property_tree::ptree_bad_data::ptree_bad_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/exceptions.hpp, строка 46 · prototype

```
boost::property_tree::ptree_bad_data::ptree_bad_data(const std::string & what,const T & data)
```

Комментарий исходника

```
Instantiate a ptree_bad_data instance with the given message and
data.
@param what The message to associate with this error.
@param data The value associated with this error that was the source
of the translation failure.
```

<a id="sym-1732507"></a>

## boost::property_tree::ptree_bad_data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/exceptions.hpp, строка 52 · prototype

```
T boost::property_tree::ptree_bad_data::data() const
```

Комментарий исходника

```
Retrieve the data associated with this error. This is the source
value that failed to be translated. You need to explicitly
specify its type.
```

<a id="sym-1732508"></a>

## boost::property_tree::ptree_bad_path::ptree_bad_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/exceptions.hpp, строка 66 · prototype

```
boost::property_tree::ptree_bad_path::ptree_bad_path(const std::string & what,const T & path)
```

Комментарий исходника

```
Instantiate a ptree_bad_path with the given message and path data.
@param what The message to associate with this error.
@param path The path that could not be found in the property_tree.
```

<a id="sym-1732509"></a>

## boost::property_tree::ptree_bad_path::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/exceptions.hpp, строка 71 · prototype

```
T boost::property_tree::ptree_bad_path::path() const
```

Комментарий исходника

```
Retrieve the invalid path. You need to explicitly specify the
type of path.
```

<a id="sym-1732510"></a>

## boost::property_tree::id_translator::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/id_translator.hpp, строка 29 · function

```
boost::optional<T> boost::property_tree::id_translator::get_value(const T & v)
```

AST · строки 29–29

```
29 Возвращает v
```

<a id="sym-1732511"></a>

## boost::property_tree::id_translator::put_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/id_translator.hpp, строка 30 · function

```
boost::optional<T> boost::property_tree::id_translator::put_value(const T & v)
```

AST · строки 30–30

```
30 Возвращает v
```

<a id="sym-1732512"></a>

## boost::property_tree::info_parser::read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/info_parser.hpp, строка 30 · function

```
void boost::property_tree::info_parser::read_info(std::basic_istream<Ch> & stream,Ptree & pt)
```

AST · строки 30–35

```
32 Объявляет — Ptree local;
33 Вызывает read_info_internal(stream, local, std::string(), 0)
34 Вызывает pt.swap(local)
```

<a id="sym-1732513"></a>

## boost::property_tree::info_parser::read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/info_parser.hpp, строка 43 · function

```
void boost::property_tree::info_parser::read_info(std::basic_istream<Ch> & stream,Ptree & pt,const Ptree & default_ptree)
```

AST · строки 43–51

```
46 Защищённый блок — try
47   Вызывает read_info(stream, pt)
48   Обработчик исключения — catch(file_parser_error &)
49     Записывает в pt значение default_ptree
```

<a id="sym-1732514"></a>

## boost::property_tree::info_parser::read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/info_parser.hpp, строка 62 · function

```
void boost::property_tree::info_parser::read_info(const std::string & filename,Ptree & pt,const std::locale & loc=std::locale ())
```

AST · строки 62–75

```
65 Объявляет — std::basic_ifstream<typename Ptree::key_type::value_type> stream(filename.c_str());
67 Если (!stream)
68   Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "cannot open file for reading", filename, 0))
71 Вызывает stream.imbue(loc)
72 Объявляет — Ptree local;
73 Вызывает read_info_internal(stream, local, filename, 0)
74 Вызывает pt.swap(local)
```

<a id="sym-1732515"></a>

## boost::property_tree::info_parser::read_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/info_parser.hpp, строка 85 · function

```
void boost::property_tree::info_parser::read_info(const std::string & filename,Ptree & pt,const Ptree & default_ptree,const std::locale & loc=std::locale ())
```

AST · строки 85–95

```
90 Защищённый блок — try
91   Вызывает read_info(filename, pt, loc)
92   Обработчик исключения — catch(file_parser_error &)
93     Записывает в pt значение default_ptree
```

<a id="sym-1732516"></a>

## boost::property_tree::info_parser::write_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/info_parser.hpp, строка 104 · function

```
void boost::property_tree::info_parser::write_info(std::basic_ostream<Ch> & stream,const Ptree & pt,const info_writer_settings<Ch> & settings=info_writer_settings<Ch> ())
```

AST · строки 104–110

```
109 Вызывает write_info_internal(stream, pt, std::string(), settings)
```

<a id="sym-1732517"></a>

## boost::property_tree::info_parser::write_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/info_parser.hpp, строка 121 · function

```
void boost::property_tree::info_parser::write_info(const std::string & filename,const Ptree & pt,const std::locale & loc=std::locale (),const info_writer_settings<typename Ptree::key_type::value_type> & settings=info_writer_make_settings<typename Ptree::key_type::value_type> ())
```

AST · строки 121–138

```
130 Объявляет — std::basic_ofstream<typename Ptree::key_type::value_type> stream(filename.c_str());
132 Если (!stream)
133   Вызывает BOOST_PROPERTY_TREE_THROW(info_parser_error( "cannot open file for writing", filename, 0))
136 Вызывает stream.imbue(loc)
137 Вызывает write_info_internal(stream, pt, filename, settings)
```

<a id="sym-1732518"></a>

## boost::property_tree::ini_parser::validate_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 31 · function

```
bool boost::property_tree::ini_parser::validate_flags(int flags)
```

Результат определяет оператор == для левого операнда flags и правого операнда 0.

AST · строки 31–34

```
33 Возвращает flags == 0
```

<a id="sym-1732519"></a>

## boost::property_tree::ini_parser::ini_parser_error::ini_parser_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 48 · function

```
boost::property_tree::ini_parser::ini_parser_error::ini_parser_error(const std::string & message,const std::string & filename,unsigned long line)
```

AST · строки 48–53

```
51 Инициализирует — : file_parser_error(message, filename, line)
52 Пустое тело функции.
```

<a id="sym-1732520"></a>

## boost::property_tree::ini_parser::read_ini

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 65 · function

```
void boost::property_tree::ini_parser::read_ini(std::basic_istream<typename Ptree::key_type::value_type> & stream,Ptree & pt)
```

AST · строки 65–146

```
69 Операция — typedef typename Ptree::key_type::value_type Ch;
70 Операция — typedef std::basic_string<Ch> Str;
71 Объявляет — const Ch semicolon = stream.widen(';');
72 Объявляет — const Ch hash = stream.widen('#');
73 Объявляет — const Ch lbracket = stream.widen('[');
74 Объявляет — const Ch rbracket = stream.widen(']');
76 Объявляет — Ptree local;
77 Объявляет — unsigned long line_no = 0;
78 Объявляет — Ptree *section = 0;
79 Объявляет — Str line;
82 Цикл с условием — while (stream.good())
86   Операция — ++line_no
87   Вызывает std::getline(stream, line)
88   Если (!stream.good() && !stream.eof())
89     Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "read error", "", line_no))
93   Записывает в line значение property_tree::detail::trim(line, stream.getloc())
94   Если (!line.empty())
97     Если (line[0] == semicolon || line[0] == hash)
101     Иначе
101       Если (line[0] == lbracket)
104         Если (section && section->empty())
105           Вызывает local.pop_back()
106         Объявляет — typename Str::size_type end = line.find(rbracket);
107         Если (end == Str::npos)
108           Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "unmatched '['", "", line_no))
110         Объявляет — Str key = property_tree::detail::trim( line.substr(1, end - 1), stream.getloc());
112         Если (local.find(key) != local.not_found())
113           Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "duplicate section name", "", line_no))
115         Записывает в section значение &local.push_back( std::make_pair(key, Ptree()))->second
118       Иначе
120         Объявляет — Ptree &container = section ? *section : local;
121         Объявляет — typename Str::size_type eqpos = line.find(Ch('='));
122         Если (eqpos == Str::npos)
123           Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "'=' character not found in line", "", line_no))
125         Если (eqpos == 0)
126           Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "key expected", "", line_no))
128         Объявляет — Str key = property_tree::detail::trim( line.substr(0, eqpos), stream.getloc());
130         Объявляет — Str data = property_tree::detail::trim( line.substr(eqpos + 1, Str::npos), stream.getloc());
132         Если (container.find(key) != container.not_found())
133           Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "duplicate key name", "", line_no))
135         Вызывает container.push_back(std::make_pair(key, Ptree(data)))
140 Если (section && section->empty())
141   Вызывает local.pop_back()
144 Вызывает pt.swap(local)
```

<a id="sym-1732521"></a>

## boost::property_tree::ini_parser::read_ini

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 158 · function

```
void boost::property_tree::ini_parser::read_ini(const std::string & filename,Ptree & pt,const std::locale & loc=std::locale ())
```

AST · строки 158–175

```
162 Объявляет — std::basic_ifstream<typename Ptree::key_type::value_type> stream(filename.c_str());
164 Если (!stream)
165   Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "cannot open file", filename, 0))
167 Вызывает stream.imbue(loc)
168 Защищённый блок — try
169   Вызывает read_ini(stream, pt)
171   Обработчик исключения — catch (ini_parser_error &e)
172     Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( e.message(), filename, e.line()))
```

<a id="sym-1732522"></a>

## boost::property_tree::ini_parser::detail::check_dupes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 180 · function

```
void boost::property_tree::ini_parser::detail::check_dupes(const Ptree & pt)
```

AST · строки 180–194

```
182 Если (pt.size() <= 1)
183   Завершает вызов без значения
184 Объявляет — const typename Ptree::key_type *lastkey = 0;
185 Объявляет — typename Ptree::const_assoc_iterator it = pt.ordered_begin(), end = pt.not_found();
187 Записывает в lastkey значение &it->first
188 Цикл — for(++it; it != end; ++it)
189   Если (*lastkey == it->first)
190     Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "duplicate key", "", 0))
192   Записывает в lastkey значение &it->first
```

<a id="sym-1732523"></a>

## boost::property_tree::ini_parser::detail::write_keys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 197 · function

```
void boost::property_tree::ini_parser::detail::write_keys(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,bool throw_on_children)
```

AST · строки 197–219

```
203 Операция — typedef typename Ptree::key_type::value_type Ch;
204 Цикл — for (typename Ptree::const_iterator it = pt.begin(), end = pt.end(); it != end; ++it)
207   Если (!it->second.empty())
208     Если (throw_on_children)
209       Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "ptree is too deep", "", 0))
212     Переходит к следующей итерации — continue;
214   Операция — stream << it->first << Ch('=') << it->second.template get_value< std::basic_string<Ch> >() << Ch('\n')
```

<a id="sym-1732524"></a>

## boost::property_tree::ini_parser::detail::write_top_level_keys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 222 · function

```
void boost::property_tree::ini_parser::detail::write_top_level_keys(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt)
```

Передаёт управление write_keys с аргументами stream, pt, false. Сам вызов записан как отдельная инструкция.

AST · строки 222–228

```
227 Вызывает write_keys(stream, pt, false)
```

<a id="sym-1732525"></a>

## boost::property_tree::ini_parser::detail::write_sections

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 231 · function

```
void boost::property_tree::ini_parser::detail::write_sections(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt)
```

AST · строки 231–249

```
236 Операция — typedef typename Ptree::key_type::value_type Ch;
237 Цикл — for (typename Ptree::const_iterator it = pt.begin(), end = pt.end(); it != end; ++it)
240   Если (!it->second.empty())
241     Вызывает check_dupes(it->second)
242     Если (!it->second.data().empty())
243       Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "mixed data and children", "", 0))
245     Операция — stream << Ch('[') << it->first << Ch(']') << Ch('\n')
246     Вызывает write_keys(stream, it->second, true)
```

<a id="sym-1732526"></a>

## boost::property_tree::ini_parser::write_ini

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 268 · function

```
void boost::property_tree::ini_parser::write_ini(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,int flags=0)
```

AST · строки 268–284

```
274 Вызывает BOOST_ASSERT(validate_flags(flags))
275 Операция — (void)flags
277 Если (!pt.data().empty())
278   Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "ptree has data on root", "", 0))
280 Вызывает detail::check_dupes(pt)
282 Вызывает detail::write_top_level_keys(stream, pt)
283 Вызывает detail::write_sections(stream, pt)
```

<a id="sym-1732527"></a>

## boost::property_tree::ini_parser::write_ini

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ini_parser.hpp, строка 305 · function

```
void boost::property_tree::ini_parser::write_ini(const std::string & filename,const Ptree & pt,int flags=0,const std::locale & loc=std::locale ())
```

AST · строки 305–327

```
310 Объявляет — std::basic_ofstream<typename Ptree::key_type::value_type> stream(filename.c_str());
312 Если (!stream)
313   Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "cannot open file", filename, 0))
315 Вызывает stream.imbue(loc)
316 Защищённый блок — try
317   Вызывает write_ini(stream, pt, flags)
319   Обработчик исключения — catch (ini_parser_error &e)
320     Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( e.message(), filename, e.line()))
323 Вызывает stream.flush()
324 Если (!stream)
325   Вызывает BOOST_PROPERTY_TREE_THROW(ini_parser_error( "write error", filename, 0))
```

<a id="sym-1732528"></a>

## boost::property_tree::json_parser::read_json

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser.hpp, строка 41 · function

```
void boost::property_tree::json_parser::read_json(std::basic_istream<typename Ptree::key_type::value_type> & stream,Ptree & pt)
```

AST · строки 41–47

```
46 Вызывает detail::read_json_internal(stream, pt, std::string())
```

<a id="sym-1732529"></a>

## boost::property_tree::json_parser::read_json

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser.hpp, строка 65 · function

```
void boost::property_tree::json_parser::read_json(const std::string & filename,Ptree & pt,const std::locale & loc=std::locale ())
```

AST · строки 65–76

```
69 Объявляет — std::basic_ifstream<typename Ptree::key_type::value_type> stream(filename.c_str());
71 Если (!stream)
72   Вызывает BOOST_PROPERTY_TREE_THROW(json_parser_error( "cannot open file", filename, 0))
74 Вызывает stream.imbue(loc)
75 Вызывает detail::read_json_internal(stream, pt, filename)
```

<a id="sym-1732530"></a>

## boost::property_tree::json_parser::write_json

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser.hpp, строка 93 · function

```
void boost::property_tree::json_parser::write_json(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,bool pretty=true)
```

AST · строки 93–100

```
99 Вызывает write_json_internal(stream, pt, std::string(), pretty)
```

<a id="sym-1732531"></a>

## boost::property_tree::json_parser::write_json

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser.hpp, строка 117 · function

```
void boost::property_tree::json_parser::write_json(const std::string & filename,const Ptree & pt,const std::locale & loc=std::locale (),bool pretty=true)
```

AST · строки 117–129

```
122 Объявляет — std::basic_ofstream<typename Ptree::key_type::value_type> stream(filename.c_str());
124 Если (!stream)
125   Вызывает BOOST_PROPERTY_TREE_THROW(json_parser_error( "cannot open file", filename, 0))
127 Вызывает stream.imbue(loc)
128 Вызывает write_json_internal(stream, pt, filename, pretty)
```

<a id="sym-1732532"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_nl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 17 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_nl(char c) const
```

AST · строки 17–17

```
17 Возвращает c == '\n'
```

<a id="sym-1732533"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_ws

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 18 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_ws(char c) const
```

AST · строки 18–20

```
19 Возвращает c == ' ' || c == '\t' || c == '\n' || c == '\r'
```

<a id="sym-1732534"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_minus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 22 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_minus(char c) const
```

AST · строки 22–22

```
22 Возвращает c == '-'
```

<a id="sym-1732535"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_plusminus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 23 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_plusminus(char c) const
```

AST · строки 23–23

```
23 Возвращает c == '+' || c == '-'
```

<a id="sym-1732536"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 24 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_dot(char c) const
```

AST · строки 24–24

```
24 Возвращает c == '.'
```

<a id="sym-1732537"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_eE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 25 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_eE(char c) const
```

AST · строки 25–25

```
25 Возвращает c == 'e' || c == 'E'
```

<a id="sym-1732538"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 26 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_0(char c) const
```

AST · строки 26–26

```
26 Возвращает c == '0'
```

<a id="sym-1732539"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 27 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_digit(char c) const
```

AST · строки 27–27

```
27 Возвращает c >= '0' && c <= '9'
```

<a id="sym-1732540"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_digit0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 28 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_digit0(char c) const
```

AST · строки 28–28

```
28 Возвращает c >= '1' && c <= '9'
```

<a id="sym-1732541"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_quote

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 30 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_quote(char c) const
```

AST · строки 30–30

```
30 Возвращает c == '"'
```

<a id="sym-1732542"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_backslash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 31 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_backslash(char c) const
```

AST · строки 31–31

```
31 Возвращает c == '\\'
```

<a id="sym-1732543"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_slash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 32 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_slash(char c) const
```

AST · строки 32–32

```
32 Возвращает c == '/'
```

<a id="sym-1732544"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_comma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 34 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_comma(char c) const
```

AST · строки 34–34

```
34 Возвращает c == ','
```

<a id="sym-1732545"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_open_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 35 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_open_bracket(char c) const
```

AST · строки 35–35

```
35 Возвращает c == '['
```

<a id="sym-1732546"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_close_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 36 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_close_bracket(char c) const
```

AST · строки 36–36

```
36 Возвращает c == ']'
```

<a id="sym-1732547"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_colon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 37 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_colon(char c) const
```

AST · строки 37–37

```
37 Возвращает c == ':'
```

<a id="sym-1732548"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_open_brace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 38 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_open_brace(char c) const
```

AST · строки 38–38

```
38 Возвращает c == '{'
```

<a id="sym-1732549"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_close_brace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 39 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_close_brace(char c) const
```

AST · строки 39–39

```
39 Возвращает c == '}'
```

<a id="sym-1732550"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 41 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_a(char c) const
```

AST · строки 41–41

```
41 Возвращает c == 'a'
```

<a id="sym-1732551"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 42 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_b(char c) const
```

AST · строки 42–42

```
42 Возвращает c == 'b'
```

<a id="sym-1732552"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_e

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 43 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_e(char c) const
```

AST · строки 43–43

```
43 Возвращает c == 'e'
```

<a id="sym-1732553"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 44 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_f(char c) const
```

AST · строки 44–44

```
44 Возвращает c == 'f'
```

<a id="sym-1732554"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_l

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 45 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_l(char c) const
```

AST · строки 45–45

```
45 Возвращает c == 'l'
```

<a id="sym-1732555"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 46 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_n(char c) const
```

AST · строки 46–46

```
46 Возвращает c == 'n'
```

<a id="sym-1732556"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 47 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_r(char c) const
```

AST · строки 47–47

```
47 Возвращает c == 'r'
```

<a id="sym-1732557"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 48 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_s(char c) const
```

AST · строки 48–48

```
48 Возвращает c == 's'
```

<a id="sym-1732558"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 49 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_t(char c) const
```

AST · строки 49–49

```
49 Возвращает c == 't'
```

<a id="sym-1732559"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_u

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 50 · function

```
bool boost::property_tree::json_parser::detail::external_ascii_superset_encoding::is_u(char c) const
```

AST · строки 50–50

```
50 Возвращает c == 'u'
```

<a id="sym-1732560"></a>

## boost::property_tree::json_parser::detail::external_ascii_superset_encoding::decode_hexdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 52 · function

```
int boost::property_tree::json_parser::detail::external_ascii_superset_encoding::decode_hexdigit(char c)
```

AST · строки 52–57

```
53 Если (c >= '0' && c <= '9')
53   Возвращает c - '0'
54 Если (c >= 'A' && c <= 'F')
54   Возвращает c - 'A' + 10
55 Если (c >= 'a' && c <= 'f')
55   Возвращает c - 'a' + 10
56 Возвращает -1
```

<a id="sym-1732561"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::to_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 66 · function

```
boost::iterator_range<Iterator> boost::property_tree::json_parser::detail::utf8_utf8_encoding::to_internal(Iterator first,Iterator last) const
```

Возвращает результат boost::make_iterator_range с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–68

```
67 Возвращает boost::make_iterator_range(first, last)
```

<a id="sym-1732562"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::to_internal_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 70 · function

```
char boost::property_tree::json_parser::detail::utf8_utf8_encoding::to_internal_trivial(char c) const
```

AST · строки 70–73

```
71 Вызывает BOOST_ASSERT(static_cast<unsigned char>(c) <= 0x7f)
72 Возвращает c
```

<a id="sym-1732563"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::skip_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 77 · function

```
void boost::property_tree::json_parser::detail::utf8_utf8_encoding::skip_codepoint(Iterator & cur,Sentinel end,EncodingErrorFn error_fn) const
```

AST · строки 77–80

```
79 Вызывает transcode_codepoint(cur, end, DoNothing(), error_fn)
```

<a id="sym-1732564"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::transcode_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 84 · function

```
void boost::property_tree::json_parser::detail::utf8_utf8_encoding::transcode_codepoint(Iterator & cur,Sentinel end,TranscodedFn transcoded_fn,EncodingErrorFn error_fn) const
```

AST · строки 84–109

```
86 Объявляет — unsigned char c = *cur;
87 Операция — ++cur
88 Если (c <= 0x7f)
90   Если (c < 0x20)
91     Вызывает error_fn()
93   Вызывает transcoded_fn(c)
94   Завершает вызов без значения
96 Объявляет — int trailing = trail_table(c);
97 Если (trailing == -1)
99   Вызывает error_fn()
101 Вызывает transcoded_fn(c)
102 Цикл — for (int i = 0; i < trailing; ++i)
103   Если (cur == end || !is_trail(*cur))
104     Вызывает error_fn()
106   Вызывает transcoded_fn(*cur)
107   Операция — ++cur
```

<a id="sym-1732565"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::feed_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 112 · function

```
void boost::property_tree::json_parser::detail::utf8_utf8_encoding::feed_codepoint(unsigned codepoint,TranscodedFn transcoded_fn) const
```

AST · строки 112–129

```
114 Если (codepoint <= 0x7f)
115   Вызывает transcoded_fn(static_cast<char>(codepoint))
116 Иначе
116   Если (codepoint <= 0x7ff)
117     Вызывает transcoded_fn(static_cast<char>(0xc0 | (codepoint >> 6)))
118     Вызывает transcoded_fn(trail(codepoint))
119   Иначе
119     Если (codepoint <= 0xffff)
120       Вызывает transcoded_fn(static_cast<char>(0xe0 | (codepoint >> 12)))
121       Вызывает transcoded_fn(trail(codepoint >> 6))
122       Вызывает transcoded_fn(trail(codepoint))
123     Иначе
123       Если (codepoint <= 0x10ffff)
124         Вызывает transcoded_fn(static_cast<char>(0xf0 | (codepoint >> 18)))
125         Вызывает transcoded_fn(trail(codepoint >> 12))
126         Вызывает transcoded_fn(trail(codepoint >> 6))
127         Вызывает transcoded_fn(trail(codepoint))
```

<a id="sym-1732566"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::skip_introduction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 132 · function

```
void boost::property_tree::json_parser::detail::utf8_utf8_encoding::skip_introduction(Iterator & cur,Sentinel end) const
```

AST · строки 132–138

```
133 Если (cur != end && static_cast<unsigned char>(*cur) == 0xef)
134   Если (++cur == end)
134     Завершает вызов без значения
135   Если (++cur == end)
135     Завершает вызов без значения
136   Если (++cur == end)
136     Завершает вызов без значения
```

<a id="sym-1732567"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::DoNothing::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 142 · function

```
void boost::property_tree::json_parser::detail::utf8_utf8_encoding::DoNothing::operator ()(char) const
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1732568"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::is_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 145 · function

```
bool boost::property_tree::json_parser::detail::utf8_utf8_encoding::is_trail(unsigned char c) const
```

AST · строки 145–147

```
146 Возвращает (c & 0xc0) == 0x80
```

<a id="sym-1732569"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::trail_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 149 · function

```
int boost::property_tree::json_parser::detail::utf8_utf8_encoding::trail_table(unsigned char c) const
```

AST · строки 149–159

```
150 Объявляет — static const signed char table[] = { /* not a lead byte */ /* 0x10???sss */ -1, -1, -1, -1, -1, -1, -1, -1, /* 0x110??sss */ 1, 1, 1, 1, /* 1 trailing byte */ /* 0x1110?sss */ 2, 2, /* 2 trailing bytes */ /* 0x11110sss */ 3, /* 3 trailing bytes */ /* 0x11111sss */ -1 /* 4 or 5 trailing bytes, disallowed */ };
158 Возвращает table[(c & 0x7f) >> 3]
```

<a id="sym-1732570"></a>

## boost::property_tree::json_parser::detail::utf8_utf8_encoding::trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/narrow_encoding.hpp, строка 161 · function

```
char boost::property_tree::json_parser::detail::utf8_utf8_encoding::trail(unsigned unmasked) const
```

AST · строки 161–163

```
162 Возвращает static_cast<char>(0x80 | (unmasked & 0x3f))
```

<a id="sym-1732571"></a>

## boost::property_tree::json_parser::detail::source::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 26 · function

```
boost::property_tree::json_parser::detail::source::source(Encoding & encoding)
```

AST · строки 26–26

```
26 Инициализирует — : encoding(encoding)
26 Пустое тело функции.
```

<a id="sym-1732572"></a>

## boost::property_tree::json_parser::detail::source::set_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 29 · function

```
void boost::property_tree::json_parser::detail::source::set_input(const std::string & filename,const Range & r)
```

AST · строки 29–41

```
31 Записывает в this->filename значение filename
32 Записывает в cur значение r.begin()
33 Записывает в end значение r.end()
38 Вызывает encoding.skip_introduction(cur, end)
39 Записывает в line значение 1
40 Записывает в offset значение 0
```

<a id="sym-1732573"></a>

## boost::property_tree::json_parser::detail::source::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 43 · function

```
bool boost::property_tree::json_parser::detail::source::done() const
```

Результат определяет оператор == для левого операнда cur и правого операнда end.

AST · строки 43–43

```
43 Возвращает cur == end
```

<a id="sym-1732574"></a>

## boost::property_tree::json_parser::detail::source::parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 45 · function

```
void boost::property_tree::json_parser::detail::source::parse_error(const char * msg)
```

AST · строки 45–48

```
46 Вызывает BOOST_PROPERTY_TREE_THROW( json_parser_error(msg, filename, line))
```

<a id="sym-1732575"></a>

## boost::property_tree::json_parser::detail::source::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 50 · function

```
void boost::property_tree::json_parser::detail::source::next()
```

AST · строки 50–58

```
51 Если (encoding.is_nl(*cur))
52   Операция — ++line
53   Записывает в offset значение 0
54 Иначе
55   Операция — ++offset
57 Операция — ++cur
```

<a id="sym-1732576"></a>

## boost::property_tree::json_parser::detail::source::have

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 61 · function

```
bool boost::property_tree::json_parser::detail::source::have(encoding_predicate p,Action & a)
```

AST · строки 61–68

```
62 Объявляет — bool found = cur != end && (encoding.*p)(*cur);
63 Если (found)
64   Вызывает a(*cur)
65   Вызывает next()
67 Возвращает found
```

<a id="sym-1732577"></a>

## boost::property_tree::json_parser::detail::source::have

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 70 · function

```
bool boost::property_tree::json_parser::detail::source::have(encoding_predicate p)
```

AST · строки 70–73

```
71 Объявляет — DoNothing n;
72 Возвращает have(p, n)
```

<a id="sym-1732578"></a>

## boost::property_tree::json_parser::detail::source::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 76 · function

```
void boost::property_tree::json_parser::detail::source::expect(encoding_predicate p,const char * msg,Action & a)
```

AST · строки 76–80

```
77 Если (!have(p, a))
78   Вызывает parse_error(msg)
```

<a id="sym-1732579"></a>

## boost::property_tree::json_parser::detail::source::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 82 · function

```
void boost::property_tree::json_parser::detail::source::expect(encoding_predicate p,const char * msg)
```

AST · строки 82–85

```
83 Объявляет — DoNothing n;
84 Вызывает expect(p, msg, n)
```

<a id="sym-1732580"></a>

## boost::property_tree::json_parser::detail::source::need_cur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 87 · function

```
code_unit boost::property_tree::json_parser::detail::source::need_cur(const char * msg)
```

AST · строки 87–92

```
88 Если (cur == end)
89   Вызывает parse_error(msg)
91 Возвращает *cur
```

<a id="sym-1732581"></a>

## boost::property_tree::json_parser::detail::source::raw_cur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 94 · function

```
Iterator & boost::property_tree::json_parser::detail::source::raw_cur()
```

Границы Ctags · строки 94–94

```
94 Возвращает cur
```

<a id="sym-1732582"></a>

## boost::property_tree::json_parser::detail::source::raw_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 95 · function

```
Sentinel boost::property_tree::json_parser::detail::source::raw_end()
```

AST · строки 95–95

```
95 Возвращает end
```

<a id="sym-1732583"></a>

## boost::property_tree::json_parser::detail::source::DoNothing::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 99 · function

```
void boost::property_tree::json_parser::detail::source::DoNothing::operator ()(code_unit) const
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1732584"></a>

## boost::property_tree::json_parser::detail::number_callback_adapter::number_callback_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 116 · function

```
boost::property_tree::json_parser::detail::number_callback_adapter::number_callback_adapter(Callbacks & callbacks,Encoding & encoding,Iterator & cur)
```

AST · строки 116–119

```
118 Инициализирует — : callbacks(callbacks), encoding(encoding), first(cur), cur(cur)
119 Пустое тело функции.
```

<a id="sym-1732585"></a>

## boost::property_tree::json_parser::detail::number_callback_adapter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 121 · function

```
void boost::property_tree::json_parser::detail::number_callback_adapter::operator ()(typename Encoding::external_char)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1732586"></a>

## boost::property_tree::json_parser::detail::number_callback_adapter::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 123 · function

```
void boost::property_tree::json_parser::detail::number_callback_adapter::finish() const
```

AST · строки 123–125

```
124 Вызывает callbacks.on_number(encoding.to_internal(first, cur))
```

<a id="sym-1732587"></a>

## boost::property_tree::json_parser::detail::number_callback_adapter::number_callback_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 128 · prototype

```
boost::property_tree::json_parser::detail::number_callback_adapter::number_callback_adapter(const number_callback_adapter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732588"></a>

## boost::property_tree::json_parser::detail::number_callback_adapter::number_callback_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 141 · function

```
boost::property_tree::json_parser::detail::number_callback_adapter::number_callback_adapter(Callbacks & callbacks,Encoding & encoding,Iterator &)
```

AST · строки 141–144

```
143 Инициализирует — : callbacks(callbacks), encoding(encoding), first(true)
144 Пустое тело функции.
```

<a id="sym-1732589"></a>

## boost::property_tree::json_parser::detail::number_callback_adapter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 146 · function

```
void boost::property_tree::json_parser::detail::number_callback_adapter::operator ()(typename Encoding::external_char c)
```

AST · строки 146–152

```
147 Если (first)
148   Вызывает callbacks.on_begin_number()
149   Записывает в first значение false
151 Вызывает callbacks.on_digit(encoding.to_internal_trivial(c))
```

<a id="sym-1732590"></a>

## boost::property_tree::json_parser::detail::number_callback_adapter::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 154 · function

```
void boost::property_tree::json_parser::detail::number_callback_adapter::finish() const
```

Передаёт управление callbacks.on_end_number без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–156

```
155 Вызывает callbacks.on_end_number()
```

<a id="sym-1732591"></a>

## boost::property_tree::json_parser::detail::number_callback_adapter::number_callback_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 158 · prototype

```
boost::property_tree::json_parser::detail::number_callback_adapter::number_callback_adapter(const number_callback_adapter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732592"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::string_callback_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 171 · function

```
boost::property_tree::json_parser::detail::string_callback_adapter::string_callback_adapter(Callbacks & callbacks,Encoding & encoding,Iterator & cur)
```

AST · строки 171–175

```
173 Инициализирует — : callbacks(callbacks), encoding(encoding), cur(cur), run_begin(cur)
175 Пустое тело функции.
```

<a id="sym-1732593"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::start_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 177 · function

```
void boost::property_tree::json_parser::detail::string_callback_adapter::start_run()
```

Выполняет присваивание run_begin из cur. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–179

```
178 Записывает в run_begin значение cur
```

<a id="sym-1732594"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::finish_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 181 · function

```
void boost::property_tree::json_parser::detail::string_callback_adapter::finish_run()
```

AST · строки 181–183

```
182 Вызывает callbacks.on_code_units(encoding.to_internal(run_begin, cur))
```

<a id="sym-1732595"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::process_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 186 · function

```
void boost::property_tree::json_parser::detail::string_callback_adapter::process_codepoint(Sentinel end,EncodingErrorFn error_fn)
```

Передаёт управление encoding.skip_codepoint с аргументами cur, end, error_fn. Сам вызов записан как отдельная инструкция.

AST · строки 186–188

```
187 Вызывает encoding.skip_codepoint(cur, end, error_fn)
```

<a id="sym-1732596"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::string_callback_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 191 · prototype

```
boost::property_tree::json_parser::detail::string_callback_adapter::string_callback_adapter(const string_callback_adapter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732597"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::string_callback_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 204 · function

```
boost::property_tree::json_parser::detail::string_callback_adapter::string_callback_adapter(Callbacks & callbacks,Encoding & encoding,Iterator & cur)
```

AST · строки 204–207

```
206 Инициализирует — : callbacks(callbacks), encoding(encoding), cur(cur)
207 Пустое тело функции.
```

<a id="sym-1732598"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::start_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 209 · function

```
void boost::property_tree::json_parser::detail::string_callback_adapter::start_run()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1732599"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::finish_run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 211 · function

```
void boost::property_tree::json_parser::detail::string_callback_adapter::finish_run()
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1732600"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::process_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 214 · function

```
void boost::property_tree::json_parser::detail::string_callback_adapter::process_codepoint(Sentinel end,EncodingErrorFn error_fn)
```

AST · строки 214–219

```
215 Вызывает encoding.transcode_codepoint(cur, end, boost::bind(&Callbacks::on_code_unit, boost::ref(callbacks), boost::placeholders::_1), error_fn)
```

<a id="sym-1732601"></a>

## boost::property_tree::json_parser::detail::string_callback_adapter::string_callback_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 222 · prototype

```
boost::property_tree::json_parser::detail::string_callback_adapter::string_callback_adapter(const string_callback_adapter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732602"></a>

## boost::property_tree::json_parser::detail::parser::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 241 · function

```
boost::property_tree::json_parser::detail::parser::parser(Callbacks & callbacks,Encoding & encoding)
```

AST · строки 241–243

```
242 Инициализирует — : callbacks(callbacks), encoding(encoding), src(encoding)
243 Пустое тело функции.
```

<a id="sym-1732603"></a>

## boost::property_tree::json_parser::detail::parser::set_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 246 · function

```
void boost::property_tree::json_parser::detail::parser::set_input(const std::string & filename,const Range & r)
```

Передаёт управление src.set_input с аргументами filename, r. Сам вызов записан как отдельная инструкция.

AST · строки 246–248

```
247 Вызывает src.set_input(filename, r)
```

<a id="sym-1732604"></a>

## boost::property_tree::json_parser::detail::parser::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 250 · function

```
void boost::property_tree::json_parser::detail::parser::finish()
```

AST · строки 250–255

```
251 Вызывает skip_ws()
252 Если (!src.done())
253   Вызывает parse_error("garbage after data")
```

<a id="sym-1732605"></a>

## boost::property_tree::json_parser::detail::parser::parse_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 257 · function

```
void boost::property_tree::json_parser::detail::parser::parse_value()
```

AST · строки 257–265

```
258 Если (parse_object())
258   Завершает вызов без значения
259 Если (parse_array())
259   Завершает вызов без значения
260 Если (parse_string())
260   Завершает вызов без значения
261 Если (parse_boolean())
261   Завершает вызов без значения
262 Если (parse_null())
262   Завершает вызов без значения
263 Если (parse_number())
263   Завершает вызов без значения
264 Вызывает parse_error("expected value")
```

<a id="sym-1732606"></a>

## boost::property_tree::json_parser::detail::parser::parse_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 267 · function

```
bool boost::property_tree::json_parser::detail::parser::parse_null()
```

AST · строки 267–277

```
268 Вызывает skip_ws()
269 Если (!have(&Encoding::is_n))
270   Возвращает false
272 Вызывает expect(&Encoding::is_u, "expected 'null'")
273 Вызывает expect(&Encoding::is_l, "expected 'null'")
274 Вызывает expect(&Encoding::is_l, "expected 'null'")
275 Вызывает callbacks.on_null()
276 Возвращает true
```

<a id="sym-1732607"></a>

## boost::property_tree::json_parser::detail::parser::parse_boolean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 279 · function

```
bool boost::property_tree::json_parser::detail::parser::parse_boolean()
```

AST · строки 279–297

```
280 Вызывает skip_ws()
281 Если (have(&Encoding::is_t))
282   Вызывает expect(&Encoding::is_r, "expected 'true'")
283   Вызывает expect(&Encoding::is_u, "expected 'true'")
284   Вызывает expect(&Encoding::is_e, "expected 'true'")
285   Вызывает callbacks.on_boolean(true)
286   Возвращает true
288 Если (have(&Encoding::is_f))
289   Вызывает expect(&Encoding::is_a, "expected 'false'")
290   Вызывает expect(&Encoding::is_l, "expected 'false'")
291   Вызывает expect(&Encoding::is_s, "expected 'false'")
292   Вызывает expect(&Encoding::is_e, "expected 'false'")
293   Вызывает callbacks.on_boolean(false)
294   Возвращает true
296 Возвращает false
```

<a id="sym-1732608"></a>

## boost::property_tree::json_parser::detail::parser::parse_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 299 · function

```
bool boost::property_tree::json_parser::detail::parser::parse_number()
```

AST · строки 299–317

```
300 Вызывает skip_ws()
302 Объявляет — number_adapter adapter(callbacks, encoding, src.raw_cur());
303 Объявляет — bool started = false;
304 Если (have(&Encoding::is_minus, adapter))
305   Записывает в started значение true
307 Если (!have(&Encoding::is_0, adapter) && !parse_int_part(adapter))
308   Если (started)
309     Вызывает parse_error("expected digits after -")
311   Возвращает false
313 Вызывает parse_frac_part(adapter)
314 Вызывает parse_exp_part(adapter)
315 Вызывает adapter.finish()
316 Возвращает true
```

<a id="sym-1732609"></a>

## boost::property_tree::json_parser::detail::parser::parse_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 319 · function

```
bool boost::property_tree::json_parser::detail::parser::parse_string()
```

AST · строки 319–344

```
320 Вызывает skip_ws()
322 Если (!have(&Encoding::is_quote))
323   Возвращает false
326 Вызывает callbacks.on_begin_string()
327 Объявляет — string_adapter adapter(callbacks, encoding, src.raw_cur());
328 Цикл с условием — while (!encoding.is_quote(need_cur("unterminated string")))
329   Если (encoding.is_backslash(*src.raw_cur()))
330     Вызывает adapter.finish_run()
331     Вызывает next()
332     Вызывает parse_escape()
333     Вызывает adapter.start_run()
334   Иначе
335     Вызывает adapter.process_codepoint(src.raw_end(), boost::bind(&parser::parse_error, this, "invalid code sequence"))
340 Вызывает adapter.finish_run()
341 Вызывает callbacks.on_end_string()
342 Вызывает next()
343 Возвращает true
```

<a id="sym-1732610"></a>

## boost::property_tree::json_parser::detail::parser::parse_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 346 · function

```
bool boost::property_tree::json_parser::detail::parser::parse_array()
```

AST · строки 346–366

```
347 Вызывает skip_ws()
349 Если (!have(&Encoding::is_open_bracket))
350   Возвращает false
353 Вызывает callbacks.on_begin_array()
354 Вызывает skip_ws()
355 Если (have(&Encoding::is_close_bracket))
356   Вызывает callbacks.on_end_array()
357   Возвращает true
359 Тело цикла — do
360   Вызывает parse_value()
361   Вызывает skip_ws()
359 Условие продолжения — (have(&Encoding::is_comma))
363 Вызывает expect(&Encoding::is_close_bracket, "expected ']' or ','")
364 Вызывает callbacks.on_end_array()
365 Возвращает true
```

<a id="sym-1732611"></a>

## boost::property_tree::json_parser::detail::parser::parse_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 368 · function

```
bool boost::property_tree::json_parser::detail::parser::parse_object()
```

AST · строки 368–393

```
369 Вызывает skip_ws()
371 Если (!have(&Encoding::is_open_brace))
372   Возвращает false
375 Вызывает callbacks.on_begin_object()
376 Вызывает skip_ws()
377 Если (have(&Encoding::is_close_brace))
378   Вызывает callbacks.on_end_object()
379   Возвращает true
381 Тело цикла — do
382   Если (!parse_string())
383     Вызывает parse_error("expected key string")
385   Вызывает skip_ws()
386   Вызывает expect(&Encoding::is_colon, "expected ':'")
387   Вызывает parse_value()
388   Вызывает skip_ws()
381 Условие продолжения — (have(&Encoding::is_comma))
390 Вызывает expect(&Encoding::is_close_brace, "expected '}' or ','")
391 Вызывает callbacks.on_end_object()
392 Возвращает true
```

<a id="sym-1732612"></a>

## boost::property_tree::json_parser::detail::parser::parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 398 · function

```
void boost::property_tree::json_parser::detail::parser::parse_error(const char * msg)
```

Передаёт управление src.parse_error с аргументами msg. Сам вызов записан как отдельная инструкция.

AST · строки 398–398

```
398 Вызывает src.parse_error(msg)
```

<a id="sym-1732613"></a>

## boost::property_tree::json_parser::detail::parser::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 399 · function

```
void boost::property_tree::json_parser::detail::parser::next()
```

Передаёт управление src.next без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 399–399

```
399 Вызывает src.next()
```

<a id="sym-1732614"></a>

## boost::property_tree::json_parser::detail::parser::have

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 401 · function

```
bool boost::property_tree::json_parser::detail::parser::have(encoding_predicate p,Action & a)
```

Возвращает результат src.have с аргументами p, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает src.have(p, a)
```

<a id="sym-1732615"></a>

## boost::property_tree::json_parser::detail::parser::have

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 402 · function

```
bool boost::property_tree::json_parser::detail::parser::have(encoding_predicate p)
```

Возвращает результат src.have с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–402

```
402 Возвращает src.have(p)
```

<a id="sym-1732616"></a>

## boost::property_tree::json_parser::detail::parser::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 404 · function

```
void boost::property_tree::json_parser::detail::parser::expect(encoding_predicate p,const char * msg,Action & a)
```

Передаёт управление src.expect с аргументами p, msg, a. Сам вызов записан как отдельная инструкция.

AST · строки 404–406

```
405 Вызывает src.expect(p, msg, a)
```

<a id="sym-1732617"></a>

## boost::property_tree::json_parser::detail::parser::expect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 407 · function

```
void boost::property_tree::json_parser::detail::parser::expect(encoding_predicate p,const char * msg)
```

Передаёт управление src.expect с аргументами p, msg. Сам вызов записан как отдельная инструкция.

AST · строки 407–409

```
408 Вызывает src.expect(p, msg)
```

<a id="sym-1732618"></a>

## boost::property_tree::json_parser::detail::parser::need_cur

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 410 · function

```
code_unit boost::property_tree::json_parser::detail::parser::need_cur(const char * msg)
```

Возвращает результат src.need_cur с аргументами msg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает src.need_cur(msg)
```

<a id="sym-1732619"></a>

## boost::property_tree::json_parser::detail::parser::skip_ws

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 412 · function

```
void boost::property_tree::json_parser::detail::parser::skip_ws()
```

AST · строки 412–415

```
413 Цикл с условием — while (have(&Encoding::is_ws))
```

<a id="sym-1732620"></a>

## boost::property_tree::json_parser::detail::parser::parse_int_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 417 · function

```
bool boost::property_tree::json_parser::detail::parser::parse_int_part(number_adapter & action)
```

AST · строки 417–423

```
418 Если (!have(&Encoding::is_digit0, action))
419   Возвращает false
421 Вызывает parse_digits(action)
422 Возвращает true
```

<a id="sym-1732621"></a>

## boost::property_tree::json_parser::detail::parser::parse_frac_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 425 · function

```
void boost::property_tree::json_parser::detail::parser::parse_frac_part(number_adapter & action)
```

AST · строки 425–432

```
426 Если (!have(&Encoding::is_dot, action))
427   Завершает вызов без значения
429 Вызывает expect(&Encoding::is_digit, "need at least one digit after '.'", action)
431 Вызывает parse_digits(action)
```

<a id="sym-1732622"></a>

## boost::property_tree::json_parser::detail::parser::parse_exp_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 434 · function

```
void boost::property_tree::json_parser::detail::parser::parse_exp_part(number_adapter & action)
```

AST · строки 434–442

```
435 Если (!have(&Encoding::is_eE, action))
436   Завершает вызов без значения
438 Вызывает have(&Encoding::is_plusminus, action)
439 Вызывает expect(&Encoding::is_digit, "need at least one digit in exponent", action)
441 Вызывает parse_digits(action)
```

<a id="sym-1732623"></a>

## boost::property_tree::json_parser::detail::parser::parse_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 444 · function

```
void boost::property_tree::json_parser::detail::parser::parse_digits(number_adapter & action)
```

AST · строки 444–447

```
445 Цикл с условием — while (have(&Encoding::is_digit, action))
```

<a id="sym-1732624"></a>

## boost::property_tree::json_parser::detail::parser::parse_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 449 · function

```
void boost::property_tree::json_parser::detail::parser::parse_escape()
```

AST · строки 449–471

```
450 Если (have(&Encoding::is_quote))
451   Вызывает feed(0x22)
452 Иначе
452   Если (have(&Encoding::is_backslash))
453     Вызывает feed(0x5c)
454   Иначе
454     Если (have(&Encoding::is_slash))
455       Вызывает feed(0x2f)
456     Иначе
456       Если (have(&Encoding::is_b))
457         Вызывает feed(0x08)
458       Иначе
458         Если (have(&Encoding::is_f))
459           Вызывает feed(0x0c)
460         Иначе
460           Если (have(&Encoding::is_n))
461             Вызывает feed(0x0a)
462           Иначе
462             Если (have(&Encoding::is_r))
463               Вызывает feed(0x0d)
464             Иначе
464               Если (have(&Encoding::is_t))
465                 Вызывает feed(0x09)
466               Иначе
466                 Если (have(&Encoding::is_u))
467                   Вызывает parse_codepoint_ref()
468                 Иначе
469                   Вызывает parse_error("invalid escape sequence")
```

<a id="sym-1732625"></a>

## boost::property_tree::json_parser::detail::parser::parse_hex_quad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 473 · function

```
unsigned boost::property_tree::json_parser::detail::parser::parse_hex_quad()
```

AST · строки 473–486

```
474 Объявляет — unsigned codepoint = 0;
475 Цикл — for (int i = 0; i < 4; ++i)
476   Объявляет — int value = encoding.decode_hexdigit( need_cur("invalid escape sequence"));
478   Если (value < 0)
479     Вызывает parse_error("invalid escape sequence")
481   Обновляет codepoint операцией *= с 16
482   Обновляет codepoint операцией += с value
483   Вызывает next()
485 Возвращает codepoint
```

<a id="sym-1732626"></a>

## boost::property_tree::json_parser::detail::parser::is_surrogate_high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 488 · function

```
bool boost::property_tree::json_parser::detail::parser::is_surrogate_high(unsigned codepoint)
```

AST · строки 488–490

```
489 Возвращает (codepoint & 0xfc00) == 0xd800
```

<a id="sym-1732627"></a>

## boost::property_tree::json_parser::detail::parser::is_surrogate_low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 491 · function

```
bool boost::property_tree::json_parser::detail::parser::is_surrogate_low(unsigned codepoint)
```

AST · строки 491–493

```
492 Возвращает (codepoint & 0xfc00) == 0xdc00
```

<a id="sym-1732628"></a>

## boost::property_tree::json_parser::detail::parser::combine_surrogates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 494 · function

```
unsigned boost::property_tree::json_parser::detail::parser::combine_surrogates(unsigned high,unsigned low)
```

AST · строки 494–496

```
495 Возвращает 0x010000 + (((high & 0x3ff) << 10) | (low & 0x3ff))
```

<a id="sym-1732629"></a>

## boost::property_tree::json_parser::detail::parser::parse_codepoint_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 498 · function

```
void boost::property_tree::json_parser::detail::parser::parse_codepoint_ref()
```

AST · строки 498–515

```
499 Объявляет — unsigned codepoint = parse_hex_quad();
500 Если (is_surrogate_low(codepoint))
501   Вызывает parse_error("invalid codepoint, stray low surrogate")
503 Если (is_surrogate_high(codepoint))
504   Вызывает expect(&Encoding::is_backslash, "invalid codepoint, stray high surrogate")
506   Вызывает expect(&Encoding::is_u, "expected codepoint reference after high surrogate")
508   Объявляет — int low = parse_hex_quad();
509   Если (!is_surrogate_low(low))
510     Вызывает parse_error("expected low surrogate after high surrogate")
512   Записывает в codepoint значение combine_surrogates(codepoint, low)
514 Вызывает feed(codepoint)
```

<a id="sym-1732630"></a>

## boost::property_tree::json_parser::detail::parser::feed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/parser.hpp, строка 517 · function

```
void boost::property_tree::json_parser::detail::parser::feed(unsigned codepoint)
```

AST · строки 517–521

```
518 Вызывает encoding.feed_codepoint(codepoint, boost::bind(&Callbacks::on_code_unit, boost::ref(callbacks), boost::placeholders::_1))
```

<a id="sym-1732631"></a>

## boost::property_tree::json_parser::detail::minirange::minirange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/read.hpp, строка 33 · function

```
boost::property_tree::json_parser::detail::minirange::minirange(Iterator first,Sentinel last)
```

AST · строки 33–33

```
33 Инициализирует — : first(first), last(last)
33 Пустое тело функции.
```

<a id="sym-1732632"></a>

## boost::property_tree::json_parser::detail::minirange::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/read.hpp, строка 34 · function

```
Iterator boost::property_tree::json_parser::detail::minirange::begin() const
```

AST · строки 34–34

```
34 Возвращает first
```

<a id="sym-1732633"></a>

## boost::property_tree::json_parser::detail::minirange::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/read.hpp, строка 35 · function

```
Sentinel boost::property_tree::json_parser::detail::minirange::end() const
```

AST · строки 35–35

```
35 Возвращает last
```

<a id="sym-1732634"></a>

## boost::property_tree::json_parser::detail::make_minirange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/read.hpp, строка 42 · function

```
minirange<Iterator,Sentinel> boost::property_tree::json_parser::detail::make_minirange(Iterator first,Sentinel last)
```

AST · строки 42–45

```
44 Возвращает minirange<Iterator, Sentinel>(first, last)
```

<a id="sym-1732635"></a>

## boost::property_tree::json_parser::detail::read_json_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/read.hpp, строка 49 · function

```
void boost::property_tree::json_parser::detail::read_json_internal(Iterator first,Sentinel last,Encoding & encoding,Callbacks & callbacks,const std::string & filename)
```

AST · строки 49–66

```
52 Вызывает BOOST_STATIC_ASSERT_MSG((boost::is_same< typename std::iterator_traits<Iterator>::value_type, typename Encoding::external_char>::value), "Encoding is not capable of using the iterator's value type.")
56 Вызывает BOOST_STATIC_ASSERT_MSG((boost::is_same< typename Callbacks::char_type, typename Encoding::internal_char>::value), "Encoding is not capable of producing the needed character type.")
61 Объявляет — detail::parser<Callbacks, Encoding, Iterator, Sentinel> parser(callbacks, encoding);
63 Вызывает parser.set_input(filename, make_minirange(first, last))
64 Вызывает parser.parse_value()
65 Вызывает parser.finish()
```

<a id="sym-1732636"></a>

## boost::property_tree::json_parser::detail::read_json_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/read.hpp, строка 73 · function

```
void boost::property_tree::json_parser::detail::read_json_internal(std::basic_istream<typename Ptree::key_type::value_type> & stream,Ptree & pt,const std::string & filename)
```

AST · строки 73–86

```
77 Операция — typedef typename Ptree::key_type::value_type char_type;
78 Операция — typedef standard_callbacks<Ptree> callbacks_type;
79 Операция — typedef detail::encoding<char_type> encoding_type;
80 Операция — typedef std::istreambuf_iterator<char_type> iterator;
81 Объявляет — callbacks_type callbacks;
82 Объявляет — encoding_type encoding;
83 Вызывает read_json_internal(iterator(stream), iterator(), encoding, callbacks, filename)
85 Вызывает pt.swap(callbacks.output())
```

<a id="sym-1732637"></a>

## boost::property_tree::json_parser::detail::constants::null_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 14 · prototype

```
const Ch * boost::property_tree::json_parser::detail::constants::null_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732638"></a>

## boost::property_tree::json_parser::detail::constants::null_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 15 · function

```
const char * boost::property_tree::json_parser::detail::constants::null_value()
```

AST · строки 15–15

```
15 Возвращает "null"
```

<a id="sym-1732639"></a>

## boost::property_tree::json_parser::detail::constants::null_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 16 · function

```
const wchar_t * boost::property_tree::json_parser::detail::constants::null_value()
```

AST · строки 16–16

```
16 Возвращает L"null"
```

<a id="sym-1732640"></a>

## boost::property_tree::json_parser::detail::constants::true_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 18 · prototype

```
const Ch * boost::property_tree::json_parser::detail::constants::true_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732641"></a>

## boost::property_tree::json_parser::detail::constants::true_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 19 · function

```
const char * boost::property_tree::json_parser::detail::constants::true_value()
```

AST · строки 19–19

```
19 Возвращает "true"
```

<a id="sym-1732642"></a>

## boost::property_tree::json_parser::detail::constants::true_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 20 · function

```
const wchar_t * boost::property_tree::json_parser::detail::constants::true_value()
```

AST · строки 20–20

```
20 Возвращает L"true"
```

<a id="sym-1732643"></a>

## boost::property_tree::json_parser::detail::constants::false_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 22 · prototype

```
const Ch * boost::property_tree::json_parser::detail::constants::false_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732644"></a>

## boost::property_tree::json_parser::detail::constants::false_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 23 · function

```
const char * boost::property_tree::json_parser::detail::constants::false_value()
```

AST · строки 23–23

```
23 Возвращает "false"
```

<a id="sym-1732645"></a>

## boost::property_tree::json_parser::detail::constants::false_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 24 · function

```
const wchar_t * boost::property_tree::json_parser::detail::constants::false_value()
```

AST · строки 24–24

```
24 Возвращает L"false"
```

<a id="sym-1732646"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 33 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_null()
```

AST · строки 33–35

```
34 Записывает в new_value() значение constants::null_value<char_type>()
```

<a id="sym-1732647"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_boolean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 37 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_boolean(bool b)
```

AST · строки 37–40

```
38 Записывает в new_value() значение b ? constants::true_value<char_type>() : constants::false_value<char_type>()
```

<a id="sym-1732648"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 43 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_number(Range code_units)
```

AST · строки 43–45

```
44 Вызывает new_value().assign(code_units.begin(), code_units.end())
```

<a id="sym-1732649"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_begin_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 46 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_begin_number()
```

Передаёт управление new_value без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–48

```
47 Вызывает new_value()
```

<a id="sym-1732650"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 49 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_digit(char_type d)
```

AST · строки 49–51

```
50 Обновляет current_value() операцией += с d
```

<a id="sym-1732651"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_end_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 52 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_end_number()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1732652"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_begin_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 54 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_begin_string()
```

Передаёт управление new_value без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает new_value()
```

<a id="sym-1732653"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_code_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 58 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_code_units(Range code_units)
```

AST · строки 58–60

```
59 Вызывает current_value().append(code_units.begin(), code_units.end())
```

<a id="sym-1732654"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_code_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 61 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_code_unit(char_type c)
```

AST · строки 61–63

```
62 Обновляет current_value() операцией += с c
```

<a id="sym-1732655"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_end_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 64 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_end_string()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1732656"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_begin_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 66 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_begin_array()
```

AST · строки 66–69

```
67 Вызывает new_tree()
68 Записывает в stack.back().k значение array
```

<a id="sym-1732657"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_end_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 70 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_end_array()
```

AST · строки 70–73

```
71 Если (stack.back().k == leaf)
71   Вызывает stack.pop_back()
72 Вызывает stack.pop_back()
```

<a id="sym-1732658"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_begin_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 75 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_begin_object()
```

AST · строки 75–78

```
76 Вызывает new_tree()
77 Записывает в stack.back().k значение object
```

<a id="sym-1732659"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::on_end_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 79 · function

```
void boost::property_tree::json_parser::detail::standard_callbacks::on_end_object()
```

AST · строки 79–82

```
80 Если (stack.back().k == leaf)
80   Вызывает stack.pop_back()
81 Вызывает stack.pop_back()
```

<a id="sym-1732660"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 84 · function

```
Ptree & boost::property_tree::json_parser::detail::standard_callbacks::output()
```

Границы Ctags · строки 84–84

```
84 Возвращает root
```

<a id="sym-1732661"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::is_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 87 · function

```
bool boost::property_tree::json_parser::detail::standard_callbacks::is_key() const
```

AST · строки 87–89

```
88 Возвращает stack.back().k == key
```

<a id="sym-1732662"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::current_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 90 · function

```
string & boost::property_tree::json_parser::detail::standard_callbacks::current_value()
```

Границы Ctags · строки 90–96

```
91 Объявляет — layer& l = stack.back();
92 Выбор ветви — switch (l.k)
93   Ветка key
93     Возвращает key_buffer
94   Ветка default
94     Возвращает l.t->data()
```

<a id="sym-1732663"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::new_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 105 · function

```
Ptree & boost::property_tree::json_parser::detail::standard_callbacks::new_tree()
```

Границы Ctags · строки 105–134

```
106 Если (stack.empty())
107   Объявляет — layer l = {leaf, &root};
108   Вызывает stack.push_back(l)
109   Возвращает root
111 Объявляет — layer& l = stack.back();
112 Выбор ветви — switch (l.k)
113   Ветка array
114     Вызывает l.t->push_back(std::make_pair(string(), Ptree()))
115     Объявляет — layer nl = {leaf, &l.t->back().second};
116     Вызывает stack.push_back(nl)
117     Возвращает *stack.back().t
119   Ветка object
120     Вызывает BOOST_ASSERT(false)
121   Ветка key
122     Вызывает l.t->push_back(std::make_pair(key_buffer, Ptree()))
123     Записывает в l.k значение object
124     Объявляет — layer nl = {leaf, &l.t->back().second};
125     Вызывает stack.push_back(nl)
126     Возвращает *stack.back().t
128   Ветка leaf
129     Вызывает stack.pop_back()
130     Возвращает new_tree()
132 Вызывает BOOST_ASSERT(false)
133 Вызывает BOOST_UNREACHABLE_RETURN(root)
```

<a id="sym-1732664"></a>

## boost::property_tree::json_parser::detail::standard_callbacks::new_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/standard_callbacks.hpp, строка 135 · function

```
string & boost::property_tree::json_parser::detail::standard_callbacks::new_value()
```

Границы Ctags · строки 135–149

```
136 Если (stack.empty())
136   Возвращает new_tree().data()
137 Объявляет — layer& l = stack.back();
138 Выбор ветви — switch (l.k)
139   Ветка leaf
140     Вызывает stack.pop_back()
141     Возвращает new_value()
142   Ветка object
143     Записывает в l.k значение key
144     Вызывает key_buffer.clear()
145     Возвращает key_buffer
146   Ветка default
147     Возвращает new_tree().data()
```

<a id="sym-1732665"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_nl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 17 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_nl(wchar_t c) const
```

AST · строки 17–17

```
17 Возвращает c == L'\n'
```

<a id="sym-1732666"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_ws

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 18 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_ws(wchar_t c) const
```

AST · строки 18–20

```
19 Возвращает c == L' ' || c == L'\t' || c == L'\n' || c == L'\r'
```

<a id="sym-1732667"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_minus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 22 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_minus(wchar_t c) const
```

AST · строки 22–22

```
22 Возвращает c == L'-'
```

<a id="sym-1732668"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_plusminus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 23 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_plusminus(wchar_t c) const
```

AST · строки 23–23

```
23 Возвращает c == L'+' || c == L'-'
```

<a id="sym-1732669"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 24 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_dot(wchar_t c) const
```

AST · строки 24–24

```
24 Возвращает c == L'.'
```

<a id="sym-1732670"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_eE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 25 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_eE(wchar_t c) const
```

AST · строки 25–25

```
25 Возвращает c == L'e' || c == L'E'
```

<a id="sym-1732671"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 26 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_0(wchar_t c) const
```

AST · строки 26–26

```
26 Возвращает c == L'0'
```

<a id="sym-1732672"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 27 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_digit(wchar_t c) const
```

AST · строки 27–27

```
27 Возвращает c >= L'0' && c <= L'9'
```

<a id="sym-1732673"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_digit0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 28 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_digit0(wchar_t c) const
```

AST · строки 28–28

```
28 Возвращает c >= L'1' && c <= L'9'
```

<a id="sym-1732674"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_quote

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 30 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_quote(wchar_t c) const
```

AST · строки 30–30

```
30 Возвращает c == L'"'
```

<a id="sym-1732675"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_backslash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 31 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_backslash(wchar_t c) const
```

AST · строки 31–31

```
31 Возвращает c == L'\\'
```

<a id="sym-1732676"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_slash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 32 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_slash(wchar_t c) const
```

AST · строки 32–32

```
32 Возвращает c == L'/'
```

<a id="sym-1732677"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_comma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 34 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_comma(wchar_t c) const
```

AST · строки 34–34

```
34 Возвращает c == L','
```

<a id="sym-1732678"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_open_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 35 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_open_bracket(wchar_t c) const
```

AST · строки 35–35

```
35 Возвращает c == L'['
```

<a id="sym-1732679"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_close_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 36 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_close_bracket(wchar_t c) const
```

AST · строки 36–36

```
36 Возвращает c == L']'
```

<a id="sym-1732680"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_colon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 37 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_colon(wchar_t c) const
```

AST · строки 37–37

```
37 Возвращает c == L':'
```

<a id="sym-1732681"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_open_brace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 38 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_open_brace(wchar_t c) const
```

AST · строки 38–38

```
38 Возвращает c == L'{'
```

<a id="sym-1732682"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_close_brace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 39 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_close_brace(wchar_t c) const
```

AST · строки 39–39

```
39 Возвращает c == L'}'
```

<a id="sym-1732683"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 41 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_a(wchar_t c) const
```

AST · строки 41–41

```
41 Возвращает c == L'a'
```

<a id="sym-1732684"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_b

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 42 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_b(wchar_t c) const
```

AST · строки 42–42

```
42 Возвращает c == L'b'
```

<a id="sym-1732685"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_e

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 43 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_e(wchar_t c) const
```

AST · строки 43–43

```
43 Возвращает c == L'e'
```

<a id="sym-1732686"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 44 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_f(wchar_t c) const
```

AST · строки 44–44

```
44 Возвращает c == L'f'
```

<a id="sym-1732687"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_l

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 45 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_l(wchar_t c) const
```

AST · строки 45–45

```
45 Возвращает c == L'l'
```

<a id="sym-1732688"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 46 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_n(wchar_t c) const
```

AST · строки 46–46

```
46 Возвращает c == L'n'
```

<a id="sym-1732689"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 47 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_r(wchar_t c) const
```

AST · строки 47–47

```
47 Возвращает c == L'r'
```

<a id="sym-1732690"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 48 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_s(wchar_t c) const
```

AST · строки 48–48

```
48 Возвращает c == L's'
```

<a id="sym-1732691"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 49 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_t(wchar_t c) const
```

AST · строки 49–49

```
49 Возвращает c == L't'
```

<a id="sym-1732692"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::is_u

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 50 · function

```
bool boost::property_tree::json_parser::detail::external_wide_encoding::is_u(wchar_t c) const
```

AST · строки 50–50

```
50 Возвращает c == L'u'
```

<a id="sym-1732693"></a>

## boost::property_tree::json_parser::detail::external_wide_encoding::decode_hexdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 52 · function

```
int boost::property_tree::json_parser::detail::external_wide_encoding::decode_hexdigit(wchar_t c)
```

AST · строки 52–57

```
53 Если (c >= L'0' && c <= L'9')
53   Возвращает c - L'0'
54 Если (c >= L'A' && c <= L'F')
54   Возвращает c - L'A' + 10
55 Если (c >= L'a' && c <= L'f')
55   Возвращает c - L'a' + 10
56 Возвращает -1
```

<a id="sym-1732694"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::to_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 70 · function

```
boost::iterator_range<Iterator> boost::property_tree::json_parser::detail::wide_wide_encoding::to_internal(Iterator first,Iterator last) const
```

Возвращает результат boost::make_iterator_range с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает boost::make_iterator_range(first, last)
```

<a id="sym-1732695"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::to_internal_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 74 · function

```
wchar_t boost::property_tree::json_parser::detail::wide_wide_encoding::to_internal_trivial(wchar_t c) const
```

AST · строки 74–77

```
75 Вызывает BOOST_ASSERT(!is_surrogate_high(c) && !is_surrogate_low(c))
76 Возвращает c
```

<a id="sym-1732696"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::skip_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 81 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::skip_codepoint(Iterator & cur,Sentinel end,EncodingErrorFn error_fn) const
```

AST · строки 81–84

```
83 Вызывает transcode_codepoint(cur, end, DoNothing(), error_fn)
```

<a id="sym-1732697"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::transcode_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 88 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::transcode_codepoint(Iterator & cur,Sentinel end,TranscodedFn transcoded_fn,EncodingErrorFn error_fn) const
```

AST · строки 88–92

```
90 Возвращает transcode_codepoint(cur, end, transcoded_fn, error_fn, test_utf16())
```

<a id="sym-1732698"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::feed_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 95 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::feed_codepoint(unsigned codepoint,TranscodedFn transcoded_fn) const
```

AST · строки 95–98

```
97 Вызывает feed_codepoint(codepoint, transcoded_fn, test_utf16())
```

<a id="sym-1732699"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::skip_introduction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 101 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::skip_introduction(Iterator & cur,Sentinel end) const
```

AST · строки 101–106

```
103 Если (cur != end && *cur == 0xfeff)
104   Операция — ++cur
```

<a id="sym-1732700"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::DoNothing::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 110 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::DoNothing::operator ()(wchar_t) const
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1732701"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::transcode_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 115 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::transcode_codepoint(Iterator & cur,Sentinel,TranscodedFn transcoded_fn,EncodingErrorFn error_fn,is_utf16<false>) const
```

AST · строки 115–125

```
119 Объявляет — wchar_t c = *cur;
120 Если (c < 0x20)
121   Вызывает error_fn()
123 Вызывает transcoded_fn(c)
124 Операция — ++cur
```

<a id="sym-1732702"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::transcode_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 128 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::transcode_codepoint(Iterator & cur,Sentinel end,TranscodedFn transcoded_fn,EncodingErrorFn error_fn,is_utf16<true>) const
```

AST · строки 128–152

```
132 Объявляет — wchar_t c = *cur;
133 Если (c < 0x20)
134   Вызывает error_fn()
136 Если (is_surrogate_low(c))
137   Вызывает error_fn()
139 Вызывает transcoded_fn(c)
140 Операция — ++cur
141 Если (is_surrogate_high(c))
142   Если (cur == end)
143     Вызывает error_fn()
145   Записывает в c значение *cur
146   Если (!is_surrogate_low(c))
147     Вызывает error_fn()
149   Вызывает transcoded_fn(c)
150   Операция — ++cur
```

<a id="sym-1732703"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::feed_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 155 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::feed_codepoint(unsigned codepoint,TranscodedFn transcoded_fn,is_utf16<false>) const
```

AST · строки 155–158

```
157 Вызывает transcoded_fn(static_cast<wchar_t>(codepoint))
```

<a id="sym-1732704"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::feed_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 160 · function

```
void boost::property_tree::json_parser::detail::wide_wide_encoding::feed_codepoint(unsigned codepoint,TranscodedFn transcoded_fn,is_utf16<true>) const
```

AST · строки 160–170

```
162 Если (codepoint < 0x10000)
163   Вызывает transcoded_fn(static_cast<wchar_t>(codepoint))
164 Иначе
165   Обновляет codepoint операцией -= с 0x10000
166   Вызывает transcoded_fn(static_cast<wchar_t>((codepoint >> 10) | 0xd800))
167   Вызывает transcoded_fn(static_cast<wchar_t>( (codepoint & 0x3ff) | 0xdc00))
```

<a id="sym-1732705"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::is_surrogate_high

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 172 · function

```
bool boost::property_tree::json_parser::detail::wide_wide_encoding::is_surrogate_high(unsigned codepoint)
```

AST · строки 172–174

```
173 Возвращает (codepoint & 0xfc00) == 0xd800
```

<a id="sym-1732706"></a>

## boost::property_tree::json_parser::detail::wide_wide_encoding::is_surrogate_low

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/wide_encoding.hpp, строка 175 · function

```
bool boost::property_tree::json_parser::detail::wide_wide_encoding::is_surrogate_low(unsigned codepoint)
```

AST · строки 175–177

```
176 Возвращает (codepoint & 0xfc00) == 0xdc00
```

<a id="sym-1732707"></a>

## boost::property_tree::json_parser::create_escapes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/write.hpp, строка 26 · function

```
std::basic_string<Ch> boost::property_tree::json_parser::create_escapes(const std::basic_string<Ch> & s)
```

AST · строки 26–66

```
28 Объявляет — std::basic_string<Ch> result;
29 Объявляет — typename std::basic_string<Ch>::const_iterator b = s.begin();
30 Объявляет — typename std::basic_string<Ch>::const_iterator e = s.end();
31 Цикл с условием — while (b != e)
33   Операция — typedef typename make_unsigned<Ch>::type UCh;
34   Объявляет — UCh c(*b);
38   Если (c == 0x20 || c == 0x21 || (c >= 0x23 && c <= 0x2E) || (c >= 0x30 && c <= 0x5B) || (c >= 0x5D && c <= 0xFF))
40     Обновляет result операцией += с *b
41   Иначе
41     Если (*b == Ch('\b'))
41       Операция — result += Ch('\\'), result += Ch('b')
42     Иначе
42       Если (*b == Ch('\f'))
42         Операция — result += Ch('\\'), result += Ch('f')
43       Иначе
43         Если (*b == Ch('\n'))
43           Операция — result += Ch('\\'), result += Ch('n')
44         Иначе
44           Если (*b == Ch('\r'))
44             Операция — result += Ch('\\'), result += Ch('r')
45           Иначе
45             Если (*b == Ch('\t'))
45               Операция — result += Ch('\\'), result += Ch('t')
46             Иначе
46               Если (*b == Ch('/'))
46                 Операция — result += Ch('\\'), result += Ch('/')
47               Иначе
47                 Если (*b == Ch('"'))
47                   Операция — result += Ch('\\'), result += Ch('"')
48                 Иначе
48                   Если (*b == Ch('\\'))
48                     Операция — result += Ch('\\'), result += Ch('\\')
49                   Иначе
51                     Объявляет — const char *hexdigits = "0123456789ABCDEF";
52                     Объявляет — unsigned long u = (std::min)(static_cast<unsigned long>( static_cast<UCh>(*b)), 0xFFFFul);
55                     Объявляет — unsigned long d1 = u / 4096;
55                     Обновляет u операцией -= с d1 * 4096
56                     Объявляет — unsigned long d2 = u / 256;
56                     Обновляет u операцией -= с d2 * 256
57                     Объявляет — unsigned long d3 = u / 16;
57                     Обновляет u операцией -= с d3 * 16
58                     Объявляет — unsigned long d4 = u;
59                     Обновляет result операцией += с Ch('\\')
59                     Обновляет result операцией += с Ch('u')
60                     Обновляет result операцией += с Ch(hexdigits[d1])
60                     Обновляет result операцией += с Ch(hexdigits[d2])
61                     Обновляет result операцией += с Ch(hexdigits[d3])
61                     Обновляет result операцией += с Ch(hexdigits[d4])
63   Операция — ++b
65 Возвращает result
```

<a id="sym-1732708"></a>

## boost::property_tree::json_parser::write_json_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/write.hpp, строка 69 · function

```
void boost::property_tree::json_parser::write_json_helper(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,int indent,bool pretty)
```

AST · строки 69–123

```
74 Операция — typedef typename Ptree::key_type::value_type Ch;
75 Операция — typedef typename std::basic_string<Ch> Str;
78 Если (indent > 0 && pt.empty())
81   Объявляет — Str data = create_escapes(pt.template get_value<Str>());
82   Операция — stream << Ch('"') << data << Ch('"')
85 Иначе
85   Если (indent > 0 && pt.count(Str()) == pt.size())
88     Операция — stream << Ch('[')
89     Если (pretty)
89       Операция — stream << Ch('\n')
90     Объявляет — typename Ptree::const_iterator it = pt.begin();
91     Цикл — for (; it != pt.end(); ++it)
93       Если (pretty)
93         Операция — stream << Str(4 * (indent + 1), Ch(' '))
94       Вызывает write_json_helper(stream, it->second, indent + 1, pretty)
95       Если (boost::next(it) != pt.end())
96         Операция — stream << Ch(',')
97       Если (pretty)
97         Операция — stream << Ch('\n')
99     Если (pretty)
99       Операция — stream << Str(4 * indent, Ch(' '))
100     Операция — stream << Ch(']')
103   Иначе
106     Операция — stream << Ch('{')
107     Если (pretty)
107       Операция — stream << Ch('\n')
108     Объявляет — typename Ptree::const_iterator it = pt.begin();
109     Цикл — for (; it != pt.end(); ++it)
111       Если (pretty)
111         Операция — stream << Str(4 * (indent + 1), Ch(' '))
112       Операция — stream << Ch('"') << create_escapes(it->first) << Ch('"') << Ch(':')
113       Если (pretty)
113         Операция — stream << Ch(' ')
114       Вызывает write_json_helper(stream, it->second, indent + 1, pretty)
115       Если (boost::next(it) != pt.end())
116         Операция — stream << Ch(',')
117       Если (pretty)
117         Операция — stream << Ch('\n')
119     Если (pretty)
119       Операция — stream << Str(4 * indent, Ch(' '))
120     Операция — stream << Ch('}')
```

<a id="sym-1732709"></a>

## boost::property_tree::json_parser::verify_json

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/write.hpp, строка 127 · function

```
bool boost::property_tree::json_parser::verify_json(const Ptree & pt,int depth)
```

AST · строки 127–150

```
130 Операция — typedef typename Ptree::key_type::value_type Ch;
131 Операция — typedef typename std::basic_string<Ch> Str;
134 Если (depth == 0 && !pt.template get_value<Str>().empty())
135   Возвращает false
138 Если (!pt.template get_value<Str>().empty() && !pt.empty())
139   Возвращает false
142 Объявляет — typename Ptree::const_iterator it = pt.begin();
143 Цикл — for (; it != pt.end(); ++it)
144   Если (!verify_json(it->second, depth + 1))
145     Возвращает false
148 Возвращает true
```

<a id="sym-1732710"></a>

## boost::property_tree::json_parser::write_json_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/detail/write.hpp, строка 154 · function

```
void boost::property_tree::json_parser::write_json_internal(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,const std::string & filename,bool pretty)
```

AST · строки 154–168

```
159 Если (!verify_json(pt, 0))
160   Вызывает BOOST_PROPERTY_TREE_THROW(json_parser_error("ptree contains data that cannot be represented in JSON format", filename, 0))
161 Вызывает write_json_helper(stream, pt, 0, pretty)
163 Если (pretty)
163   Операция — stream << std::endl
164 Иначе
164   Операция — stream << std::flush
166 Если (!stream.good())
167   Вызывает BOOST_PROPERTY_TREE_THROW(json_parser_error("write error", filename, 0))
```

<a id="sym-1732711"></a>

## boost::property_tree::json_parser::json_parser_error::json_parser_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/json_parser/error.hpp, строка 23 · function

```
boost::property_tree::json_parser::json_parser_error::json_parser_error(const std::string & message,const std::string & filename,unsigned long line)
```

AST · строки 23–28

```
25 Инициализирует — : file_parser_error(message, filename, line)
27 Пустое тело функции.
```

<a id="sym-1732712"></a>

## boost::property_tree::basic_ptree::basic_ptree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 88 · prototype

```
boost::property_tree::basic_ptree::basic_ptree()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732311)

Комментарий исходника

```
Creates a node with no children and default-constructed data.
```

<a id="sym-1732713"></a>

## boost::property_tree::basic_ptree::basic_ptree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 90 · prototype

```
boost::property_tree::basic_ptree::basic_ptree(const data_type & data)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732312)

Комментарий исходника

```
Creates a node with no children and a copy of the given data.
```

<a id="sym-1732714"></a>

## boost::property_tree::basic_ptree::basic_ptree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 91 · prototype

```
boost::property_tree::basic_ptree::basic_ptree(const self_type & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732715"></a>

## boost::property_tree::basic_ptree::~basic_ptree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 92 · prototype

```
boost::property_tree::basic_ptree::~basic_ptree()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732315)

<a id="sym-1732716"></a>

## boost::property_tree::basic_ptree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 94 · prototype

```
self_type & boost::property_tree::basic_ptree::operator =(const self_type & rhs)
```

Комментарий исходника

```
Basic guarantee only.
```

<a id="sym-1732717"></a>

## boost::property_tree::basic_ptree::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 99 · prototype

```
void boost::property_tree::basic_ptree::swap(self_type & rhs)
```

Комментарий исходника

```
Swap with other tree. Only constant-time and nothrow if the
data type's swap is.
```

<a id="sym-1732718"></a>

## boost::property_tree::basic_ptree::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 104 · prototype

```
size_type boost::property_tree::basic_ptree::size() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732317)

Комментарий исходника

```
The number of direct children of this node.
```

<a id="sym-1732719"></a>

## boost::property_tree::basic_ptree::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 105 · prototype

```
size_type boost::property_tree::basic_ptree::max_size() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732318)

<a id="sym-1732720"></a>

## boost::property_tree::basic_ptree::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 107 · prototype

```
bool boost::property_tree::basic_ptree::empty() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732319)

Комментарий исходника

```
Whether there are any direct children.
```

<a id="sym-1732721"></a>

## boost::property_tree::basic_ptree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 109 · prototype

```
iterator boost::property_tree::basic_ptree::begin()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732320)

<a id="sym-1732722"></a>

## boost::property_tree::basic_ptree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 110 · prototype

```
const_iterator boost::property_tree::basic_ptree::begin() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732321)

<a id="sym-1732723"></a>

## boost::property_tree::basic_ptree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 111 · prototype

```
iterator boost::property_tree::basic_ptree::end()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732322)

<a id="sym-1732724"></a>

## boost::property_tree::basic_ptree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 112 · prototype

```
const_iterator boost::property_tree::basic_ptree::end() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732323)

<a id="sym-1732725"></a>

## boost::property_tree::basic_ptree::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 113 · prototype

```
reverse_iterator boost::property_tree::basic_ptree::rbegin()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732324)

<a id="sym-1732726"></a>

## boost::property_tree::basic_ptree::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 114 · prototype

```
const_reverse_iterator boost::property_tree::basic_ptree::rbegin() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732325)

<a id="sym-1732727"></a>

## boost::property_tree::basic_ptree::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 115 · prototype

```
reverse_iterator boost::property_tree::basic_ptree::rend()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732326)

<a id="sym-1732728"></a>

## boost::property_tree::basic_ptree::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 116 · prototype

```
const_reverse_iterator boost::property_tree::basic_ptree::rend() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732327)

<a id="sym-1732729"></a>

## boost::property_tree::basic_ptree::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 118 · prototype

```
value_type & boost::property_tree::basic_ptree::front()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732328)

<a id="sym-1732730"></a>

## boost::property_tree::basic_ptree::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 119 · prototype

```
const value_type & boost::property_tree::basic_ptree::front() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732731"></a>

## boost::property_tree::basic_ptree::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 120 · prototype

```
value_type & boost::property_tree::basic_ptree::back()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732330)

<a id="sym-1732732"></a>

## boost::property_tree::basic_ptree::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 121 · prototype

```
const value_type & boost::property_tree::basic_ptree::back() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732733"></a>

## boost::property_tree::basic_ptree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 127 · prototype

```
iterator boost::property_tree::basic_ptree::insert(iterator where,const value_type & value)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732332)

Комментарий исходника

```
Insert a copy of the given tree with its key just before the given
position in this node. This operation invalidates no iterators.
@return An iterator to the newly created child.
```

<a id="sym-1732734"></a>

## boost::property_tree::basic_ptree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 134 · prototype

```
void boost::property_tree::basic_ptree::insert(iterator where,It first,It last)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732333)

Комментарий исходника

```
Range insert. Equivalent to:
@code
for(; first != last; ++first) insert(where, *first);
@endcode
```

<a id="sym-1732735"></a>

## boost::property_tree::basic_ptree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 141 · prototype

```
iterator boost::property_tree::basic_ptree::erase(iterator where)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732334)

Комментарий исходника

```
Erase the child pointed at by the iterator. This operation
invalidates the given iterator, as well as its equivalent
assoc_iterator.
@return A valid iterator pointing to the element after the erased.
```

<a id="sym-1732736"></a>

## boost::property_tree::basic_ptree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 148 · prototype

```
iterator boost::property_tree::basic_ptree::erase(iterator first,iterator last)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732335)

Комментарий исходника

```
Range erase. Equivalent to:
@code
while(first != last;) first = erase(first);
@endcode
```

<a id="sym-1732737"></a>

## boost::property_tree::basic_ptree::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 151 · prototype

```
iterator boost::property_tree::basic_ptree::push_front(const value_type & value)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732336)

Комментарий исходника

```
Equivalent to insert(begin(), value).
```

<a id="sym-1732738"></a>

## boost::property_tree::basic_ptree::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 154 · prototype

```
iterator boost::property_tree::basic_ptree::push_back(const value_type & value)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732337)

Комментарий исходника

```
Equivalent to insert(end(), value).
```

<a id="sym-1732739"></a>

## boost::property_tree::basic_ptree::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 157 · prototype

```
void boost::property_tree::basic_ptree::pop_front()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732338)

Комментарий исходника

```
Equivalent to erase(begin()).
```

<a id="sym-1732740"></a>

## boost::property_tree::basic_ptree::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 160 · prototype

```
void boost::property_tree::basic_ptree::pop_back()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732339)

Комментарий исходника

```
Equivalent to erase(boost::prior(end())).
```

<a id="sym-1732741"></a>

## boost::property_tree::basic_ptree::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 163 · prototype

```
void boost::property_tree::basic_ptree::reverse()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732340)

Комментарий исходника

```
Reverses the order of direct children in the property tree.
```

<a id="sym-1732742"></a>

## boost::property_tree::basic_ptree::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 168 · prototype

```
void boost::property_tree::basic_ptree::sort(Compare comp)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732345)

Комментарий исходника

```
Sorts the direct children of this node according to the predicate.
The predicate is passed the whole pair of key and child.
```

<a id="sym-1732743"></a>

## boost::property_tree::basic_ptree::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 171 · prototype

```
void boost::property_tree::basic_ptree::sort()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732344)

Комментарий исходника

```
Sorts the direct children of this node according to key order.
```

<a id="sym-1732744"></a>

## boost::property_tree::basic_ptree::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 179 · prototype

```
bool boost::property_tree::basic_ptree::operator ==(const self_type & rhs) const
```

Комментарий исходника

```
Two property trees are the same if they have the same data, the keys
and order of their children are the same, and the children compare
equal, recursively.
```

<a id="sym-1732745"></a>

## boost::property_tree::basic_ptree::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 180 · prototype

```
bool boost::property_tree::basic_ptree::operator !=(const self_type & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732746"></a>

## boost::property_tree::basic_ptree::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 185 · prototype

```
assoc_iterator boost::property_tree::basic_ptree::ordered_begin()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732348)

Комментарий исходника

```
Returns an iterator to the first child, in key order.
```

<a id="sym-1732747"></a>

## boost::property_tree::basic_ptree::ordered_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 187 · prototype

```
const_assoc_iterator boost::property_tree::basic_ptree::ordered_begin() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732349)

Комментарий исходника

```
Returns an iterator to the first child, in key order.
```

<a id="sym-1732748"></a>

## boost::property_tree::basic_ptree::not_found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 192 · prototype

```
assoc_iterator boost::property_tree::basic_ptree::not_found()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732350)

Комментарий исходника

```
Returns the not-found iterator. Equivalent to end() in a real
associative container.
```

<a id="sym-1732749"></a>

## boost::property_tree::basic_ptree::not_found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 196 · prototype

```
const_assoc_iterator boost::property_tree::basic_ptree::not_found() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732351)

Комментарий исходника

```
Returns the not-found iterator. Equivalent to end() in a real
associative container.
```

<a id="sym-1732750"></a>

## boost::property_tree::basic_ptree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 202 · prototype

```
assoc_iterator boost::property_tree::basic_ptree::find(const key_type & key)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732352)

Комментарий исходника

```
Find a child with the given key, or not_found() if there is none.
There is no guarantee about which child is returned if multiple have
the same key.
```

<a id="sym-1732751"></a>

## boost::property_tree::basic_ptree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 208 · prototype

```
const_assoc_iterator boost::property_tree::basic_ptree::find(const key_type & key) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732353)

Комментарий исходника

```
Find a child with the given key, or not_found() if there is none.
There is no guarantee about which child is returned if multiple have
the same key.
```

<a id="sym-1732752"></a>

## boost::property_tree::basic_ptree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 212 · prototype

```
std::pair<assoc_iterator,assoc_iterator> boost::property_tree::basic_ptree::equal_range(const key_type & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732753"></a>

## boost::property_tree::basic_ptree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 216 · prototype

```
std::pair<const_assoc_iterator,const_assoc_iterator> boost::property_tree::basic_ptree::equal_range(const key_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732754"></a>

## boost::property_tree::basic_ptree::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 219 · prototype

```
size_type boost::property_tree::basic_ptree::count(const key_type & key) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732356)

Комментарий исходника

```
Count the number of direct children with the given key.
```

<a id="sym-1732755"></a>

## boost::property_tree::basic_ptree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 223 · prototype

```
size_type boost::property_tree::basic_ptree::erase(const key_type & key)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732357)

Комментарий исходника

```
Erase all direct children with the given key and return the count.
```

<a id="sym-1732756"></a>

## boost::property_tree::basic_ptree::to_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 229 · prototype

```
iterator boost::property_tree::basic_ptree::to_iterator(assoc_iterator it)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732358)

Комментарий исходника

```
Get the iterator that points to the same element as the argument.
@note A valid assoc_iterator range (a, b) does not imply that
      (to_iterator(a), to_iterator(b)) is a valid range.
```

<a id="sym-1732757"></a>

## boost::property_tree::basic_ptree::to_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 235 · prototype

```
const_iterator boost::property_tree::basic_ptree::to_iterator(const_assoc_iterator it) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732359)

Комментарий исходника

```
Get the iterator that points to the same element as the argument.
@note A valid const_assoc_iterator range (a, b) does not imply that
      (to_iterator(a), to_iterator(b)) is a valid range.
```

<a id="sym-1732758"></a>

## boost::property_tree::basic_ptree::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 240 · prototype

```
data_type & boost::property_tree::basic_ptree::data()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732360)

Комментарий исходника

```
Reference to the actual data in this node.
```

<a id="sym-1732759"></a>

## boost::property_tree::basic_ptree::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 243 · prototype

```
const data_type & boost::property_tree::basic_ptree::data() const
```

Комментарий исходника

```
Reference to the actual data in this node.
```

<a id="sym-1732760"></a>

## boost::property_tree::basic_ptree::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 246 · prototype

```
void boost::property_tree::basic_ptree::clear()
```

[Разбор связанной реализации](symbols-1733.md#sym-1732362)

Комментарий исходника

```
Clear this tree completely, of both data and children.
```

<a id="sym-1732761"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 261 · prototype

```
self_type & boost::property_tree::basic_ptree::get_child(const path_type & path)
```

Комментарий исходника

```
Get the child at the given path, or throw @c ptree_bad_path.
@note Depending on the path, the result at each level may not be
      completely deterministic, i.e. if the same key appears multiple
      times, which child is chosen is not specified. This can lead
      to the path not being resolved even though there is a
      descendant with this path. Example:
@code
  a -> b -> c
    -> b
@endcode
      The path "a.b.c" will succeed if the resolution of "b" chooses
      the first such node, but fail if it chooses the second.
```

<a id="sym-1732762"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 264 · prototype

```
const self_type & boost::property_tree::basic_ptree::get_child(const path_type & path) const
```

Комментарий исходника

```
Get the child at the given path, or throw @c ptree_bad_path.
```

<a id="sym-1732763"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 267 · prototype

```
self_type & boost::property_tree::basic_ptree::get_child(const path_type & path,self_type & default_value)
```

Комментарий исходника

```
Get the child at the given path, or return @p default_value.
```

<a id="sym-1732764"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 270 · prototype

```
const self_type & boost::property_tree::basic_ptree::get_child(const path_type & path,const self_type & default_value) const
```

Комментарий исходника

```
Get the child at the given path, or return @p default_value.
```

<a id="sym-1732765"></a>

## boost::property_tree::basic_ptree::get_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 274 · prototype

```
void boost::property_tree::basic_ptree::get_child(const path_type & path,const self_type && default_value) const
```

Явное объявление · строки 274–274

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1732766"></a>

## boost::property_tree::basic_ptree::get_child_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 278 · prototype

```
optional<self_type &> boost::property_tree::basic_ptree::get_child_optional(const path_type & path)
```

Комментарий исходника

```
Get the child at the given path, or return boost::null.
```

<a id="sym-1732767"></a>

## boost::property_tree::basic_ptree::get_child_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 282 · prototype

```
optional<const self_type &> boost::property_tree::basic_ptree::get_child_optional(const path_type & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732768"></a>

## boost::property_tree::basic_ptree::put_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 292 · prototype

```
self_type & boost::property_tree::basic_ptree::put_child(const path_type & path,const self_type & value)
```

Комментарий исходника

```
Set the node at the given path to the given value. Create any
missing parents. If the node at the path already exists, replace it.
@return A reference to the inserted subtree.
@note Because of the way paths work, it is not generally guaranteed
      that a node newly created can be accessed using the same path.
@note If the path could refer to multiple nodes, it is unspecified
      which one gets replaced.
```

<a id="sym-1732769"></a>

## boost::property_tree::basic_ptree::add_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 302 · prototype

```
self_type & boost::property_tree::basic_ptree::add_child(const path_type & path,const self_type & value)
```

Комментарий исходника

```
Add the node at the given path. Create any missing parents. If there
already is a node at the path, add another one with the same key.
@param path Path to the child. The last fragment must not have an
            index.
@return A reference to the inserted subtree.
@note Because of the way paths work, it is not generally guaranteed
      that a node newly created can be accessed using the same path.
```

<a id="sym-1732770"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 310 · prototype

```
boost::enable_if<detail::is_translator<Translator>,Type>::type boost::property_tree::basic_ptree::get_value(Translator tr) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732371)

<a id="sym-1732771"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 317 · prototype

```
Type boost::property_tree::basic_ptree::get_value() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732372)

Комментарий исходника

```
Take the value of this node and attempt to translate it to a
@c Type object using the default translator.
@throw ptree_bad_data if the conversion fails.
```

<a id="sym-1732772"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 324 · prototype

```
Type boost::property_tree::basic_ptree::get_value(const Type & default_value,Translator tr) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732373)

Комментарий исходника

```
Take the value of this node and attempt to translate it to a
@c Type object using the supplied translator. Return @p default_value
if this fails.
```

<a id="sym-1732773"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 332 · prototype

```
boost::enable_if<detail::is_character<Ch>,std::basic_string<Ch>>::type boost::property_tree::basic_ptree::get_value(const Ch * default_value,Translator tr) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732374)

<a id="sym-1732774"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 340 · prototype

```
boost::disable_if<detail::is_translator<Type>,Type>::type boost::property_tree::basic_ptree::get_value(const Type & default_value) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732375)

<a id="sym-1732775"></a>

## boost::property_tree::basic_ptree::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 348 · prototype

```
boost::enable_if<detail::is_character<Ch>,std::basic_string<Ch>>::type boost::property_tree::basic_ptree::get_value(const Ch * default_value) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732376)

<a id="sym-1732776"></a>

## boost::property_tree::basic_ptree::get_value_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 355 · prototype

```
optional<Type> boost::property_tree::basic_ptree::get_value_optional(Translator tr) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732377)

Комментарий исходника

```
Take the value of this node and attempt to translate it to a
@c Type object using the supplied translator. Return boost::null if
this fails.
```

<a id="sym-1732777"></a>

## boost::property_tree::basic_ptree::get_value_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 362 · prototype

```
optional<Type> boost::property_tree::basic_ptree::get_value_optional() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732378)

Комментарий исходника

```
Take the value of this node and attempt to translate it to a
@c Type object using the default translator. Return boost::null if
this fails.
```

<a id="sym-1732778"></a>

## boost::property_tree::basic_ptree::put_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 369 · prototype

```
void boost::property_tree::basic_ptree::put_value(const Type & value,Translator tr)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732387)

Комментарий исходника

```
Replace the value at this node with the given value, translated
to the tree's data type using the supplied translator.
@throw ptree_bad_data if the conversion fails.
```

<a id="sym-1732779"></a>

## boost::property_tree::basic_ptree::put_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 376 · prototype

```
void boost::property_tree::basic_ptree::put_value(const Type & value)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732388)

Комментарий исходника

```
Replace the value at this node with the given value, translated
to the tree's data type using the default translator.
@throw ptree_bad_data if the conversion fails.
```

<a id="sym-1732780"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 381 · prototype

```
boost::enable_if<detail::is_translator<Translator>,Type>::type boost::property_tree::basic_ptree::get(const path_type & path,Translator tr) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732379)

<a id="sym-1732781"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 385 · prototype

```
Type boost::property_tree::basic_ptree::get(const path_type & path) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732380)

Комментарий исходника

```
Shorthand for get_child(path).get_value\<Type\>().
```

<a id="sym-1732782"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 393 · prototype

```
Type boost::property_tree::basic_ptree::get(const path_type & path,const Type & default_value,Translator tr) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732381)

Комментарий исходника

```
Shorthand for get_child(path, empty_ptree())
                   .get_value(default_value, tr).
That is, return the translated value if possible, and the default
value if the node doesn't exist or conversion fails.
```

<a id="sym-1732783"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 403 · prototype

```
boost::enable_if<detail::is_character<Ch>,std::basic_string<Ch>>::type boost::property_tree::basic_ptree::get(const path_type & path,const Ch * default_value,Translator tr) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732382)

<a id="sym-1732784"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 412 · prototype

```
boost::disable_if<detail::is_translator<Type>,Type>::type boost::property_tree::basic_ptree::get(const path_type & path,const Type & default_value) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732383)

<a id="sym-1732785"></a>

## boost::property_tree::basic_ptree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 420 · prototype

```
boost::enable_if<detail::is_character<Ch>,std::basic_string<Ch>>::type boost::property_tree::basic_ptree::get(const path_type & path,const Ch * default_value) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732384)

<a id="sym-1732786"></a>

## boost::property_tree::basic_ptree::get_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 431 · prototype

```
optional<Type> boost::property_tree::basic_ptree::get_optional(const path_type & path,Translator tr) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732385)

Комментарий исходника

```
Shorthand for:
@code
if(optional\<self_type&\> node = get_child_optional(path))
  return node->get_value_optional(tr);
return boost::null;
@endcode
That is, return the value if it exists and can be converted, or nil.
```

<a id="sym-1732787"></a>

## boost::property_tree::basic_ptree::get_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 442 · prototype

```
optional<Type> boost::property_tree::basic_ptree::get_optional(const path_type & path) const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732386)

Комментарий исходника

```
Shorthand for:
@code
if(optional\<const self_type&\> node = get_child_optional(path))
  return node->get_value_optional();
return boost::null;
@endcode
That is, return the value if it exists and can be converted, or nil.
```

<a id="sym-1732788"></a>

## boost::property_tree::basic_ptree::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 451 · prototype

```
self_type & boost::property_tree::basic_ptree::put(const path_type & path,const Type & value,Translator tr)
```

Комментарий исходника

```
Set the value of the node at the given path to the supplied value,
translated to the tree's data type. If the node doesn't exist, it is
created, including all its missing parents.
@return The node that had its value changed.
@throw ptree_bad_data if the conversion fails.
```

<a id="sym-1732789"></a>

## boost::property_tree::basic_ptree::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 460 · prototype

```
self_type & boost::property_tree::basic_ptree::put(const path_type & path,const Type & value)
```

Комментарий исходника

```
Set the value of the node at the given path to the supplied value,
translated to the tree's data type. If the node doesn't exist, it is
created, including all its missing parents.
@return The node that had its value changed.
@throw ptree_bad_data if the conversion fails.
```

<a id="sym-1732790"></a>

## boost::property_tree::basic_ptree::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 475 · prototype

```
self_type & boost::property_tree::basic_ptree::add(const path_type & path,const Type & value,Translator tr)
```

Комментарий исходника

```
If the node identified by the path does not exist, create it,
including all its missing parents.
If the node already exists, add a sibling with the same key.
Set the newly created node's value to the given paremeter,
translated with the supplied translator.
@param path Path to the child. The last fragment must not have an
            index.
@param value The value to add.
@param tr The translator to use.
@return The node that was added.
@throw ptree_bad_data if the conversion fails.
```

<a id="sym-1732791"></a>

## boost::property_tree::basic_ptree::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 491 · prototype

```
self_type & boost::property_tree::basic_ptree::add(const path_type & path,const Type & value)
```

Комментарий исходника

```
If the node identified by the path does not exist, create it,
including all its missing parents.
If the node already exists, add a sibling with the same key.
Set the newly created node's value to the given paremeter,
translated with the supplied translator.
@param path Path to the child. The last fragment must not have an
            index.
@param value The value to add.
@return The node that was added.
@throw ptree_bad_data if the conversion fails.
```

<a id="sym-1732792"></a>

## boost::property_tree::basic_ptree::walk_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 502 · prototype

```
self_type * boost::property_tree::basic_ptree::walk_path(path_type & p) const
```

Комментарий исходника

```
Getter tree-walk. Not const-safe! Gets the node the path refers to,
or null. Destroys p's value.
```

<a id="sym-1732793"></a>

## boost::property_tree::basic_ptree::force_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree.hpp, строка 507 · prototype

```
self_type & boost::property_tree::basic_ptree::force_path(path_type & p)
```

Комментарий исходника

```
Modifer tree-walk. Gets the parent of the node referred to by the
path, creating nodes as necessary. p is the path to the remaining
child.
```

<a id="sym-1732794"></a>

## boost::property_tree::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree_fwd.hpp, строка 132 · prototype

```
void boost::property_tree::swap(basic_ptree<K,D,C> & pt1,basic_ptree<K,D,C> & pt2)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732395)

Комментарий исходника

```
Swap two property tree instances.
```

<a id="sym-1732795"></a>

## boost::property_tree::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree_serialization.hpp, строка 43 · function

```
void boost::property_tree::save(Archive & ar,const basic_ptree<K,D,C> & t,const unsigned int)
```

AST · строки 43–50

```
47 Объявляет — using namespace boost::serialization;
48 Вызывает stl::save_collection<Archive, basic_ptree<K, D, C> >(ar, t)
49 Операция — ar << make_nvp("data", t.data())
```

<a id="sym-1732796"></a>

## boost::property_tree::detail::load_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree_serialization.hpp, строка 55 · function

```
void boost::property_tree::detail::load_children(Archive & ar,basic_ptree<K,D,C> & t)
```

AST · строки 55–83

```
58 Операция — namespace bsl = boost::serialization;
60 Операция — typedef basic_ptree<K, D, C> tree;
61 Операция — typedef typename tree::value_type value_type;
63 Объявляет — bsl::collection_size_type count;
64 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
65 Объявляет — bsl::item_version_type item_version(0);
66 Объявляет — const bsl::library_version_type library_version( ar.get_library_version() );
69 Если (bsl::library_version_type(3) < library_version)
70   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
75 Вызывает t.clear()
76 Цикл с условием — while(count-- > 0)
77   Объявляет — bsl::detail::stack_construct<Archive, value_type> u(ar, item_version);
79   Операция — ar >> bsl::make_nvp("item", u.reference())
80   Вызывает t.push_back(u.reference())
81   Вызывает ar.reset_object_address(& t.back() , & u.reference())
```

<a id="sym-1732797"></a>

## boost::property_tree::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree_serialization.hpp, строка 100 · function

```
void boost::property_tree::load(Archive & ar,basic_ptree<K,D,C> & t,const unsigned int)
```

AST · строки 100–108

```
104 Операция — namespace bsl = boost::serialization;
106 Вызывает detail::load_children(ar, t)
107 Операция — ar >> bsl::make_nvp("data", t.data())
```

<a id="sym-1732798"></a>

## boost::property_tree::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/ptree_serialization.hpp, строка 119 · function

```
void boost::property_tree::serialize(Archive & ar,basic_ptree<K,D,C> & t,const unsigned int file_version)
```

AST · строки 119–125

```
123 Объявляет — using namespace boost::serialization;
124 Вызывает split_free(ar, t, file_version)
```

<a id="sym-1732799"></a>

## boost::property_tree::customize_stream::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 32 · function

```
void boost::property_tree::customize_stream::insert(std::basic_ostream<Ch,Traits> & s,const E & e)
```

AST · строки 32–34

```
33 Операция — s << e
```

<a id="sym-1732800"></a>

## boost::property_tree::customize_stream::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 35 · function

```
void boost::property_tree::customize_stream::extract(std::basic_istream<Ch,Traits> & s,E & e)
```

AST · строки 35–40

```
36 Операция — s >> e
37 Если (!s.eof())
38   Операция — s >> std::ws
```

<a id="sym-1732801"></a>

## boost::property_tree::customize_stream::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 47 · function

```
void boost::property_tree::customize_stream::insert(std::basic_ostream<Ch,Traits> & s,Ch e)
```

AST · строки 47–49

```
48 Операция — s << e
```

<a id="sym-1732802"></a>

## boost::property_tree::customize_stream::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 50 · function

```
void boost::property_tree::customize_stream::extract(std::basic_istream<Ch,Traits> & s,Ch & e)
```

AST · строки 50–53

```
51 Вызывает s.unsetf(std::ios_base::skipws)
52 Операция — s >> e
```

<a id="sym-1732803"></a>

## boost::property_tree::customize_stream::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 96 · function

```
void boost::property_tree::customize_stream::insert(std::basic_ostream<Ch,Traits> & s,const F & e)
```

AST · строки 96–103

```
97 Ветка препроцессора — #ifndef BOOST_NO_CXX11_NUMERIC_LIMITS
98   Вызывает s.precision(std::numeric_limits<F>::max_digits10)
99   Ветка препроцессора — #else
100     Вызывает s.precision(std::numeric_limits<F>::digits10 + 2)
102 Операция — s << e
```

<a id="sym-1732804"></a>

## boost::property_tree::customize_stream::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 104 · function

```
void boost::property_tree::customize_stream::extract(std::basic_istream<Ch,Traits> & s,F & e)
```

AST · строки 104–109

```
105 Операция — s >> e
106 Если (!s.eof())
107   Операция — s >> std::ws
```

<a id="sym-1732805"></a>

## boost::property_tree::customize_stream::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 115 · function

```
void boost::property_tree::customize_stream::insert(std::basic_ostream<Ch,Traits> & s,bool e)
```

AST · строки 115–118

```
116 Вызывает s.setf(std::ios_base::boolalpha)
117 Операция — s << e
```

<a id="sym-1732806"></a>

## boost::property_tree::customize_stream::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 119 · function

```
void boost::property_tree::customize_stream::extract(std::basic_istream<Ch,Traits> & s,bool & e)
```

AST · строки 119–130

```
120 Операция — s >> e
121 Если (s.fail())
123   Вызывает s.clear()
124   Вызывает s.setf(std::ios_base::boolalpha)
125   Операция — s >> e
127 Если (!s.eof())
128   Операция — s >> std::ws
```

<a id="sym-1732807"></a>

## boost::property_tree::customize_stream::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 136 · function

```
void boost::property_tree::customize_stream::insert(std::basic_ostream<Ch,Traits> & s,signed char e)
```

AST · строки 136–138

```
137 Операция — s << (int)e
```

<a id="sym-1732808"></a>

## boost::property_tree::customize_stream::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 139 · function

```
void boost::property_tree::customize_stream::extract(std::basic_istream<Ch,Traits> & s,signed char & e)
```

AST · строки 139–155

```
140 Объявляет — int i;
141 Операция — s >> i
143 Если (i > (std::numeric_limits<signed char>::max)() || i < (std::numeric_limits<signed char>::min)())
146   Вызывает s.clear()
147   Записывает в e значение 0
148   Вызывает s.setstate(std::ios_base::badbit)
149   Завершает вызов без значения
151 Записывает в e значение (signed char)i
152 Если (!s.eof())
153   Операция — s >> std::ws
```

<a id="sym-1732809"></a>

## boost::property_tree::customize_stream::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 161 · function

```
void boost::property_tree::customize_stream::insert(std::basic_ostream<Ch,Traits> & s,unsigned char e)
```

AST · строки 161–163

```
162 Операция — s << (unsigned)e
```

<a id="sym-1732810"></a>

## boost::property_tree::customize_stream::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 164 · function

```
void boost::property_tree::customize_stream::extract(std::basic_istream<Ch,Traits> & s,unsigned char & e)
```

AST · строки 164–178

```
165 Объявляет — unsigned i;
166 Операция — s >> i
168 Если (i > (std::numeric_limits<unsigned char>::max)())
169   Вызывает s.clear()
170   Записывает в e значение 0
171   Вызывает s.setstate(std::ios_base::badbit)
172   Завершает вызов без значения
174 Записывает в e значение (unsigned char)i
175 Если (!s.eof())
176   Операция — s >> std::ws
```

<a id="sym-1732811"></a>

## boost::property_tree::stream_translator::stream_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 190 · function

```
boost::property_tree::stream_translator::stream_translator(std::locale loc=std::locale ())
```

AST · строки 190–192

```
191 Инициализирует — : m_loc(loc)
192 Пустое тело функции.
```

<a id="sym-1732812"></a>

## boost::property_tree::stream_translator::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 194 · function

```
boost::optional<E> boost::property_tree::stream_translator::get_value(const internal_type & v)
```

AST · строки 194–203

```
195 Объявляет — std::basic_istringstream<Ch, Traits, Alloc> iss(v);
196 Вызывает iss.imbue(m_loc)
197 Объявляет — E e;
198 Вызывает customized::extract(iss, e)
199 Если (iss.fail() || iss.bad() || iss.get() != Traits::eof())
200   Возвращает boost::optional<E>()
202 Возвращает e
```

<a id="sym-1732813"></a>

## boost::property_tree::stream_translator::put_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/stream_translator.hpp, строка 204 · function

```
boost::optional<internal_type> boost::property_tree::stream_translator::put_value(const E & v)
```

AST · строки 204–212

```
205 Объявляет — std::basic_ostringstream<Ch, Traits, Alloc> oss;
206 Вызывает oss.imbue(m_loc)
207 Вызывает customized::insert(oss, v)
208 Если (oss)
209   Возвращает oss.str()
211 Возвращает boost::optional<internal_type>()
```

<a id="sym-1732814"></a>

## boost::property_tree::detail::append_and_preserve_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 33 · function

```
void boost::property_tree::detail::append_and_preserve_iter(Sequence & s,const Sequence & r,Iterator &,std::forward_iterator_tag)
```

AST · строки 33–39

```
38 Вызывает s.insert(s.end(), r.begin(), r.end())
```

<a id="sym-1732815"></a>

## boost::property_tree::detail::append_and_preserve_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 41 · function

```
void boost::property_tree::detail::append_and_preserve_iter(Sequence & s,const Sequence & r,Iterator & it,std::random_access_iterator_tag)
```

AST · строки 41–50

```
46 Объявляет — typename std::iterator_traits<Iterator>::difference_type idx = it - s.begin();
48 Вызывает s.insert(s.end(), r.begin(), r.end())
49 Записывает в it значение s.begin() + idx
```

<a id="sym-1732816"></a>

## boost::property_tree::detail::dump_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 53 · function

```
std::string boost::property_tree::detail::dump_sequence(const Sequence &)
```

AST · строки 53–56

```
55 Возвращает "<undumpable sequence>"
```

<a id="sym-1732817"></a>

## boost::property_tree::detail::dump_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 57 · function

```
std::string boost::property_tree::detail::dump_sequence(const std::string & s)
```

AST · строки 57–60

```
59 Возвращает s
```

<a id="sym-1732818"></a>

## boost::property_tree::detail::dump_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 62 · function

```
std::string boost::property_tree::detail::dump_sequence(const std::wstring & s)
```

AST · строки 62–65

```
64 Возвращает narrow<std::string>(s.c_str())
```

<a id="sym-1732819"></a>

## boost::property_tree::string_path::string_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 91 · prototype

```
boost::property_tree::string_path::string_path(char_type separator=char_type ('.'))
```

[Разбор связанной реализации](symbols-1733.md#sym-1732832)

Комментарий исходника

```
Create an empty path.
```

<a id="sym-1732820"></a>

## boost::property_tree::string_path::string_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 98 · prototype

```
boost::property_tree::string_path::string_path(const String & value,char_type separator=char_type ('.'),Translator tr=Translator ())
```

[Разбор связанной реализации](symbols-1733.md#sym-1732833)

Комментарий исходника

```
Create a path by parsing the given string.
@param value A sequence, possibly with separators, that describes
the path, e.g. "one.two.three".
@param separator The separator used in parsing. Defaults to '.'.
@param tr The translator used by this path to convert the individual
parts to keys.
```

<a id="sym-1732821"></a>

## boost::property_tree::string_path::string_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 108 · prototype

```
boost::property_tree::string_path::string_path(const char_type * value,char_type separator=char_type ('.'),Translator tr=Translator ())
```

[Разбор связанной реализации](symbols-1733.md#sym-1732834)

Комментарий исходника

```
Create a path by parsing the given string.
@param value A zero-terminated array of values. Only use if zero-
termination makes sense for your type, and your
sequence supports construction from it. Intended for
string literals.
@param separator The separator used in parsing. Defaults to '.'.
@param tr The translator used by this path to convert the individual
parts to keys.
```

<a id="sym-1732822"></a>

## boost::property_tree::string_path::string_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 113 · prototype

```
boost::property_tree::string_path::string_path(const string_path & o)
```

[Разбор связанной реализации](symbols-1733.md#sym-1732835)

Комментарий исходника

```
Default copying doesn't do the right thing with the iterator
```

<a id="sym-1732823"></a>

## boost::property_tree::string_path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 114 · prototype

```
string_path & boost::property_tree::string_path::operator =(const string_path & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732824"></a>

## boost::property_tree::string_path::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 117 · prototype

```
key_type boost::property_tree::string_path::reduce()
```

Комментарий исходника

```
Take a single element off the path at the front and return it.
```

<a id="sym-1732825"></a>

## boost::property_tree::string_path::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 120 · prototype

```
bool boost::property_tree::string_path::empty() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732838)

Комментарий исходника

```
Test if the path is empty.
```

<a id="sym-1732826"></a>

## boost::property_tree::string_path::single

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 123 · prototype

```
bool boost::property_tree::string_path::single() const
```

[Разбор связанной реализации](symbols-1733.md#sym-1732839)

Комментарий исходника

```
Test if the path contains a single element, i.e. no separators.
```

<a id="sym-1732827"></a>

## boost::property_tree::string_path::separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 126 · function

```
char_type boost::property_tree::string_path::separator() const
```

AST · строки 126–126

```
126 Возвращает m_separator
```

<a id="sym-1732828"></a>

## boost::property_tree::string_path::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 128 · function

```
std::string boost::property_tree::string_path::dump() const
```

Возвращает результат detail::dump_sequence с аргументами m_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает detail::dump_sequence(m_value)
```

<a id="sym-1732829"></a>

## boost::property_tree::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 133 · function

```
string_path boost::property_tree::operator /(string_path p1,const string_path & p2)
```

AST · строки 133–137

```
135 Обновляет p1 операцией /= с p2
136 Возвращает p1
```

<a id="sym-1732830"></a>

## boost::property_tree::string_path::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 141 · function

```
string_path & boost::property_tree::string_path::operator /=(const string_path & o)
```

Границы Ctags с фрагментами · строки 141–159

```
145 Вызывает BOOST_ASSERT((m_separator == o.m_separator || o.empty() || o.single()) && "Incompatible paths.")
149 Если (!o.empty())
150   Объявляет — String sub;
151   Если (!this->empty())
152     Вызывает sub.push_back(m_separator)
154   Вызывает sub.insert(sub.end(), o.cstart(), o.m_value.end())
155   Фрагмент с неоднозначным синтаксисом — detail::append_and_preserve_iter(m_value, sub, m_start, typename std::iterator_traits<s_iter>::iterator_category())
156   Операция — ;
158 Возвращает *this
```

<a id="sym-1732831"></a>

## boost::property_tree::string_path::cstart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 168 · function

```
s_c_iter boost::property_tree::string_path::cstart() const
```

AST · строки 168–168

```
168 Возвращает m_start
```

<a id="sym-1732832"></a>

## boost::property_tree::string_path::string_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 172 · function

```
boost::property_tree::string_path::string_path(char_type separator)
```

AST · строки 172–174

```
173 Инициализирует — : m_separator(separator), m_start(m_value.begin())
174 Пустое тело функции.
```

<a id="sym-1732833"></a>

## boost::property_tree::string_path::string_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 177 · function

```
boost::property_tree::string_path::string_path(const String & value,char_type separator,Translator tr)
```

AST · строки 177–182

```
180 Инициализирует — : m_value(value), m_separator(separator), m_tr(tr), m_start(m_value.begin())
182 Пустое тело функции.
```

<a id="sym-1732834"></a>

## boost::property_tree::string_path::string_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 185 · function

```
boost::property_tree::string_path::string_path(const char_type * value,char_type separator,Translator tr)
```

AST · строки 185–190

```
188 Инициализирует — : m_value(value), m_separator(separator), m_tr(tr), m_start(m_value.begin())
190 Пустое тело функции.
```

<a id="sym-1732835"></a>

## boost::property_tree::string_path::string_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 193 · function

```
boost::property_tree::string_path::string_path(const string_path & o)
```

AST · строки 193–198

```
194 Инициализирует — : m_value(o.m_value), m_separator(o.m_separator), m_tr(o.m_tr), m_start(m_value.begin())
197 Вызывает std::advance(m_start, std::distance(o.m_value.begin(), o.cstart()))
```

<a id="sym-1732836"></a>

## boost::property_tree::string_path::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 202 · function

```
string_path<String,Translator> & boost::property_tree::string_path::operator =(const string_path & o)
```

AST · строки 202–210

```
204 Записывает в m_value значение o.m_value
205 Записывает в m_separator значение o.m_separator
206 Записывает в m_tr значение o.m_tr
207 Записывает в m_start значение m_value.begin()
208 Вызывает std::advance(m_start, std::distance(o.m_value.begin(), o.cstart()))
209 Возвращает *this
```

<a id="sym-1732837"></a>

## boost::property_tree::string_path::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 213 · function

```
Translator::external_type boost::property_tree::string_path::reduce()
```

AST · строки 213–229

```
215 Вызывает BOOST_ASSERT(!empty() && "Reducing empty path")
217 Объявляет — s_iter next_sep = std::find(m_start, m_value.end(), m_separator);
218 Объявляет — String part(m_start, next_sep);
219 Записывает в m_start значение next_sep
220 Если (!empty())
222   Операция — ++m_start
225 Если (optional<key_type> key = m_tr.get_value(part))
226   Возвращает *key
228 Вызывает BOOST_PROPERTY_TREE_THROW(ptree_bad_path("Path syntax error", *this))
```

<a id="sym-1732838"></a>

## boost::property_tree::string_path::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 232 · function

```
bool boost::property_tree::string_path::empty() const
```

AST · строки 232–235

```
234 Возвращает m_start == m_value.end()
```

<a id="sym-1732839"></a>

## boost::property_tree::string_path::single

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/string_path.hpp, строка 238 · function

```
bool boost::property_tree::string_path::single() const
```

AST · строки 238–243

```
240 Возвращает std::find(static_cast<s_c_iter>(m_start), m_value.end(), m_separator) == m_value.end()
```

<a id="sym-1732840"></a>

## boost::property_tree::xml_parser::read_xml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/xml_parser.hpp, строка 46 · function

```
void boost::property_tree::xml_parser::read_xml(std::basic_istream<typename Ptree::key_type::value_type> & stream,Ptree & pt,int flags=0)
```

AST · строки 46–53

```
52 Вызывает read_xml_internal(stream, pt, flags, std::string())
```

<a id="sym-1732841"></a>

## boost::property_tree::xml_parser::read_xml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/xml_parser.hpp, строка 73 · function

```
void boost::property_tree::xml_parser::read_xml(const std::string & filename,Ptree & pt,int flags=0,const std::locale & loc=std::locale ())
```

AST · строки 73–86

```
78 Вызывает BOOST_ASSERT(validate_flags(flags))
79 Объявляет — std::basic_ifstream<typename Ptree::key_type::value_type> stream(filename.c_str());
81 Если (!stream)
82   Вызывает BOOST_PROPERTY_TREE_THROW(xml_parser_error( "cannot open file", filename, 0))
84 Вызывает stream.imbue(loc)
85 Вызывает read_xml_internal(stream, pt, flags, filename)
```

<a id="sym-1732842"></a>

## boost::property_tree::xml_parser::write_xml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/xml_parser.hpp, строка 100 · function

```
void boost::property_tree::xml_parser::write_xml(std::basic_ostream<typename Ptree::key_type::value_type> & stream,const Ptree & pt,const xml_writer_settings<typename Ptree::key_type> & settings=xml_writer_settings<typename Ptree::key_type> ())
```

AST · строки 100–110

```
109 Вызывает write_xml_internal(stream, pt, std::string(), settings)
```

<a id="sym-1732843"></a>

## boost::property_tree::xml_parser::write_xml

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_tree/xml_parser.hpp, строка 124 · function

```
void boost::property_tree::xml_parser::write_xml(const std::string & filename,const Ptree & pt,const std::locale & loc=std::locale (),const xml_writer_settings<typename Ptree::key_type> & settings=xml_writer_settings<typename Ptree::key_type> ())
```

AST · строки 124–138

```
131 Объявляет — std::basic_ofstream<typename Ptree::key_type::value_type> stream(filename.c_str());
133 Если (!stream)
134   Вызывает BOOST_PROPERTY_TREE_THROW(xml_parser_error( "cannot open file", filename, 0))
136 Вызывает stream.imbue(loc)
137 Вызывает write_xml_internal(stream, pt, filename, settings)
```

<a id="sym-1732844"></a>

## boost::proto::detail::callable_context_wrapper::callable_context_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/callable.hpp, строка 42 · prototype

```
boost::proto::detail::callable_context_wrapper::callable_context_wrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732845"></a>

## boost::proto::detail::callable_context_wrapper::operator fun_type*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/callable.hpp, строка 44 · prototype

```
boost::proto::detail::callable_context_wrapper::operator fun_type*() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732846"></a>

## boost::proto::detail::check_is_expr_handled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/callable.hpp, строка 50 · prototype

```
yes_type boost::proto::detail::check_is_expr_handled(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732847"></a>

## boost::proto::detail::check_is_expr_handled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/callable.hpp, строка 52 · prototype

```
no_type boost::proto::detail::check_is_expr_handled(private_type_ const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732848"></a>

## boost::proto::context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/callable.hpp, строка 124 · function

```
result_type boost::proto::context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 124–127

```
126 Возвращает context(typename Expr::proto_tag(), proto::value(expr))
```

<a id="sym-1732849"></a>

## boost::proto::context::default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 57 · function

```
result_type boost::proto::context::default_eval::operator ()(Expr & expr,Context &) const
```

Возвращает результат proto::value с аргументами expr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает proto::value(expr)
```

<a id="sym-1732850"></a>

## boost::proto::context::memfun_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 176 · function

```
result_type boost::proto::context::memfun_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 176–182

```
178 Возвращает detail::mem_ptr_fun<r0, r1>()( proto::eval(proto::child_c<0>(expr), ctx) , proto::eval(proto::child_c<1>(expr), ctx) )
```

<a id="sym-1732851"></a>

## boost::proto::context::memfun_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 196 · function

```
result_type const boost::proto::context::memfun_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 196–202

```
198 Возвращает detail::memfun<r0, r1>( proto::eval(proto::child_c<0>(expr), ctx) , proto::eval(proto::child_c<1>(expr), ctx) )
```

<a id="sym-1732852"></a>

## boost::proto::context::default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 219 · function

```
boost::proto::context::default_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 219–222

```
221 Возвращает proto::eval(proto::child_c<0>(expr), ctx) ++
```

<a id="sym-1732853"></a>

## boost::proto::context::default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 234 · function

```
boost::proto::context::default_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 234–237

```
236 Возвращает proto::eval(proto::child_c<0>(expr), ctx) --
```

<a id="sym-1732854"></a>

## boost::proto::context::default_eval::BOOST_PROTO_DECLTYPE_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 250 · function

```
boost::proto::context::default_eval::BOOST_PROTO_DECLTYPE_(proto::detail::make_subscriptable<r0> ()[proto::detail::make<r1> ()],result_type)
```

Границы Ctags · строки 250–254

```
253 Возвращает proto::eval(proto::child_c<0>(expr), ctx)[proto::eval(proto::child_c<1>(expr), ctx)]
```

<a id="sym-1732855"></a>

## boost::proto::context::default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 275 · function

```
boost::proto::context::default_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 275–280

```
277 Возвращает proto::eval(proto::child_c<0>(expr), ctx) ? proto::eval(proto::child_c<1>(expr), ctx) : proto::eval(proto::child_c<2>(expr), ctx)
```

<a id="sym-1732856"></a>

## boost::proto::context::default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 294 · function

```
result_type boost::proto::context::default_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 294–297

```
296 Возвращает proto::eval(proto::child_c<0>(expr), ctx), proto::eval(proto::child_c<1>(expr), ctx)
```

<a id="sym-1732857"></a>

## boost::proto::context::default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 327 · function

```
result_type boost::proto::context::default_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 327–330

```
329 Возвращает BOOST_PROTO_DEFAULT_EVAL(~, 0, expr)()
```

<a id="sym-1732858"></a>

## boost::proto::context::default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 348 · function

```
result_type boost::proto::context::default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 348–356

```
350 Возвращает this->invoke( expr , context , is_member_function_pointer<function_type>() , is_member_object_pointer<function_type>() )
```

<a id="sym-1732859"></a>

## boost::proto::context::default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 359 · function

```
result_type boost::proto::context::default_eval::invoke(Expr & expr,Context & context,mpl::false_,mpl::false_) const
```

AST с фрагментами · строки 359–362

```
361 Возвращает BOOST_PROTO_DEFAULT_EVAL(~, 0, expr)(BOOST_PROTO_DEFAULT_EVAL(~, 1, expr))
```

<a id="sym-1732860"></a>

## boost::proto::context::default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 364 · function

```
result_type boost::proto::context::default_eval::invoke(Expr & expr,Context & context,mpl::true_,mpl::false_) const
```

AST с фрагментами · строки 364–372

```
366 Вызывает BOOST_PROTO_USE_GET_POINTER()
367 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
368 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (BOOST_PROTO_DEFAULT_EVAL(~, 1, expr))) ->* BOOST_PROTO_DEFAULT_EVAL(~, 0, expr) )()
```

<a id="sym-1732861"></a>

## boost::proto::context::default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/default.hpp, строка 374 · function

```
result_type boost::proto::context::default_eval::invoke(Expr & expr,Context & context,mpl::false_,mpl::true_) const
```

AST с фрагментами · строки 374–382

```
376 Вызывает BOOST_PROTO_USE_GET_POINTER()
377 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
378 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (BOOST_PROTO_DEFAULT_EVAL(~, 1, expr))) ->* BOOST_PROTO_DEFAULT_EVAL(~, 0, expr) )
```

<a id="sym-1732862"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/callable_eval.hpp, строка 101 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 101–107

```
103 Возвращает context( typename Expr::proto_tag() BOOST_PP_ENUM_TRAILING(N, BOOST_PROTO_CHILD_N, expr) )
```

<a id="sym-1732863"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/default_eval.hpp, строка 56 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 56–59

```
58 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732864"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/default_eval.hpp, строка 62 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST с фрагментами · строки 62–67

```
64 Возвращает BOOST_PROTO_DEFAULT_EVAL(~, 0, expr)( BOOST_PP_ENUM_SHIFTED(N, BOOST_PROTO_DEFAULT_EVAL, expr) )
```

<a id="sym-1732865"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/default_eval.hpp, строка 69 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 69–77

```
71 Вызывает BOOST_PROTO_USE_GET_POINTER()
72 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
73 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (BOOST_PROTO_DEFAULT_EVAL(~, 1, expr))) ->* BOOST_PROTO_DEFAULT_EVAL(~, 0, expr) )(BOOST_PP_ENUM(BOOST_PP_SUB(N, 2), BOOST_PROTO_DEFAULT_EVAL_SHIFTED, expr))
```

<a id="sym-1732866"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/null_eval.hpp, строка 46 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

Текст тела в диапазоне Ctags · строки 46–49

```
48 Строка реализации — BOOST_PP_REPEAT(N, BOOST_PROTO_EVAL_N, ~)
```

<a id="sym-1732867"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 58 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 58–64

```
60 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) )
```

<a id="sym-1732868"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 117 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 117–123

```
119 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) )
```

<a id="sym-1732869"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 176 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 176–182

```
178 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) , proto::child_c< 2>( expr) )
```

<a id="sym-1732870"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 235 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 235–241

```
237 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) , proto::child_c< 2>( expr) , proto::child_c< 3>( expr) )
```

<a id="sym-1732871"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 294 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 294–300

```
296 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) , proto::child_c< 2>( expr) , proto::child_c< 3>( expr) , proto::child_c< 4>( expr) )
```

<a id="sym-1732872"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 353 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 353–359

```
355 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) , proto::child_c< 2>( expr) , proto::child_c< 3>( expr) , proto::child_c< 4>( expr) , proto::child_c< 5>( expr) )
```

<a id="sym-1732873"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 412 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 412–418

```
414 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) , proto::child_c< 2>( expr) , proto::child_c< 3>( expr) , proto::child_c< 4>( expr) , proto::child_c< 5>( expr) , proto::child_c< 6>( expr) )
```

<a id="sym-1732874"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 471 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 471–477

```
473 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) , proto::child_c< 2>( expr) , proto::child_c< 3>( expr) , proto::child_c< 4>( expr) , proto::child_c< 5>( expr) , proto::child_c< 6>( expr) , proto::child_c< 7>( expr) )
```

<a id="sym-1732875"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 530 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 530–536

```
532 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) , proto::child_c< 2>( expr) , proto::child_c< 3>( expr) , proto::child_c< 4>( expr) , proto::child_c< 5>( expr) , proto::child_c< 6>( expr) , proto::child_c< 7>( expr) , proto::child_c< 8>( expr) )
```

<a id="sym-1732876"></a>

## context::callable_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/callable_eval.hpp, строка 589 · function

```
result_type context::callable_eval::operator ()(Expr & expr,Context & context) const
```

AST с фрагментами · строки 589–595

```
591 Возвращает context( typename Expr::proto_tag() , proto::child_c< 0>( expr) , proto::child_c< 1>( expr) , proto::child_c< 2>( expr) , proto::child_c< 3>( expr) , proto::child_c< 4>( expr) , proto::child_c< 5>( expr) , proto::child_c< 6>( expr) , proto::child_c< 7>( expr) , proto::child_c< 8>( expr) , proto::child_c< 9>( expr) )
```

<a id="sym-1732877"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 21 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 21–24

```
23 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732878"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 26 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST · строки 26–31

```
28 Возвращает proto::eval(proto::child_c< 0>( expr), context)( proto::eval(proto::child_c< 1>( expr), context) , proto::eval(proto::child_c< 2>( expr), context) )
```

<a id="sym-1732879"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 32 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 32–40

```
34 Вызывает BOOST_PROTO_USE_GET_POINTER()
35 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
36 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (proto::eval(proto::child_c< 1>( expr), context))) ->* proto::eval(proto::child_c< 0>( expr), context) )(proto::eval(proto::child_c< 2>( expr), context))
```

<a id="sym-1732880"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 55 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 55–58

```
57 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732881"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 60 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST · строки 60–65

```
62 Возвращает proto::eval(proto::child_c< 0>( expr), context)( proto::eval(proto::child_c< 1>( expr), context) , proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) )
```

<a id="sym-1732882"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 66 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 66–74

```
68 Вызывает BOOST_PROTO_USE_GET_POINTER()
69 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
70 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (proto::eval(proto::child_c< 1>( expr), context))) ->* proto::eval(proto::child_c< 0>( expr), context) )(proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context))
```

<a id="sym-1732883"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 89 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 89–92

```
91 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732884"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 94 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST · строки 94–99

```
96 Возвращает proto::eval(proto::child_c< 0>( expr), context)( proto::eval(proto::child_c< 1>( expr), context) , proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) )
```

<a id="sym-1732885"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 100 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 100–108

```
102 Вызывает BOOST_PROTO_USE_GET_POINTER()
103 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
104 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (proto::eval(proto::child_c< 1>( expr), context))) ->* proto::eval(proto::child_c< 0>( expr), context) )(proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context))
```

<a id="sym-1732886"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 123 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 123–126

```
125 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732887"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 128 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST · строки 128–133

```
130 Возвращает proto::eval(proto::child_c< 0>( expr), context)( proto::eval(proto::child_c< 1>( expr), context) , proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) )
```

<a id="sym-1732888"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 134 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 134–142

```
136 Вызывает BOOST_PROTO_USE_GET_POINTER()
137 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
138 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (proto::eval(proto::child_c< 1>( expr), context))) ->* proto::eval(proto::child_c< 0>( expr), context) )(proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context))
```

<a id="sym-1732889"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 157 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 157–160

```
159 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732890"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 162 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST · строки 162–167

```
164 Возвращает proto::eval(proto::child_c< 0>( expr), context)( proto::eval(proto::child_c< 1>( expr), context) , proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) , proto::eval(proto::child_c< 6>( expr), context) )
```

<a id="sym-1732891"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 168 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 168–176

```
170 Вызывает BOOST_PROTO_USE_GET_POINTER()
171 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
172 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (proto::eval(proto::child_c< 1>( expr), context))) ->* proto::eval(proto::child_c< 0>( expr), context) )(proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) , proto::eval(proto::child_c< 6>( expr), context))
```

<a id="sym-1732892"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 191 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 191–194

```
193 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732893"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 196 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST · строки 196–201

```
198 Возвращает proto::eval(proto::child_c< 0>( expr), context)( proto::eval(proto::child_c< 1>( expr), context) , proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) , proto::eval(proto::child_c< 6>( expr), context) , proto::eval(proto::child_c< 7>( expr), context) )
```

<a id="sym-1732894"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 202 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 202–210

```
204 Вызывает BOOST_PROTO_USE_GET_POINTER()
205 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
206 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (proto::eval(proto::child_c< 1>( expr), context))) ->* proto::eval(proto::child_c< 0>( expr), context) )(proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) , proto::eval(proto::child_c< 6>( expr), context) , proto::eval(proto::child_c< 7>( expr), context))
```

<a id="sym-1732895"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 225 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 225–228

```
227 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732896"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 230 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST · строки 230–235

```
232 Возвращает proto::eval(proto::child_c< 0>( expr), context)( proto::eval(proto::child_c< 1>( expr), context) , proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) , proto::eval(proto::child_c< 6>( expr), context) , proto::eval(proto::child_c< 7>( expr), context) , proto::eval(proto::child_c< 8>( expr), context) )
```

<a id="sym-1732897"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 236 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 236–244

```
238 Вызывает BOOST_PROTO_USE_GET_POINTER()
239 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
240 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (proto::eval(proto::child_c< 1>( expr), context))) ->* proto::eval(proto::child_c< 0>( expr), context) )(proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) , proto::eval(proto::child_c< 6>( expr), context) , proto::eval(proto::child_c< 7>( expr), context) , proto::eval(proto::child_c< 8>( expr), context))
```

<a id="sym-1732898"></a>

## default_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 259 · function

```
result_type default_eval::operator ()(Expr & expr,Context & context) const
```

AST · строки 259–262

```
261 Возвращает this->invoke(expr, context, is_member_function_pointer<function_type>())
```

<a id="sym-1732899"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 264 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::false_) const
```

AST · строки 264–269

```
266 Возвращает proto::eval(proto::child_c< 0>( expr), context)( proto::eval(proto::child_c< 1>( expr), context) , proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) , proto::eval(proto::child_c< 6>( expr), context) , proto::eval(proto::child_c< 7>( expr), context) , proto::eval(proto::child_c< 8>( expr), context) , proto::eval(proto::child_c< 9>( expr), context) )
```

<a id="sym-1732900"></a>

## default_eval::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/default_eval.hpp, строка 270 · function

```
result_type default_eval::invoke(Expr & expr,Context & context,mpl::true_) const
```

AST с фрагментами · строки 270–278

```
272 Вызывает BOOST_PROTO_USE_GET_POINTER()
273 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
274 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (proto::eval(proto::child_c< 1>( expr), context))) ->* proto::eval(proto::child_c< 0>( expr), context) )(proto::eval(proto::child_c< 2>( expr), context) , proto::eval(proto::child_c< 3>( expr), context) , proto::eval(proto::child_c< 4>( expr), context) , proto::eval(proto::child_c< 5>( expr), context) , proto::eval(proto::child_c< 6>( expr), context) , proto::eval(proto::child_c< 7>( expr), context) , proto::eval(proto::child_c< 8>( expr), context) , proto::eval(proto::child_c< 9>( expr), context))
```

<a id="sym-1732901"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 12 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 12–15

```
14 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
```

<a id="sym-1732902"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 21 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 21–24

```
23 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
23 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
```

<a id="sym-1732903"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 30 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 30–33

```
32 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
32 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
32 Вызывает proto::eval(proto::child_c< 2>(expr), ctx)
```

<a id="sym-1732904"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 39 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 39–42

```
41 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
41 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
41 Вызывает proto::eval(proto::child_c< 2>(expr), ctx)
41 Вызывает proto::eval(proto::child_c< 3>(expr), ctx)
```

<a id="sym-1732905"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 48 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 48–51

```
50 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
50 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
50 Вызывает proto::eval(proto::child_c< 2>(expr), ctx)
50 Вызывает proto::eval(proto::child_c< 3>(expr), ctx)
50 Вызывает proto::eval(proto::child_c< 4>(expr), ctx)
```

<a id="sym-1732906"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 57 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 57–60

```
59 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
59 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
59 Вызывает proto::eval(proto::child_c< 2>(expr), ctx)
59 Вызывает proto::eval(proto::child_c< 3>(expr), ctx)
59 Вызывает proto::eval(proto::child_c< 4>(expr), ctx)
59 Вызывает proto::eval(proto::child_c< 5>(expr), ctx)
```

<a id="sym-1732907"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 66 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 66–69

```
68 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
68 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
68 Вызывает proto::eval(proto::child_c< 2>(expr), ctx)
68 Вызывает proto::eval(proto::child_c< 3>(expr), ctx)
68 Вызывает proto::eval(proto::child_c< 4>(expr), ctx)
68 Вызывает proto::eval(proto::child_c< 5>(expr), ctx)
68 Вызывает proto::eval(proto::child_c< 6>(expr), ctx)
```

<a id="sym-1732908"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 75 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 75–78

```
77 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
77 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
77 Вызывает proto::eval(proto::child_c< 2>(expr), ctx)
77 Вызывает proto::eval(proto::child_c< 3>(expr), ctx)
77 Вызывает proto::eval(proto::child_c< 4>(expr), ctx)
77 Вызывает proto::eval(proto::child_c< 5>(expr), ctx)
77 Вызывает proto::eval(proto::child_c< 6>(expr), ctx)
77 Вызывает proto::eval(proto::child_c< 7>(expr), ctx)
```

<a id="sym-1732909"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 84 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 84–87

```
86 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
86 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
86 Вызывает proto::eval(proto::child_c< 2>(expr), ctx)
86 Вызывает proto::eval(proto::child_c< 3>(expr), ctx)
86 Вызывает proto::eval(proto::child_c< 4>(expr), ctx)
86 Вызывает proto::eval(proto::child_c< 5>(expr), ctx)
86 Вызывает proto::eval(proto::child_c< 6>(expr), ctx)
86 Вызывает proto::eval(proto::child_c< 7>(expr), ctx)
86 Вызывает proto::eval(proto::child_c< 8>(expr), ctx)
```

<a id="sym-1732910"></a>

## null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/detail/preprocessed/null_eval.hpp, строка 93 · function

```
void null_eval::operator ()(Expr & expr,Context & ctx) const
```

AST · строки 93–96

```
95 Вызывает proto::eval(proto::child_c< 0>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 1>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 2>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 3>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 4>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 5>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 6>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 7>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 8>(expr), ctx)
95 Вызывает proto::eval(proto::child_c< 9>(expr), ctx)
```

<a id="sym-1732911"></a>

## boost::proto::context::null_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/context/null.hpp, строка 35 · function

```
void boost::proto::context::null_eval::operator ()(Expr &,Context &) const
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-1732912"></a>

## boost::proto::hidden_detail_::ostream_wrapper::ostream_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 89 · function

```
boost::proto::hidden_detail_::ostream_wrapper::ostream_wrapper(std::ostream & sout)
```

AST · строки 89–91

```
90 Инициализирует — : sout_(sout)
91 Пустое тело функции.
```

<a id="sym-1732913"></a>

## boost::proto::hidden_detail_::named_any::named_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 101 · function

```
boost::proto::hidden_detail_::named_any::named_any(T const &)
```

AST · строки 101–103

```
102 Инициализирует — : name_(BOOST_CORE_TYPEID(T).name())
103 Пустое тело функции.
```

<a id="sym-1732914"></a>

## boost::proto::hidden_detail_::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 108 · function

```
std::ostream & boost::proto::hidden_detail_::operator <<(ostream_wrapper sout_wrap,named_any t)
```

Границы Ctags · строки 108–111

```
110 Возвращает sout_wrap.sout_ << t.name_
```

<a id="sym-1732915"></a>

## boost::proto::detail::display_expr_impl_functor::display_expr_impl_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 120 · function

```
boost::proto::detail::display_expr_impl_functor::display_expr_impl_functor(display_expr_impl const & impl)
```

AST · строки 120–121

```
120 Инициализирует — : impl_(impl)
121 Пустое тело функции.
```

<a id="sym-1732916"></a>

## boost::proto::detail::display_expr_impl_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 124 · function

```
void boost::proto::detail::display_expr_impl_functor::operator ()(Expr const & expr) const
```

Передаёт управление this->impl_ с аргументами expr. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает this->impl_(expr)
```

<a id="sym-1732917"></a>

## boost::proto::detail::display_expr_impl::display_expr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 135 · function

```
boost::proto::detail::display_expr_impl::display_expr_impl(std::ostream & sout,int depth=0)
```

AST · строки 135–139

```
136 Инициализирует — : depth_(depth) , first_(true) , sout_(sout)
139 Пустое тело функции.
```

<a id="sym-1732918"></a>

## boost::proto::detail::display_expr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 142 · function

```
void boost::proto::detail::display_expr_impl::operator ()(Expr const & expr) const
```

AST · строки 142–145

```
144 Вызывает this->impl(expr, mpl::long_<arity_of<Expr>::value>())
```

<a id="sym-1732919"></a>

## boost::proto::detail::display_expr_impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 152 · function

```
void boost::proto::detail::display_expr_impl::impl(Expr const & expr,mpl::long_<0>) const
```

AST · строки 152–160

```
154 Объявляет — using namespace hidden_detail_;
155 Операция — typedef typename tag_of<Expr>::type tag;
156 Вызывает this->sout_.width(this->depth_)
157 Операция — this->sout_ << (this->first_? "" : ", ")
158 Операция — this->sout_ << tag() << "(" << proto::value(expr) << ")\n"
159 Записывает в this->first_ значение false
```

<a id="sym-1732920"></a>

## boost::proto::detail::display_expr_impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 163 · function

```
void boost::proto::detail::display_expr_impl::impl(Expr const & expr,Arity) const
```

AST · строки 163–175

```
165 Объявляет — using namespace hidden_detail_;
166 Операция — typedef typename tag_of<Expr>::type tag;
167 Вызывает this->sout_.width(this->depth_)
168 Операция — this->sout_ << (this->first_? "" : ", ")
169 Операция — this->sout_ << tag() << "(\n"
170 Объявляет — display_expr_impl display(this->sout_, this->depth_ + 4);
171 Вызывает fusion::for_each(expr, display_expr_impl_functor(display))
172 Вызывает this->sout_.width(this->depth_)
173 Операция — this->sout_ << "" << ")\n"
174 Записывает в this->first_ значение false
```

<a id="sym-1732921"></a>

## boost::proto::functional::display_expr::display_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 201 · function

```
boost::proto::functional::display_expr::display_expr(std::ostream & sout=std::cout,int depth=0)
```

AST · строки 201–204

```
202 Инициализирует — : depth_(depth) , sout_(sout)
204 Пустое тело функции.
```

<a id="sym-1732922"></a>

## boost::proto::functional::display_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 209 · function

```
void boost::proto::functional::display_expr::operator ()(Expr const & expr) const
```

AST · строки 209–212

```
211 Вызывает detail::display_expr_impl(this->sout_, this->depth_)(expr)
```

<a id="sym-1732923"></a>

## boost::proto::display_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 228 · function

```
void boost::proto::display_expr(Expr const & expr,std::ostream & sout)
```

AST · строки 228–231

```
230 Вызывает functional::display_expr(sout, 0)(expr)
```

<a id="sym-1732924"></a>

## boost::proto::display_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 236 · function

```
void boost::proto::display_expr(Expr const & expr)
```

AST · строки 236–239

```
238 Вызывает functional::display_expr()(expr)
```

<a id="sym-1732925"></a>

## boost::proto::assert_matches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 247 · function

```
void boost::proto::assert_matches(Expr const &)
```

AST · строки 247–250

```
249 Вызывает BOOST_MPL_ASSERT((proto::matches<Expr, Grammar>))
```

<a id="sym-1732926"></a>

## boost::proto::assert_matches_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/debug.hpp, строка 258 · function

```
void boost::proto::assert_matches_not(Expr const &)
```

AST · строки 258–261

```
260 Вызывает BOOST_MPL_ASSERT_NOT((proto::matches<Expr, Grammar>))
```

<a id="sym-1732927"></a>

## boost::proto::detail::deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/deep_copy.hpp, строка 43 · function

```
result_type boost::proto::detail::deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 43–46

```
45 Возвращает proto_generator()(expr_type::make(e.proto_base().child0))
```

<a id="sym-1732928"></a>

## boost::proto::functional::deep_copy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/deep_copy.hpp, строка 107 · function

```
result_of::deep_copy<Expr>::type boost::proto::functional::deep_copy::operator ()(Expr const & e) const
```

AST · строки 107–110

```
109 Возвращает proto::detail::deep_copy_impl<Expr>()(e, 0, 0)
```

<a id="sym-1732929"></a>

## boost::proto::deep_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/deep_copy.hpp, строка 128 · function

```
proto::result_of::deep_copy<Expr>::type boost::proto::deep_copy(Expr const & e)
```

AST · строки 128–131

```
130 Возвращает proto::detail::deep_copy_impl<Expr>()(e, 0, 0)
```

<a id="sym-1732930"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/and_n.hpp, строка 39 · function

```
meta:struct BOOST_PP_CAT(and_,N)
```

Границы Ctags · строки 39–42

```
42 Пустое тело функции.
```

<a id="sym-1732931"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/and_n.hpp, строка 52 · function

```
meta:struct BOOST_PP_CAT(and_,N)
```

Границы Ctags · строки 52–54

```
54 Пустое тело функции.
```

<a id="sym-1732932"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/and_n.hpp, строка 73 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST с фрагментами · строки 73–87

```
83 Операция — #define M0(Z,N,DATA) BOOST_PP_CAT(Gimpl,N)()(e,s,d);
84 Вызывает BOOST_PP_REPEAT(BOOST_PP_DEC(N),M0,~) return BOOST_PP_CAT(Gimpl,BOOST_PP_DEC(N))()(e,s,d)
86 Операция — #undef M0
```

<a id="sym-1732933"></a>

## boost::proto::detail::anyns::any::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 26 · function

```
boost::proto::detail::anyns::any::any(T const &)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1732934"></a>

## boost::proto::detail::anyns::any::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 27 · prototype

```
any boost::proto::detail::anyns::any::operator [](any)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732935"></a>

## boost::proto::detail::anyns::any::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 33 · prototype

```
BOOST_PROTO_MAX_ARITY,M0,~ boost::proto::detail::anyns::any::operator T&() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732936"></a>

## boost::proto::detail::anyns::any::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 35 · prototype

```
any boost::proto::detail::anyns::any::operator +()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732937"></a>

## boost::proto::detail::anyns::any::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 36 · prototype

```
any boost::proto::detail::anyns::any::operator -()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732938"></a>

## boost::proto::detail::anyns::any::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 37 · prototype

```
any boost::proto::detail::anyns::any::operator *()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732939"></a>

## boost::proto::detail::anyns::any::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 38 · prototype

```
any boost::proto::detail::anyns::any::operator &()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732940"></a>

## boost::proto::detail::anyns::any::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 39 · prototype

```
any boost::proto::detail::anyns::any::operator ~()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732941"></a>

## boost::proto::detail::anyns::any::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 40 · prototype

```
any boost::proto::detail::anyns::any::operator !()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732942"></a>

## boost::proto::detail::anyns::any::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 41 · prototype

```
any boost::proto::detail::anyns::any::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732943"></a>

## boost::proto::detail::anyns::any::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 42 · prototype

```
any boost::proto::detail::anyns::any::operator --()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732944"></a>

## boost::proto::detail::anyns::any::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 43 · prototype

```
any boost::proto::detail::anyns::any::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732945"></a>

## boost::proto::detail::anyns::any::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/any.hpp, строка 44 · prototype

```
any boost::proto::detail::anyns::any::operator --(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732946"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/args.hpp, строка 72 · function

```
meta:struct BOOST_PP_CAT(list,N)
```

Текст тела в диапазоне Ctags · строки 72–81

```
74 Строка реализации — static const long arity = N;
75 Строка реализации — BOOST_PP_REPEAT(N, BOOST_PROTO_DEFINE_CHILD_N, ~)
76 Строка реализации — BOOST_PP_REPEAT_FROM_TO(N, BOOST_PROTO_MAX_ARITY, BOOST_PROTO_DEFINE_VOID_N, ~)
80 Строка реализации — typedef BOOST_PP_CAT(Arg, BOOST_PP_DEC(N)) back_;
```

<a id="sym-1732947"></a>

## boost::proto::detail::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_expr.hpp, строка 54 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::as_expr::operator ()(T & t) const
```

AST · строки 54–57

```
56 Возвращает Generator()(expr_type::make(t))
```

<a id="sym-1732948"></a>

## boost::proto::detail::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_expr.hpp, строка 69 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::as_expr::operator ()(T & t) const
```

AST · строки 69–72

```
71 Возвращает Generator()(expr_type::make(t))
```

<a id="sym-1732949"></a>

## boost::proto::detail::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_expr.hpp, строка 83 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::as_expr::operator ()(T & t) const
```

Возвращает результат result_type::make с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает result_type::make(t)
```

<a id="sym-1732950"></a>

## boost::proto::detail::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_expr.hpp, строка 97 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::as_expr::operator ()(T & t) const
```

Возвращает результат result_type::make с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает result_type::make(t)
```

<a id="sym-1732951"></a>

## boost::proto::detail::as_child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_expr.hpp, строка 120 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::as_child::operator ()(T & t) const
```

AST · строки 120–123

```
122 Возвращает Generator()(expr_type::make(t))
```

<a id="sym-1732952"></a>

## boost::proto::detail::as_child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_expr.hpp, строка 139 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::as_child::operator ()(T & t) const
```

AST · строки 139–142

```
141 Возвращает Generator()(expr_type::make(t))
```

<a id="sym-1732953"></a>

## boost::proto::detail::as_child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_expr.hpp, строка 157 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::as_child::operator ()(T & t) const
```

Возвращает результат result_type::make с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает result_type::make(t)
```

<a id="sym-1732954"></a>

## boost::proto::detail::as_child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_expr.hpp, строка 175 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::as_child::operator ()(T & t) const
```

Возвращает результат result_type::make с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает result_type::make(t)
```

<a id="sym-1732955"></a>

## boost::proto::detail::as_lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_lvalue.hpp, строка 25 · function

```
BOOST_FORCEINLINE T & boost::proto::detail::as_lvalue(T & t)
```

Границы Ctags · строки 25–28

```
27 Возвращает t
```

<a id="sym-1732956"></a>

## boost::proto::detail::as_lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/as_lvalue.hpp, строка 32 · function

```
BOOST_FORCEINLINE T const & boost::proto::detail::as_lvalue(T const & t)
```

Границы Ctags · строки 32–35

```
34 Возвращает t
```

<a id="sym-1732957"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/basic_expr.hpp, строка 113 · function

```
basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 113–116

```
115 Возвращает *this
```

<a id="sym-1732958"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/basic_expr.hpp, строка 121 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 121–124

```
123 Возвращает *this
```

<a id="sym-1732959"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/basic_expr.hpp, строка 132 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 & a0)
```

AST · строки 132–135

```
134 Возвращает detail::make_terminal(a0, static_cast<basic_expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1732960"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/basic_expr.hpp, строка 141 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0)
```

AST · строки 141–144

```
143 Возвращает detail::make_terminal(a0, static_cast<basic_expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1732961"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/basic_expr.hpp, строка 151 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(BOOST_PP_ENUM_BINARY_PARAMS (ARG_COUNT,A,const & a))
```

Границы Ctags · строки 151–155

```
153 Объявляет — basic_expr that = {BOOST_PP_ENUM_PARAMS(ARG_COUNT, a)};
154 Возвращает that
```

<a id="sym-1732962"></a>

## basic_expr::operator address_of_hack_type_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/basic_expr.hpp, строка 172 · function

```
BOOST_FORCEINLINE basic_expr::operator address_of_hack_type_() const
```

Возвращает результат boost::addressof с аргументами this->child0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–175

```
174 Возвращает boost::addressof(this->child0)
```

<a id="sym-1732963"></a>

## boost::proto::detail::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 89 · prototype

```
T boost::proto::detail::make()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732964"></a>

## boost::proto::detail::make_mutable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 93 · prototype

```
as_mutable<T>::type boost::proto::detail::make_mutable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732965"></a>

## boost::proto::detail::subscript_wrapper::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 103 · prototype

```
any boost::proto::detail::subscript_wrapper::operator [](any const volatile &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732966"></a>

## boost::proto::detail::subscript_wrapper::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 105 · prototype

```
any boost::proto::detail::subscript_wrapper::operator [](any const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1732967"></a>

## boost::proto::detail::make_subscriptable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 160 · prototype

```
as_subscriptable<T>::type boost::proto::detail::make_subscriptable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1732968"></a>

## boost::proto::detail::check_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 164 · prototype

```
char boost::proto::detail::check_reference(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732969"></a>

## boost::proto::detail::check_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 167 · prototype

```
char (&)[2] boost::proto::detail::check_reference(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732970"></a>

## boost::proto::detail::has_get_pointerns::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 172 · prototype

```
void * (&)[2] boost::proto::detail::has_get_pointerns::get_pointer(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732971"></a>

## boost::proto::detail::lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 201 · function

```
T & boost::proto::detail::lvalue(T & t)
```

Границы Ctags · строки 201–204

```
203 Возвращает t
```

<a id="sym-1732972"></a>

## boost::proto::detail::lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 207 · function

```
T const & boost::proto::detail::lvalue(T const & t)
```

Границы Ctags · строки 207–210

```
209 Возвращает t
```

<a id="sym-1732973"></a>

## boost::proto::detail::proto_get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 214 · function

```
U * boost::proto::detail::proto_get_pointer(T & t,V *,U *)
```

Возвращает результат boost::addressof с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает boost::addressof(t)
```

<a id="sym-1732974"></a>

## boost::proto::detail::proto_get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 220 · function

```
U const * boost::proto::detail::proto_get_pointer(T & t,V *,U const *)
```

Возвращает результат boost::addressof с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает boost::addressof(t)
```

<a id="sym-1732975"></a>

## boost::proto::detail::proto_get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 226 · function

```
V * boost::proto::detail::proto_get_pointer(T & t,V *,...)
```

Возвращает результат get_pointer с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает get_pointer(t)
```

<a id="sym-1732976"></a>

## boost::proto::detail::get_pointerns::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 251 · function

```
disable_if_c<has_get_pointer<T>::value,T * >::type boost::proto::detail::get_pointerns::get_pointer(T & t)
```

Возвращает результат boost::addressof с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает boost::addressof(t)
```

<a id="sym-1732977"></a>

## boost::proto::detail::get_pointerns::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 258 · function

```
disable_if_c<has_get_pointer<T>::value,T const * >::type boost::proto::detail::get_pointerns::get_pointer(T const & t)
```

Возвращает результат boost::addressof с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает boost::addressof(t)
```

<a id="sym-1732978"></a>

## boost::proto::detail::get_pointerns::test_ptr_to_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 263 · prototype

```
char boost::proto::detail::get_pointerns::test_ptr_to_const(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732979"></a>

## boost::proto::detail::get_pointerns::test_ptr_to_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 264 · prototype

```
char (&)[2] boost::proto::detail::get_pointerns::test_ptr_to_const(void const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732980"></a>

## boost::proto::detail::get_pointerns::test_V_is_a_U

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 266 · prototype

```
char boost::proto::detail::get_pointerns::test_V_is_a_U(U *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732981"></a>

## boost::proto::detail::get_pointerns::test_V_is_a_U

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 267 · prototype

```
char boost::proto::detail::get_pointerns::test_V_is_a_U(U const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732982"></a>

## boost::proto::detail::get_pointerns::test_V_is_a_U

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 268 · prototype

```
char (&)[2] boost::proto::detail::get_pointerns::test_V_is_a_U(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732983"></a>

## boost::proto::detail::get_pointerns::mem_ptr_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 314 · function

```
boost::proto::detail::get_pointerns::mem_ptr_fun::operator ()(typename add_reference<typename add_const<T>::type>::type t,typename add_reference<typename add_const<U>::type>::type u) const
```

AST с фрагментами · строки 314–320

```
319 Возвращает t ->* u
```

<a id="sym-1732984"></a>

## boost::proto::detail::get_pointerns::mem_ptr_fun::BOOST_PROTO_GET_POINTER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 334 · function

```
boost::proto::detail::get_pointerns::mem_ptr_fun::BOOST_PROTO_GET_POINTER(V,proto::detail::make_mutable<T> ())
```

Границы Ctags с фрагментами · строки 334–344

```
343 Возвращает BOOST_PROTO_GET_POINTER(V, t) ->* u
```

<a id="sym-1732985"></a>

## boost::proto::detail::memfun::memfun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 427 · function

```
boost::proto::detail::memfun::memfun(T t,pmf_type p)
```

AST · строки 427–430

```
428 Инициализирует — : obj(t) , pmf(p)
430 Пустое тело функции.
```

<a id="sym-1732986"></a>

## boost::proto::detail::memfun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/decltype.hpp, строка 432 · function

```
result_type boost::proto::detail::memfun::operator ()() const
```

AST с фрагментами · строки 432–436

```
434 Вызывает BOOST_PROTO_USE_GET_POINTER()
435 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)()
```

<a id="sym-1732987"></a>

## boost::proto::detail::domain_::deduce98

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 50 · prototype

```
sized_type<index>::type boost::proto::detail::domain_::deduce98(domain_<Domain> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732988"></a>

## boost::proto::detail::domain_::deduce0x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 53 · prototype

```
Domain boost::proto::detail::domain_::deduce0x(domain_<Domain> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732989"></a>

## boost::proto::detail::domain_::deduce98

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 63 · prototype

```
sized_type<1>::type boost::proto::detail::domain_::deduce98(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732990"></a>

## boost::proto::detail::domain_::deduce0x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 65 · prototype

```
not_a_domain boost::proto::detail::domain_::deduce0x(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732991"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 79 · prototype

```
sized_type<1>::type boost::proto::detail::default_test(void *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732992"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 80 · prototype

```
sized_type<2>::type boost::proto::detail::default_test(domain_<default_domain> *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732993"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 81 · prototype

```
sized_type<2>::type boost::proto::detail::default_test(domain_<basic_default_domain> *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732994"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 82 · prototype

```
sized_type<3>::type boost::proto::detail::default_test(void *,domain_<default_domain> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732995"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 83 · prototype

```
sized_type<3>::type boost::proto::detail::default_test(void *,domain_<basic_default_domain> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732996"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 84 · prototype

```
sized_type<4>::type boost::proto::detail::default_test(domain_<default_domain> *,domain_<default_domain> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732997"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 85 · prototype

```
sized_type<4>::type boost::proto::detail::default_test(domain_<basic_default_domain> *,domain_<default_domain> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732998"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 86 · prototype

```
sized_type<4>::type boost::proto::detail::default_test(domain_<default_domain> *,domain_<basic_default_domain> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1732999"></a>

## boost::proto::detail::default_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain.hpp, строка 87 · prototype

```
sized_type<4>::type boost::proto::detail::default_test(domain_<basic_default_domain> *,domain_<basic_default_domain> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733000"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain_n.hpp, строка 44 · function

```
meta:struct BOOST_PP_CAT(common_domain,N)
```

Границы Ctags с фрагментами · строки 44–50

```
46 Операция — typedef A0 common1;
47 Вызывает BOOST_PP_REPEAT_FROM_TO(1, N, BOOST_PROTO_COMMON_DOMAIN2, ~) typedef BOOST_PP_CAT(common, N) type; BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

