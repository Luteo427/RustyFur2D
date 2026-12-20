# Записи 1678001–1679000

[По модулям](README.md) · [Предыдущий том](symbols-1678.md) · [Следующий том](symbols-1680.md)

<a id="sym-1678001"></a>

## boost::iostreams::aggregate_filter::~aggregate_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 55 · function

```
boost::iostreams::aggregate_filter::~aggregate_filter()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1678002"></a>

## boost::iostreams::aggregate_filter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 58 · function

```
std::streamsize boost::iostreams::aggregate_filter::read(Source & src,char_type * s,std::streamsize n)
```

AST с фрагментами · строки 58–72

```
60 Объявляет — using namespace std;
61 Вызывает BOOST_ASSERT(!(state_ & f_write))
62 Обновляет state_ операцией |= с f_read
63 Если (!(state_ & f_eof))
64   Вызывает do_read(src)
65 Объявляет — std::streamsize amt = (std::min)(n, static_cast<std::streamsize>(data_.size() - ptr_));
67 Если (amt)
68   Фрагмент с неоднозначным синтаксисом — BOOST_IOSTREAMS_CHAR_TRAITS(char_type)::copy(s, &data_[ptr_], amt)
68   Операция — ;
69   Обновляет ptr_ операцией += с amt
71 Возвращает detail::check_eof(amt)
```

<a id="sym-1678003"></a>

## boost::iostreams::aggregate_filter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 75 · function

```
std::streamsize boost::iostreams::aggregate_filter::write(Sink &,const char_type * s,std::streamsize n)
```

AST · строки 75–81

```
77 Вызывает BOOST_ASSERT(!(state_ & f_read))
78 Обновляет state_ операцией |= с f_write
79 Вызывает data_.insert(data_.end(), s, s + n)
80 Возвращает n
```

<a id="sym-1678004"></a>

## boost::iostreams::aggregate_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 84 · function

```
void boost::iostreams::aggregate_filter::close(Sink & sink,BOOST_IOS::openmode which)
```

AST · строки 84–102

```
86 Если ((state_ & f_read) != 0 && which == BOOST_IOS::in)
87   Вызывает close_impl()
88 Если ((state_ & f_write) != 0 && which == BOOST_IOS::out)
89   Защищённый блок — try
90     Объявляет — vector_type filtered;
91     Вызывает do_filter(data_, filtered)
92     Вызывает do_write( sink, &filtered[0], static_cast<std::streamsize>(filtered.size()) )
96     Обработчик исключения — catch (...)
97       Вызывает close_impl()
98       Выбрасывает исключение — throw;
100   Вызывает close_impl()
```

<a id="sym-1678005"></a>

## boost::iostreams::aggregate_filter::do_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 108 · prototype

```
void boost::iostreams::aggregate_filter::do_filter(const vector_type & src,vector_type & dest)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1678006"></a>

## boost::iostreams::aggregate_filter::do_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 109 · function

```
void boost::iostreams::aggregate_filter::do_close()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1678007"></a>

## boost::iostreams::aggregate_filter::do_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 112 · function

```
void boost::iostreams::aggregate_filter::do_read(Source & src)
```

AST · строки 112–126

```
114 Объявляет — using std::streamsize;
115 Объявляет — vector_type data;
116 Цикл с условием — while (true)
117   Объявляет — const std::streamsize size = default_device_buffer_size;
118   Объявляет — Ch buf[size];
119   Объявляет — std::streamsize amt;
120   Если ((amt = boost::iostreams::read(src, buf, size)) == -1)
121     Выходит из ближайшего цикла или switch — break;
122   Вызывает data.insert(data.end(), buf, buf + amt)
124 Вызывает do_filter(data, data_)
125 Обновляет state_ операцией |= с f_eof
```

<a id="sym-1678008"></a>

## boost::iostreams::aggregate_filter::do_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 129 · function

```
void boost::iostreams::aggregate_filter::do_write(Sink & sink,const char_type * s,std::streamsize n)
```

AST · строки 129–134

```
131 Операция — typedef typename iostreams::category_of<Sink>::type category;
132 Операция — typedef is_convertible<category, output> can_write;
133 Вызывает do_write(sink, s, n, can_write())
```

<a id="sym-1678009"></a>

## boost::iostreams::aggregate_filter::do_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 137 · function

```
void boost::iostreams::aggregate_filter::do_write(Sink & sink,const char_type * s,std::streamsize n,mpl::true_)
```

Передаёт управление iostreams::write с аргументами sink, s, n. Сам вызов записан как отдельная инструкция.

AST · строки 137–138

```
138 Вызывает iostreams::write(sink, s, n)
```

<a id="sym-1678010"></a>

## boost::iostreams::aggregate_filter::do_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 141 · function

```
void boost::iostreams::aggregate_filter::do_write(Sink &,const char_type *,std::streamsize,mpl::false_)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1678011"></a>

## boost::iostreams::aggregate_filter::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/aggregate.hpp, строка 143 · function

```
void boost::iostreams::aggregate_filter::close_impl()
```

AST · строки 143–149

```
145 Вызывает data_.clear()
146 Записывает в ptr_ значение 0
147 Записывает в state_ значение 0
148 Вызывает do_close()
```

<a id="sym-1678012"></a>

## boost::iostreams::bzip2_params::bzip2_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 90 · function

```
boost::iostreams::bzip2_params::bzip2_params(int block_size_=bzip2::default_block_size,int work_factor_=bzip2::default_work_factor)
```

AST · строки 90–93

```
92 Инициализирует — : block_size(block_size_), work_factor(work_factor_)
93 Пустое тело функции.
```

<a id="sym-1678013"></a>

## boost::iostreams::bzip2_params::bzip2_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 96 · function

```
boost::iostreams::bzip2_params::bzip2_params(bool small)
```

AST · строки 96–98

```
97 Инициализирует — : small(small), work_factor(0)
98 Пустое тело функции.
```

<a id="sym-1678014"></a>

## boost::iostreams::bzip2_error::bzip2_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 114 · prototype

```
boost::iostreams::bzip2_error::bzip2_error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678015"></a>

## boost::iostreams::bzip2_error::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 115 · function

```
int boost::iostreams::bzip2_error::error() const
```

AST · строки 115–115

```
115 Возвращает error_
```

<a id="sym-1678016"></a>

## boost::iostreams::bzip2_error::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 116 · prototype

```
void check boost::iostreams::bzip2_error::BOOST_PREVENT_MACRO_SUBSTITUTION(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678017"></a>

## boost::iostreams::detail::bzip2_allocator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 147 · prototype

```
boost::iostreams::detail::bzip2_allocator::BOOST_STATIC_CONSTANT(bool,custom=(!is_same<std::allocator<char>,Base>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1678018"></a>

## boost::iostreams::detail::bzip2_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 150 · prototype

```
void * boost::iostreams::detail::bzip2_allocator::allocate(void * self,int items,int size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678045)

<a id="sym-1678019"></a>

## boost::iostreams::detail::bzip2_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 151 · prototype

```
void boost::iostreams::detail::bzip2_allocator::deallocate(void * self,void * address)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678046)

<a id="sym-1678020"></a>

## boost::iostreams::detail::bzip2_base::bzip2_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 158 · prototype

```
boost::iostreams::detail::bzip2_base::bzip2_base(const bzip2_params & params)
```

Вхождение вызова · строки 158–158

```
158 В теле другой функции вызывается bzip2_base(const bzip2_params& params). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1678021"></a>

## boost::iostreams::detail::bzip2_base::~bzip2_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 159 · prototype

```
boost::iostreams::detail::bzip2_base::~bzip2_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678022"></a>

## boost::iostreams::detail::bzip2_base::params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 160 · function

```
bzip2_params & boost::iostreams::detail::bzip2_base::params()
```

Границы Ctags · строки 160–160

```
160 Возвращает params_
```

<a id="sym-1678023"></a>

## boost::iostreams::detail::bzip2_base::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 161 · function

```
bool & boost::iostreams::detail::bzip2_base::ready()
```

Границы Ctags · строки 161–161

```
161 Возвращает ready_
```

<a id="sym-1678024"></a>

## boost::iostreams::detail::bzip2_base::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 163 · function

```
void boost::iostreams::detail::bzip2_base::init(bool compress,bzip2_allocator<Alloc> & alloc)
```

AST · строки 163–171

```
166 Объявляет — bool custom = bzip2_allocator<Alloc>::custom;
167 Вызывает do_init( compress, custom ? bzip2_allocator<Alloc>::allocate : 0, custom ? bzip2_allocator<Alloc>::deallocate : 0, custom ? &alloc : 0 )
```

<a id="sym-1678025"></a>

## boost::iostreams::detail::bzip2_base::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 172 · prototype

```
void boost::iostreams::detail::bzip2_base::before(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678026"></a>

## boost::iostreams::detail::bzip2_base::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 174 · prototype

```
void boost::iostreams::detail::bzip2_base::after(const char * & src_begin,char * & dest_begin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678027"></a>

## boost::iostreams::detail::bzip2_base::check_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 175 · prototype

```
int boost::iostreams::detail::bzip2_base::check_end(const char * src_begin,const char * dest_begin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678028"></a>

## boost::iostreams::detail::bzip2_base::compress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 176 · prototype

```
int boost::iostreams::detail::bzip2_base::compress(int action)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678029"></a>

## boost::iostreams::detail::bzip2_base::decompress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 177 · prototype

```
int boost::iostreams::detail::bzip2_base::decompress()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678030"></a>

## boost::iostreams::detail::bzip2_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 178 · prototype

```
int boost::iostreams::detail::bzip2_base::end(bool compress,std::nothrow_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678031"></a>

## boost::iostreams::detail::bzip2_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 179 · prototype

```
void boost::iostreams::detail::bzip2_base::end(bool compress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678032"></a>

## boost::iostreams::detail::bzip2_base::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 181 · prototype

```
void boost::iostreams::detail::bzip2_base::do_init(bool compress,bzip2::alloc_func,bzip2::free_func,void * derived)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 167](symbols-1679.md#sym-1678024)

<a id="sym-1678033"></a>

## boost::iostreams::detail::bzip2_compressor_impl::bzip2_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 204 · prototype

```
boost::iostreams::detail::bzip2_compressor_impl::bzip2_compressor_impl(const bzip2_params &)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678047)

<a id="sym-1678034"></a>

## boost::iostreams::detail::bzip2_compressor_impl::~bzip2_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 205 · prototype

```
boost::iostreams::detail::bzip2_compressor_impl::~bzip2_compressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678048)

<a id="sym-1678035"></a>

## boost::iostreams::detail::bzip2_compressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 206 · prototype

```
bool boost::iostreams::detail::bzip2_compressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678049)

<a id="sym-1678036"></a>

## boost::iostreams::detail::bzip2_compressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 208 · prototype

```
void boost::iostreams::detail::bzip2_compressor_impl::close()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678050)

<a id="sym-1678037"></a>

## boost::iostreams::detail::bzip2_compressor_impl::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 210 · prototype

```
void boost::iostreams::detail::bzip2_compressor_impl::init()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678051)

<a id="sym-1678038"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::bzip2_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 228 · prototype

```
boost::iostreams::detail::bzip2_decompressor_impl::bzip2_decompressor_impl(bool small=bzip2::default_small)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678052)

<a id="sym-1678039"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::~bzip2_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 229 · prototype

```
boost::iostreams::detail::bzip2_decompressor_impl::~bzip2_decompressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678053)

<a id="sym-1678040"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 230 · prototype

```
bool boost::iostreams::detail::bzip2_decompressor_impl::filter(const char * & begin_in,const char * end_in,char * & begin_out,char * end_out,bool flush)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678054)

<a id="sym-1678041"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 232 · prototype

```
void boost::iostreams::detail::bzip2_decompressor_impl::close()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678055)

<a id="sym-1678042"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 234 · prototype

```
void boost::iostreams::detail::bzip2_decompressor_impl::init()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678056)

<a id="sym-1678043"></a>

## boost::iostreams::basic_bzip2_compressor::basic_bzip2_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 255 · prototype

```
boost::iostreams::basic_bzip2_compressor::basic_bzip2_compressor(const bzip2_params &=bzip2::default_block_size,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678057)

<a id="sym-1678044"></a>

## boost::iostreams::basic_bzip2_decompressor::basic_bzip2_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 277 · prototype

```
boost::iostreams::basic_bzip2_decompressor::basic_bzip2_decompressor(bool small=bzip2::default_small,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678058)

<a id="sym-1678045"></a>

## boost::iostreams::detail::bzip2_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 291 · function

```
void * boost::iostreams::detail::bzip2_allocator::allocate(void * self,int items,int size)
```

AST с фрагментами · строки 291–303

```
293 Объявляет — size_type len = items * size;
294 Объявляет — char* ptr = static_cast<allocator_type*>(self)->allocate (len + sizeof(size_type) #if BOOST_WORKAROUND(BOOST_DINKUMWARE_STDLIB, == 1) , (char*)0 #endif );
301 Записывает в *reinterpret_cast<size_type*>(ptr) значение len
302 Возвращает ptr + sizeof(size_type)
```

<a id="sym-1678046"></a>

## boost::iostreams::detail::bzip2_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 306 · function

```
void boost::iostreams::detail::bzip2_allocator::deallocate(void * self,void * address)
```

AST · строки 306–311

```
308 Объявляет — char* ptr = reinterpret_cast<char*>(address) - sizeof(size_type);
309 Объявляет — size_type len = *reinterpret_cast<size_type*>(ptr) + sizeof(size_type);
310 Вызывает static_cast<allocator_type*>(self)->deallocate(ptr, len)
```

<a id="sym-1678047"></a>

## boost::iostreams::detail::bzip2_compressor_impl::bzip2_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 316 · function

```
boost::iostreams::detail::bzip2_compressor_impl::bzip2_compressor_impl(const bzip2_params & p)
```

AST · строки 316–317

```
317 Инициализирует — : bzip2_base(p), eof_(false)
317 Пустое тело функции.
```

<a id="sym-1678048"></a>

## boost::iostreams::detail::bzip2_compressor_impl::~bzip2_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 320 · function

```
boost::iostreams::detail::bzip2_compressor_impl::~bzip2_compressor_impl()
```

AST · строки 320–321

```
321 Операция — (void) bzip2_base::end(true, std::nothrow)
```

<a id="sym-1678049"></a>

## boost::iostreams::detail::bzip2_compressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 324 · function

```
bool boost::iostreams::detail::bzip2_compressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

AST · строки 324–335

```
328 Если (!ready())
328   Вызывает init()
329 Если (eof_)
329   Возвращает false
330 Вызывает before(src_begin, src_end, dest_begin, dest_end)
331 Объявляет — int result = compress(flush ? bzip2::finish : bzip2::run);
332 Вызывает after(src_begin, dest_begin)
333 Объявляет — bzip2_error::check BOOST_PREVENT_MACRO_SUBSTITUTION(result);
334 Возвращает !(eof_ = result == bzip2::stream_end)
```

<a id="sym-1678050"></a>

## boost::iostreams::detail::bzip2_compressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 338 · function

```
void boost::iostreams::detail::bzip2_compressor_impl::close()
```

AST · строки 338–347

```
340 Защищённый блок — try
341   Вызывает end(true)
342   Обработчик исключения — catch (...)
343     Записывает в eof_ значение false
344     Выбрасывает исключение — throw;
346 Записывает в eof_ значение false
```

<a id="sym-1678051"></a>

## boost::iostreams::detail::bzip2_compressor_impl::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 350 · function

```
void boost::iostreams::detail::bzip2_compressor_impl::init()
```

AST · строки 350–351

```
351 Вызывает bzip2_base::init(true, static_cast<bzip2_allocator<Alloc>&>(*this))
```

<a id="sym-1678052"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::bzip2_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 356 · function

```
boost::iostreams::detail::bzip2_decompressor_impl::bzip2_decompressor_impl(bool small)
```

AST · строки 356–357

```
357 Инициализирует — : bzip2_base(bzip2_params(small)), eof_(false)
357 Пустое тело функции.
```

<a id="sym-1678053"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::~bzip2_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 360 · function

```
boost::iostreams::detail::bzip2_decompressor_impl::~bzip2_decompressor_impl()
```

AST · строки 360–361

```
361 Операция — (void) bzip2_base::end(false, std::nothrow)
```

<a id="sym-1678054"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 364 · function

```
bool boost::iostreams::detail::bzip2_decompressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

AST · строки 364–387

```
368 Тело цикла — do
369   Если (eof_)
371     Если (src_begin == src_end)
372       Возвращает false
373     Иначе
374       Вызывает close()
376   Если (!ready())
377     Вызывает init()
378   Вызывает before(src_begin, src_end, dest_begin, dest_end)
379   Объявляет — int result = decompress();
380   Если (result == bzip2::ok && flush)
381     Записывает в result значение check_end(src_begin, dest_begin)
382   Вызывает after(src_begin, dest_begin)
383   Объявляет — bzip2_error::check BOOST_PREVENT_MACRO_SUBSTITUTION(result);
384   Записывает в eof_ значение result == bzip2::stream_end
368 Условие продолжения — (eof_ && src_begin != src_end && dest_begin != dest_end)
386 Возвращает true
```

<a id="sym-1678055"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 390 · function

```
void boost::iostreams::detail::bzip2_decompressor_impl::close()
```

AST · строки 390–399

```
392 Защищённый блок — try
393   Вызывает end(false)
394   Обработчик исключения — catch (...)
395     Записывает в eof_ значение false
396     Выбрасывает исключение — throw;
398 Записывает в eof_ значение false
```

<a id="sym-1678056"></a>

## boost::iostreams::detail::bzip2_decompressor_impl::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 402 · function

```
void boost::iostreams::detail::bzip2_decompressor_impl::init()
```

AST · строки 402–403

```
403 Вызывает bzip2_base::init(false, static_cast<bzip2_allocator<Alloc>&>(*this))
```

<a id="sym-1678057"></a>

## boost::iostreams::basic_bzip2_compressor::basic_bzip2_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 409 · function

```
boost::iostreams::basic_bzip2_compressor::basic_bzip2_compressor(const bzip2_params & p,std::streamsize buffer_size)
```

AST · строки 409–412

```
411 Инициализирует — : base_type(buffer_size, p)
412 Пустое тело функции.
```

<a id="sym-1678058"></a>

## boost::iostreams::basic_bzip2_decompressor::basic_bzip2_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/bzip2.hpp, строка 417 · function

```
boost::iostreams::basic_bzip2_decompressor::basic_bzip2_decompressor(bool small,std::streamsize buffer_size)
```

AST · строки 417–420

```
419 Инициализирует — : base_type(buffer_size, small)
420 Пустое тело функции.
```

<a id="sym-1678059"></a>

## boost::iostreams::basic_counter::basic_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/counter.hpp, строка 42 · function

```
boost::iostreams::basic_counter::basic_counter(int first_line=0,int first_char=0)
```

AST · строки 42–44

```
43 Инициализирует — : lines_(first_line), chars_(first_char)
44 Пустое тело функции.
```

<a id="sym-1678060"></a>

## boost::iostreams::basic_counter::lines

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/counter.hpp, строка 45 · function

```
int boost::iostreams::basic_counter::lines() const
```

AST · строки 45–45

```
45 Возвращает lines_
```

<a id="sym-1678061"></a>

## boost::iostreams::basic_counter::characters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/counter.hpp, строка 46 · function

```
int boost::iostreams::basic_counter::characters() const
```

AST · строки 46–46

```
46 Возвращает chars_
```

<a id="sym-1678062"></a>

## boost::iostreams::basic_counter::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/counter.hpp, строка 47 · function

```
std::streamsize boost::iostreams::basic_counter::optimal_buffer_size() const
```

AST · строки 47–47

```
47 Возвращает 0
```

<a id="sym-1678063"></a>

## boost::iostreams::basic_counter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/counter.hpp, строка 50 · function

```
std::streamsize boost::iostreams::basic_counter::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 50–58

```
52 Объявляет — std::streamsize result = iostreams::read(src, s, n);
53 Если (result == -1)
54   Возвращает -1
55 Обновляет lines_ операцией += с std::count(s, s + result, char_traits<Ch>::newline())
56 Обновляет chars_ операцией += с result
57 Возвращает result
```

<a id="sym-1678064"></a>

## boost::iostreams::basic_counter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/counter.hpp, строка 61 · function

```
std::streamsize boost::iostreams::basic_counter::write(Sink & snk,const char_type * s,std::streamsize n)
```

AST · строки 61–67

```
63 Объявляет — std::streamsize result = iostreams::write(snk, s, n);
64 Обновляет lines_ операцией += с std::count(s, s + result, char_traits<Ch>::newline())
65 Обновляет chars_ операцией += с result
66 Возвращает result
```

<a id="sym-1678065"></a>

## boost::iostreams::basic_grep_filter::basic_grep_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/grep.hpp, строка 54 · prototype

```
boost::iostreams::basic_grep_filter::basic_grep_filter(const regex_type & re,match_flag_type match_flags=regex_constants::match_default,int options=0)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678069)

<a id="sym-1678066"></a>

## boost::iostreams::basic_grep_filter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/grep.hpp, строка 58 · function

```
int boost::iostreams::basic_grep_filter::count() const
```

AST · строки 58–58

```
58 Возвращает count_
```

<a id="sym-1678067"></a>

## boost::iostreams::basic_grep_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/grep.hpp, строка 61 · function

```
void boost::iostreams::basic_grep_filter::close(Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 61–65

```
63 Вызывает base_type::close(snk, which)
64 Обновляет options_ операцией &= с ~f_initialized
```

<a id="sym-1678068"></a>

## boost::iostreams::basic_grep_filter::do_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/grep.hpp, строка 67 · function

```
string_type boost::iostreams::basic_grep_filter::do_filter(const string_type & line)
```

AST · строки 67–81

```
69 Если ((options_ & f_initialized) == 0)
70   Обновляет options_ операцией |= с f_initialized
71   Записывает в count_ значение 0
73 Объявляет — bool matches = (options_ & grep::whole_line) ? regex_match(line, re_, match_flags_) : regex_search(line, re_, match_flags_);
76 Если (options_ & grep::invert)
77   Записывает в matches значение !matches
78 Если (matches)
79   Операция — ++count_
80 Возвращает matches ? line + traits_type::newline() : string_type()
```

<a id="sym-1678069"></a>

## boost::iostreams::basic_grep_filter::basic_grep_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/grep.hpp, строка 101 · function

```
boost::iostreams::basic_grep_filter::basic_grep_filter(const regex_type & re,match_flag_type match_flags,int options)
```

AST · строки 101–105

```
103 Инициализирует — : base_type(true), re_(re), match_flags_(match_flags), options_(options), count_(0)
105 Пустое тело функции.
```

<a id="sym-1678070"></a>

## boost::iostreams::gzip_params::gzip_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 141 · function

```
boost::iostreams::gzip_params::gzip_params(int level_=gzip::default_compression,int method_=gzip::deflated,int window_bits_=gzip::default_window_bits,int mem_level_=gzip::default_mem_level,int strategy_=gzip::default_strategy,std::string file_name_="",std::string comment_="",std::time_t mtime_=0)
```

AST · строки 141–151

```
149 Инициализирует — : zlib_params(level_, method_, window_bits_, mem_level_, strategy_), file_name(file_name_), comment(comment_), mtime(mtime_)
151 Пустое тело функции.
```

<a id="sym-1678071"></a>

## boost::iostreams::gzip_error::gzip_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 166 · function

```
boost::iostreams::gzip_error::gzip_error(int error)
```

AST · строки 166–168

```
167 Инициализирует — : BOOST_IOSTREAMS_FAILURE("gzip error"), error_(error), zlib_error_code_(zlib::okay)
168 Пустое тело функции.
```

<a id="sym-1678072"></a>

## boost::iostreams::gzip_error::gzip_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 169 · function

```
boost::iostreams::gzip_error::gzip_error(const zlib_error & e)
```

AST · строки 169–172

```
170 Инициализирует — : BOOST_IOSTREAMS_FAILURE("gzip error"), error_(gzip::zlib_error), zlib_error_code_(e.error())
172 Пустое тело функции.
```

<a id="sym-1678073"></a>

## boost::iostreams::gzip_error::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 173 · function

```
int boost::iostreams::gzip_error::error() const
```

AST · строки 173–173

```
173 Возвращает error_
```

<a id="sym-1678074"></a>

## boost::iostreams::gzip_error::zlib_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 174 · function

```
int boost::iostreams::gzip_error::zlib_error_code() const
```

AST · строки 174–174

```
174 Возвращает zlib_error_code_
```

<a id="sym-1678075"></a>

## boost::iostreams::basic_gzip_compressor::basic_gzip_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 199 · prototype

```
boost::iostreams::basic_gzip_compressor::basic_gzip_compressor(const gzip_params &=gzip::default_compression,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678117)

<a id="sym-1678076"></a>

## boost::iostreams::basic_gzip_compressor::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 203 · function

```
std::streamsize boost::iostreams::basic_gzip_compressor::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 203–233

```
205 Объявляет — std::streamsize result = 0;
208 Если (!(flags_ & f_header_done))
209   Обновляет result операцией += с read_string(s, n, header_)
212 Если (!(flags_ & f_body_done))
215   Объявляет — std::streamsize amt = base_type::read(src, s + result, n - result);
216   Если (amt != -1)
217     Обновляет result операцией += с amt
218     Если (amt < n - result)
219       Записывает в amt значение base_type::read(src, s + result, n - result)
220       Если (amt != -1)
221         Обновляет result операцией += с amt
224   Если (amt == -1)
225     Вызывает prepare_footer()
229 Если ((flags_ & f_body_done) != 0 && result < n)
230   Обновляет result операцией += с read_string(s + result, n - result, footer_)
232 Возвращает result != 0 ? result : -1
```

<a id="sym-1678077"></a>

## boost::iostreams::basic_gzip_compressor::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 236 · function

```
std::streamsize boost::iostreams::basic_gzip_compressor::write(Sink & snk,const char_type * s,std::streamsize n)
```

AST · строки 236–248

```
238 Если (!(flags_ & f_header_done))
239   Объявляет — std::streamsize amt = static_cast<std::streamsize>(header_.size() - offset_);
241   Обновляет offset_ операцией += с boost::iostreams::write_if(snk, header_.data() + offset_, amt)
242   Если (offset_ == header_.size())
243     Обновляет flags_ операцией |= с f_header_done
244   Иначе
245     Возвращает 0
247 Возвращает base_type::write(snk, s, n)
```

<a id="sym-1678078"></a>

## boost::iostreams::basic_gzip_compressor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 251 · function

```
void boost::iostreams::basic_gzip_compressor::close(Sink & snk,BOOST_IOS::openmode m)
```

AST · строки 251–273

```
253 Защищённый блок — try
254   Если (m == BOOST_IOS::out && !(flags_ & f_header_done))
255     Вызывает this->write(snk, 0, 0)
258   Вызывает base_type::close(snk, m)
260   Если (m == BOOST_IOS::out)
261     Если (flags_ & f_header_done)
264       Вызывает write_long(this->crc(), snk)
265       Вызывает write_long(this->total_in(), snk)
268   Обработчик исключения — catch(...)
269     Вызывает close_impl()
270     Выбрасывает исключение — throw;
272 Вызывает close_impl()
```

<a id="sym-1678079"></a>

## boost::iostreams::basic_gzip_compressor::normalize_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 275 · prototype

```
gzip_params boost::iostreams::basic_gzip_compressor::normalize_params(gzip_params p)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678118)

<a id="sym-1678080"></a>

## boost::iostreams::basic_gzip_compressor::prepare_footer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 276 · prototype

```
void boost::iostreams::basic_gzip_compressor::prepare_footer()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678119)

<a id="sym-1678081"></a>

## boost::iostreams::basic_gzip_compressor::read_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 277 · prototype

```
std::streamsize boost::iostreams::basic_gzip_compressor::read_string(char * s,std::streamsize n,std::string & str)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678120)

<a id="sym-1678082"></a>

## boost::iostreams::basic_gzip_compressor::write_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 280 · function

```
void boost::iostreams::basic_gzip_compressor::write_long(long n,Sink & next,boost::mpl::true_)
```

AST · строки 280–286

```
282 Вызывает boost::iostreams::put(next, static_cast<char>(0xFF & n))
283 Вызывает boost::iostreams::put(next, static_cast<char>(0xFF & (n >> 8)))
284 Вызывает boost::iostreams::put(next, static_cast<char>(0xFF & (n >> 16)))
285 Вызывает boost::iostreams::put(next, static_cast<char>(0xFF & (n >> 24)))
```

<a id="sym-1678083"></a>

## boost::iostreams::basic_gzip_compressor::write_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 288 · function

```
void boost::iostreams::basic_gzip_compressor::write_long(long,Sink &,boost::mpl::false_)
```

AST · строки 288–290

```
289 Пустое тело функции.
```

<a id="sym-1678084"></a>

## boost::iostreams::basic_gzip_compressor::write_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 292 · function

```
void boost::iostreams::basic_gzip_compressor::write_long(long n,Sink & next)
```

AST · строки 292–297

```
294 Операция — typedef typename category_of<Sink>::type category;
295 Операция — typedef is_convertible<category, output> can_write;
296 Вызывает write_long(n, next, can_write())
```

<a id="sym-1678085"></a>

## boost::iostreams::basic_gzip_compressor::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 299 · function

```
void boost::iostreams::basic_gzip_compressor::close_impl()
```

AST · строки 299–304

```
301 Вызывает footer_.clear()
302 Записывает в offset_ значение 0
303 Записывает в flags_ значение 0
```

<a id="sym-1678086"></a>

## boost::iostreams::detail::gzip_header::gzip_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 327 · function

```
boost::iostreams::detail::gzip_header::gzip_header()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–327

```
327 Вызывает reset()
```

<a id="sym-1678087"></a>

## boost::iostreams::detail::gzip_header::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 330 · prototype

```
void boost::iostreams::detail::gzip_header::process(char c)
```

Комментарий исходника

```
Members for processing header data
```

<a id="sym-1678088"></a>

## boost::iostreams::detail::gzip_header::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 331 · function

```
bool boost::iostreams::detail::gzip_header::done() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда s_done.

AST · строки 331–331

```
331 Возвращает state_ == s_done
```

<a id="sym-1678089"></a>

## boost::iostreams::detail::gzip_header::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 332 · prototype

```
void boost::iostreams::detail::gzip_header::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 327](symbols-1679.md#sym-1678086)

<a id="sym-1678090"></a>

## boost::iostreams::detail::gzip_header::file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 335 · function

```
std::string boost::iostreams::detail::gzip_header::file_name() const
```

AST · строки 335–335

```
335 Возвращает file_name_
```

<a id="sym-1678091"></a>

## boost::iostreams::detail::gzip_header::comment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 336 · function

```
std::string boost::iostreams::detail::gzip_header::comment() const
```

AST · строки 336–336

```
336 Возвращает comment_
```

<a id="sym-1678092"></a>

## boost::iostreams::detail::gzip_header::text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 337 · function

```
bool boost::iostreams::detail::gzip_header::text() const
```

AST · строки 337–337

```
337 Возвращает (flags_ & gzip::flags::text) != 0
```

<a id="sym-1678093"></a>

## boost::iostreams::detail::gzip_header::os

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 338 · function

```
int boost::iostreams::detail::gzip_header::os() const
```

AST · строки 338–338

```
338 Возвращает os_
```

<a id="sym-1678094"></a>

## boost::iostreams::detail::gzip_header::mtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 339 · function

```
std::time_t boost::iostreams::detail::gzip_header::mtime() const
```

AST · строки 339–339

```
339 Возвращает mtime_
```

<a id="sym-1678095"></a>

## boost::iostreams::detail::gzip_footer::gzip_footer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 369 · function

```
boost::iostreams::detail::gzip_footer::gzip_footer()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 369–369

```
369 Вызывает reset()
```

<a id="sym-1678096"></a>

## boost::iostreams::detail::gzip_footer::process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 372 · prototype

```
void boost::iostreams::detail::gzip_footer::process(char c)
```

Комментарий исходника

```
Members for processing footer data
```

<a id="sym-1678097"></a>

## boost::iostreams::detail::gzip_footer::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 373 · function

```
bool boost::iostreams::detail::gzip_footer::done() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда s_done.

AST · строки 373–373

```
373 Возвращает state_ == s_done
```

<a id="sym-1678098"></a>

## boost::iostreams::detail::gzip_footer::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 374 · prototype

```
void boost::iostreams::detail::gzip_footer::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 369](symbols-1679.md#sym-1678095)

<a id="sym-1678099"></a>

## boost::iostreams::detail::gzip_footer::crc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 377 · function

```
zlib::ulong boost::iostreams::detail::gzip_footer::crc() const
```

AST · строки 377–377

```
377 Возвращает crc_
```

<a id="sym-1678100"></a>

## boost::iostreams::detail::gzip_footer::uncompressed_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 378 · function

```
zlib::ulong boost::iostreams::detail::gzip_footer::uncompressed_size() const
```

AST · строки 378–378

```
378 Возвращает isize_
```

<a id="sym-1678101"></a>

## boost::iostreams::basic_gzip_decompressor::basic_gzip_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 413 · prototype

```
boost::iostreams::basic_gzip_decompressor::basic_gzip_decompressor(int window_bits=gzip::default_window_bits,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678121)

<a id="sym-1678102"></a>

## boost::iostreams::basic_gzip_decompressor::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 417 · function

```
std::streamsize boost::iostreams::basic_gzip_decompressor::write(Sink & snk,const char_type * s,std::streamsize n)
```

AST · строки 417–458

```
419 Объявляет — std::streamsize result = 0;
420 Цикл с условием — while(result < n)
421   Если (state_ == s_start)
422     Записывает в state_ значение s_header
423     Вызывает header_.reset()
424     Вызывает footer_.reset()
426   Если (state_ == s_header)
427     Объявляет — int c = s[result++];
428     Вызывает header_.process(c)
429     Если (header_.done())
430       Записывает в state_ значение s_body
431   Иначе
431     Если (state_ == s_body)
432       Защищённый блок — try
433         Объявляет — std::streamsize amt = base_type::write(snk, s + result, n - result);
435         Обновляет result операцией += с amt
436         Если (!this->eof())
437           Выходит из ближайшего цикла или switch — break;
438         Иначе
439           Записывает в state_ значение s_footer
441         Обработчик исключения — catch (const zlib_error& e)
442           Вызывает boost::throw_exception(gzip_error(e))
444     Иначе
445       Если (footer_.done())
446         Если (footer_.crc() != this->crc())
447           Вызывает boost::throw_exception(gzip_error(gzip::bad_crc))
449         Вызывает base_type::close(snk, BOOST_IOS::out)
450         Записывает в state_ значение s_start
451       Иначе
452         Объявляет — int c = s[result++];
453         Вызывает footer_.process(c)
457 Возвращает result
```

<a id="sym-1678103"></a>

## boost::iostreams::basic_gzip_decompressor::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 461 · function

```
std::streamsize boost::iostreams::basic_gzip_decompressor::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 461–529

```
463 Операция — typedef char_traits<char> traits_type;
464 Объявляет — std::streamsize result = 0;
465 Объявляет — peekable_source<Source> peek(src, putback_);
466 Цикл с условием — while (result < n && state_ != s_done)
467   Если (state_ == s_start)
468     Записывает в state_ значение s_header
469     Вызывает header_.reset()
470     Вызывает footer_.reset()
472   Если (state_ == s_header)
473     Объявляет — int c = boost::iostreams::get(peek);
474     Если (traits_type::is_eof(c))
475       Вызывает boost::throw_exception(gzip_error(gzip::bad_header))
476     Иначе
476       Если (traits_type::would_block(c))
477         Выходит из ближайшего цикла или switch — break;
479     Вызывает header_.process(c)
480     Если (header_.done())
481       Записывает в state_ значение s_body
482   Иначе
482     Если (state_ == s_body)
483       Защищённый блок — try
484         Объявляет — std::streamsize amt = base_type::read(peek, s + result, n - result);
486         Если (amt != -1)
487           Обновляет result операцией += с amt
488           Если (amt < n - result)
489             Выходит из ближайшего цикла или switch — break;
490         Иначе
491           Вызывает peek.putback(this->unconsumed_input())
492           Записывает в state_ значение s_footer
494         Обработчик исключения — catch (const zlib_error& e)
495           Вызывает boost::throw_exception(gzip_error(e))
497     Иначе
498       Объявляет — int c = boost::iostreams::get(peek);
499       Если (traits_type::is_eof(c))
500         Вызывает boost::throw_exception(gzip_error(gzip::bad_footer))
501       Иначе
501         Если (traits_type::would_block(c))
502           Выходит из ближайшего цикла или switch — break;
504       Вызывает footer_.process(c)
505       Если (footer_.done())
506         Если (footer_.crc() != this->crc())
507           Вызывает boost::throw_exception(gzip_error(gzip::bad_crc))
508         Записывает в c значение boost::iostreams::get(peek)
509         Если (traits_type::is_eof(c))
510           Записывает в state_ значение s_done
511         Иначе
512           Вызывает peek.putback(c)
513           Вызывает base_type::close(peek, BOOST_IOS::in)
514           Записывает в state_ значение s_start
515           Вызывает header_.reset()
516           Вызывает footer_.reset()
521 Если (peek.has_unconsumed_input())
522   Записывает в putback_ значение peek.unconsumed_input()
523 Иначе
524   Вызывает putback_.clear()
526 Возвращает result != 0 || state_ != s_done ? result : -1
```

<a id="sym-1678104"></a>

## boost::iostreams::basic_gzip_decompressor::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 532 · function

```
void boost::iostreams::basic_gzip_decompressor::close(Source & src,BOOST_IOS::openmode m)
```

AST · строки 532–555

```
534 Защищённый блок — try
535   Вызывает base_type::close(src, m)
536   Обработчик исключения — catch (const zlib_error& e)
537     Записывает в state_ значение s_start
538     Вызывает boost::throw_exception(gzip_error(e))
540 Если (m == BOOST_IOS::out)
541   Если (state_ == s_start || state_ == s_header)
542     Вызывает boost::throw_exception(gzip_error(gzip::bad_header))
543   Иначе
543     Если (state_ == s_body)
544       Вызывает boost::throw_exception(gzip_error(gzip::bad_footer))
545     Иначе
545       Если (state_ == s_footer)
546         Если (!footer_.done())
547           Вызывает boost::throw_exception(gzip_error(gzip::bad_footer))
548         Иначе
548           Если (footer_.crc() != this->crc())
549             Вызывает boost::throw_exception(gzip_error(gzip::bad_crc))
550       Иначе
551         Вызывает BOOST_ASSERT(!"Bad state")
554 Записывает в state_ значение s_start
```

<a id="sym-1678105"></a>

## boost::iostreams::basic_gzip_decompressor::file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 557 · function

```
std::string boost::iostreams::basic_gzip_decompressor::file_name() const
```

Возвращает результат header_.file_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–557

```
557 Возвращает header_.file_name()
```

<a id="sym-1678106"></a>

## boost::iostreams::basic_gzip_decompressor::comment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 558 · function

```
std::string boost::iostreams::basic_gzip_decompressor::comment() const
```

Возвращает результат header_.comment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–558

```
558 Возвращает header_.comment()
```

<a id="sym-1678107"></a>

## boost::iostreams::basic_gzip_decompressor::text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 559 · function

```
bool boost::iostreams::basic_gzip_decompressor::text() const
```

Возвращает результат header_.text без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–559

```
559 Возвращает header_.text()
```

<a id="sym-1678108"></a>

## boost::iostreams::basic_gzip_decompressor::os

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 560 · function

```
int boost::iostreams::basic_gzip_decompressor::os() const
```

Возвращает результат header_.os без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–560

```
560 Возвращает header_.os()
```

<a id="sym-1678109"></a>

## boost::iostreams::basic_gzip_decompressor::mtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 561 · function

```
std::time_t boost::iostreams::basic_gzip_decompressor::mtime() const
```

Возвращает результат header_.mtime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–561

```
561 Возвращает header_.mtime()
```

<a id="sym-1678110"></a>

## boost::iostreams::basic_gzip_decompressor::make_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 563 · prototype

```
gzip_params boost::iostreams::basic_gzip_decompressor::make_params(int window_bits)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678122)

<a id="sym-1678111"></a>

## boost::iostreams::basic_gzip_decompressor::peekable_source::peekable_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 570 · function

```
boost::iostreams::basic_gzip_decompressor::peekable_source::peekable_source(Source & src,const string_type & putback="")
```

AST · строки 570–572

```
571 Инициализирует — : src_(src), putback_(putback), offset_(0)
572 Пустое тело функции.
```

<a id="sym-1678112"></a>

## boost::iostreams::basic_gzip_decompressor::peekable_source::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 573 · function

```
std::streamsize boost::iostreams::basic_gzip_decompressor::peekable_source::read(char * s,std::streamsize n)
```

AST с фрагментами · строки 573–595

```
575 Объявляет — std::streamsize result = 0;
578 Объявляет — std::streamsize pbsize = static_cast<std::streamsize>(putback_.size());
580 Если (offset_ < pbsize)
581   Записывает в result значение (std::min)(n, pbsize - offset_)
582   Фрагмент с неоднозначным синтаксисом — BOOST_IOSTREAMS_CHAR_TRAITS(char)::copy( s, putback_.data() + offset_, result)
583   Операция — ;
584   Обновляет offset_ операцией += с result
585   Если (result == n)
586     Возвращает result
590 Объявляет — std::streamsize amt = boost::iostreams::read(src_, s + result, n - result);
592 Возвращает amt != -1 ? result + amt : result ? result : -1
```

<a id="sym-1678113"></a>

## boost::iostreams::basic_gzip_decompressor::peekable_source::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 596 · function

```
bool boost::iostreams::basic_gzip_decompressor::peekable_source::putback(char c)
```

AST · строки 596–605

```
598 Если (offset_)
599   Записывает в putback_[--offset_] значение c
600 Иначе
601   Вызывает boost::throw_exception( boost::iostreams::detail::bad_putback())
604 Возвращает true
```

<a id="sym-1678114"></a>

## boost::iostreams::basic_gzip_decompressor::peekable_source::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 606 · function

```
void boost::iostreams::basic_gzip_decompressor::peekable_source::putback(const string_type & s)
```

AST · строки 606–610

```
608 Вызывает putback_.replace(0, offset_, s)
609 Записывает в offset_ значение 0
```

<a id="sym-1678115"></a>

## boost::iostreams::basic_gzip_decompressor::peekable_source::has_unconsumed_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 613 · function

```
bool boost::iostreams::basic_gzip_decompressor::peekable_source::has_unconsumed_input() const
```

AST · строки 613–616

```
615 Возвращает offset_ < static_cast<std::streamsize>(putback_.size())
```

<a id="sym-1678116"></a>

## boost::iostreams::basic_gzip_decompressor::peekable_source::unconsumed_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 619 · function

```
string_type boost::iostreams::basic_gzip_decompressor::peekable_source::unconsumed_input() const
```

AST · строки 619–622

```
621 Возвращает string_type(putback_, offset_, putback_.size() - offset_)
```

<a id="sym-1678117"></a>

## boost::iostreams::basic_gzip_compressor::basic_gzip_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 647 · function

```
boost::iostreams::basic_gzip_compressor::basic_gzip_compressor(const gzip_params & p,std::streamsize buffer_size)
```

AST · строки 647–691

```
649 Инициализирует — : base_type(normalize_params(p), buffer_size), offset_(0), flags_(0)
653 Объявляет — bool has_name = !p.file_name.empty();
654 Объявляет — bool has_comment = !p.comment.empty();
656 Объявляет — std::string::size_type length = 10 + (has_name ? p.file_name.size() + 1 : 0) + (has_comment ? p.comment.size() + 1 : 0);
661 Объявляет — int flags = //gzip::flags::header_crc + (has_name ? gzip::flags::name : 0) + (has_comment ? gzip::flags::comment : 0);
665 Объявляет — int extra_flags = ( p.level == zlib::best_compression ? gzip::extra_flags::best_compression : 0 ) + ( p.level == zlib::best_speed ? gzip::extra_flags::best_speed : 0 );
672 Вызывает header_.reserve(length)
673 Обновляет header_ операцией += с gzip::magic::id1
674 Обновляет header_ операцией += с static_cast<char>(gzip::magic::id2)
675 Обновляет header_ операцией += с gzip::method::deflate
676 Обновляет header_ операцией += с static_cast<char>(flags)
677 Обновляет header_ операцией += с static_cast<char>(0xFF & p.mtime)
678 Обновляет header_ операцией += с static_cast<char>(0xFF & (p.mtime >> 8))
679 Обновляет header_ операцией += с static_cast<char>(0xFF & (p.mtime >> 16))
680 Обновляет header_ операцией += с static_cast<char>(0xFF & (p.mtime >> 24))
681 Обновляет header_ операцией += с static_cast<char>(extra_flags)
682 Обновляет header_ операцией += с static_cast<char>(gzip::os_unknown)
683 Если (has_name)
684   Обновляет header_ операцией += с p.file_name
685   Обновляет header_ операцией += с '\0'
687 Если (has_comment)
688   Обновляет header_ операцией += с p.comment
689   Обновляет header_ операцией += с '\0'
```

<a id="sym-1678118"></a>

## boost::iostreams::basic_gzip_compressor::normalize_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 694 · function

```
gzip_params boost::iostreams::basic_gzip_compressor::normalize_params(gzip_params p)
```

AST · строки 694–699

```
696 Записывает в p.noheader значение true
697 Записывает в p.calculate_crc значение true
698 Возвращает p
```

<a id="sym-1678119"></a>

## boost::iostreams::basic_gzip_compressor::prepare_footer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 702 · function

```
void boost::iostreams::basic_gzip_compressor::prepare_footer()
```

AST · строки 702–709

```
704 Объявляет — boost::iostreams::back_insert_device<std::string> out(footer_);
705 Вызывает write_long(this->crc(), out)
706 Вызывает write_long(this->total_in(), out)
707 Обновляет flags_ операцией |= с f_body_done
708 Записывает в offset_ значение 0
```

<a id="sym-1678120"></a>

## boost::iostreams::basic_gzip_compressor::read_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 712 · function

```
std::streamsize boost::iostreams::basic_gzip_compressor::read_string(char * s,std::streamsize n,std::string & str)
```

AST · строки 712–728

```
715 Объявляет — std::streamsize avail = static_cast<std::streamsize>(str.size() - offset_);
717 Объявляет — std::streamsize amt = (std::min)(avail, n);
718 Вызывает std::copy( str.data() + offset_, str.data() + offset_ + amt, s )
721 Обновляет offset_ операцией += с amt
722 Если ( !(flags_ & f_header_done) && offset_ == static_cast<std::size_t>(str.size()) )
725   Обновляет flags_ операцией |= с f_header_done
727 Возвращает amt
```

<a id="sym-1678121"></a>

## boost::iostreams::basic_gzip_decompressor::basic_gzip_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 733 · function

```
boost::iostreams::basic_gzip_decompressor::basic_gzip_decompressor(int window_bits,std::streamsize buffer_size)
```

AST · строки 733–737

```
735 Инициализирует — : base_type(make_params(window_bits), buffer_size), state_(s_start)
737 Пустое тело функции.
```

<a id="sym-1678122"></a>

## boost::iostreams::basic_gzip_decompressor::make_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/gzip.hpp, строка 740 · function

```
gzip_params boost::iostreams::basic_gzip_decompressor::make_params(int window_bits)
```

AST · строки 740–747

```
742 Объявляет — gzip_params p;
743 Записывает в p.window_bits значение window_bits
744 Записывает в p.noheader значение true
745 Записывает в p.calculate_crc значение true
746 Возвращает p
```

<a id="sym-1678123"></a>

## boost::iostreams::basic_line_filter::basic_line_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 59 · function

```
boost::iostreams::basic_line_filter::basic_line_filter(bool suppress_newlines=false)
```

AST · строки 59–62

```
60 Инициализирует — : pos_(string_type::npos), flags_(suppress_newlines ? f_suppress : 0)
62 Пустое тело функции.
```

<a id="sym-1678124"></a>

## boost::iostreams::basic_line_filter::~basic_line_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 64 · function

```
boost::iostreams::basic_line_filter::~basic_line_filter()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1678125"></a>

## boost::iostreams::basic_line_filter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 67 · function

```
std::streamsize boost::iostreams::basic_line_filter::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 67–89

```
69 Объявляет — using namespace std;
70 Вызывает BOOST_ASSERT(!(flags_ & f_write))
71 Обновляет flags_ операцией |= с f_read
74 Объявляет — std::streamsize result = 0;
75 Если (!cur_line_.empty() && (result = read_line(s, n)) == n)
76   Возвращает n
78 Объявляет — typename traits_type::int_type status = traits_type::good();
79 Цикл с условием — while (result < n && !traits_type::is_eof(status))
83   Если (traits_type::would_block(status = next_line(src)))
84     Возвращает result
85   Обновляет result операцией += с read_line(s + result, n - result)
88 Возвращает detail::check_eof(result)
```

<a id="sym-1678126"></a>

## boost::iostreams::basic_line_filter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 92 · function

```
std::streamsize boost::iostreams::basic_line_filter::write(Sink & snk,const char_type * s,std::streamsize n)
```

AST · строки 92–118

```
94 Объявляет — using namespace std;
95 Вызывает BOOST_ASSERT(!(flags_ & f_read))
96 Обновляет flags_ операцией |= с f_write
99 Если (pos_ != string_type::npos && !write_line(snk))
100   Возвращает 0
102 Объявляет — const char_type *cur = s, *next;
103 Цикл с условием — while (true)
107   Объявляет — typename string_type::size_type rest = n - (cur - s);
108   Если ((next = traits_type::find(cur, rest, traits_type::newline())))
109     Вызывает cur_line_.append(cur, next - cur)
110     Записывает в cur значение next + 1
111     Если (!write_line(snk))
112       Возвращает static_cast<std::streamsize>(cur - s)
113   Иначе
114     Вызывает cur_line_.append(cur, rest)
115     Возвращает n
```

<a id="sym-1678127"></a>

## boost::iostreams::basic_line_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 121 · function

```
void boost::iostreams::basic_line_filter::close(Sink & snk,BOOST_IOS::openmode which)
```

AST · строки 121–138

```
123 Если ((flags_ & f_read) && which == BOOST_IOS::in)
124   Вызывает close_impl()
126 Если ((flags_ & f_write) && which == BOOST_IOS::out)
127   Защищённый блок — try
128     Если (!cur_line_.empty())
129       Вызывает write_line(snk)
130     Обработчик исключения — catch (...)
131       Защищённый блок — try
132         Вызывает close_impl()
133         Обработчик исключения — catch (...)
134       Выбрасывает исключение — throw;
136   Вызывает close_impl()
```

<a id="sym-1678128"></a>

## boost::iostreams::basic_line_filter::do_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 140 · prototype

```
string_type boost::iostreams::basic_line_filter::do_filter(const string_type & line)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1678129"></a>

## boost::iostreams::basic_line_filter::read_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 144 · function

```
std::streamsize boost::iostreams::basic_line_filter::read_line(char_type * s,std::streamsize n)
```

AST · строки 144–152

```
146 Объявляет — using namespace std;
147 Объявляет — std::streamsize result = (std::min) (n, static_cast<std::streamsize>(cur_line_.size()));
149 Вызывает traits_type::copy(s, cur_line_.data(), result)
150 Вызывает cur_line_.erase(0, result)
151 Возвращает result
```

<a id="sym-1678130"></a>

## boost::iostreams::basic_line_filter::next_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 157 · function

```
traits_type::int_type boost::iostreams::basic_line_filter::next_line(Source & src)
```

AST · строки 157–173

```
159 Объявляет — using namespace std;
160 Объявляет — typename traits_type::int_type c;
161 Цикл с условием — while ( traits_type::is_good(c = iostreams::get(src)) && c != traits_type::newline() )
164   Обновляет cur_line_ операцией += с traits_type::to_int_type(c)
166 Если (!traits_type::would_block(c))
167   Если (!cur_line_.empty() || c == traits_type::newline())
168     Записывает в cur_line_ значение do_filter(cur_line_)
169   Если (c == traits_type::newline() && (flags_ & f_suppress) == 0)
170     Обновляет cur_line_ операцией += с c
172 Возвращает c
```

<a id="sym-1678131"></a>

## boost::iostreams::basic_line_filter::write_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 178 · function

```
bool boost::iostreams::basic_line_filter::write_line(Sink & snk)
```

AST · строки 178–188

```
180 Объявляет — string_type line = do_filter(cur_line_);
181 Если ((flags_ & f_suppress) == 0)
182   Обновляет line операцией += с traits_type::newline()
183 Объявляет — std::streamsize amt = static_cast<std::streamsize>(line.size());
184 Объявляет — bool result = iostreams::write_if(snk, line.data(), amt) == amt;
185 Если (result)
186   Вызывает clear()
187 Возвращает result
```

<a id="sym-1678132"></a>

## boost::iostreams::basic_line_filter::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 190 · function

```
void boost::iostreams::basic_line_filter::close_impl()
```

AST · строки 190–194

```
192 Вызывает clear()
193 Обновляет flags_ операцией &= с f_suppress
```

<a id="sym-1678133"></a>

## boost::iostreams::basic_line_filter::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/line.hpp, строка 196 · function

```
void boost::iostreams::basic_line_filter::clear()
```

AST · строки 196–200

```
198 Вызывает cur_line_.erase()
199 Записывает в pos_ значение string_type::npos
```

<a id="sym-1678134"></a>

## boost::iostreams::lzma_params::lzma_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 90 · function

```
boost::iostreams::lzma_params::lzma_params(uint32_t level=lzma::default_compression,uint32_t threads=1)
```

AST · строки 90–93

```
91 Инициализирует — : level(level) , threads(threads)
93 Пустое тело функции.
```

<a id="sym-1678135"></a>

## boost::iostreams::lzma_error::lzma_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 105 · prototype

```
boost::iostreams::lzma_error::lzma_error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678136"></a>

## boost::iostreams::lzma_error::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 106 · function

```
int boost::iostreams::lzma_error::error() const
```

AST · строки 106–106

```
106 Возвращает error_
```

<a id="sym-1678137"></a>

## boost::iostreams::lzma_error::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 107 · prototype

```
void check boost::iostreams::lzma_error::BOOST_PREVENT_MACRO_SUBSTITUTION(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678138"></a>

## boost::iostreams::detail::lzma_allocator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 138 · prototype

```
boost::iostreams::detail::lzma_allocator::BOOST_STATIC_CONSTANT(bool,custom=(!is_same<std::allocator<char>,Base>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1678139"></a>

## boost::iostreams::detail::lzma_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 141 · prototype

```
void * boost::iostreams::detail::lzma_allocator::allocate(void * self,size_t items,size_t size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678164)

<a id="sym-1678140"></a>

## boost::iostreams::detail::lzma_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 142 · prototype

```
void boost::iostreams::detail::lzma_allocator::deallocate(void * self,void * address)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678165)

<a id="sym-1678141"></a>

## boost::iostreams::detail::lzma_base::lzma_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 149 · prototype

```
boost::iostreams::detail::lzma_base::lzma_base()
```

Вхождение вызова · строки 149–149

```
149 В теле другой функции вызывается lzma_base(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1678142"></a>

## boost::iostreams::detail::lzma_base::~lzma_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 150 · prototype

```
boost::iostreams::detail::lzma_base::~lzma_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678143"></a>

## boost::iostreams::detail::lzma_base::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 151 · function

```
void * boost::iostreams::detail::lzma_base::stream()
```

AST · строки 151–151

```
151 Возвращает stream_
```

<a id="sym-1678144"></a>

## boost::iostreams::detail::lzma_base::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 153 · function

```
void boost::iostreams::detail::lzma_base::init(const lzma_params & p,bool compress,lzma_allocator<Alloc> & zalloc)
```

AST · строки 153–162

```
157 Объявляет — bool custom = lzma_allocator<Alloc>::custom;
158 Вызывает do_init( p, compress, custom ? lzma_allocator<Alloc>::allocate : 0, custom ? lzma_allocator<Alloc>::deallocate : 0, &zalloc )
```

<a id="sym-1678145"></a>

## boost::iostreams::detail::lzma_base::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 163 · prototype

```
void boost::iostreams::detail::lzma_base::before(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678146"></a>

## boost::iostreams::detail::lzma_base::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 165 · prototype

```
void boost::iostreams::detail::lzma_base::after(const char * & src_begin,char * & dest_begin,bool compress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678147"></a>

## boost::iostreams::detail::lzma_base::deflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 167 · prototype

```
int boost::iostreams::detail::lzma_base::deflate(int action)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678148"></a>

## boost::iostreams::detail::lzma_base::inflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 168 · prototype

```
int boost::iostreams::detail::lzma_base::inflate(int action)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678149"></a>

## boost::iostreams::detail::lzma_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 169 · prototype

```
void boost::iostreams::detail::lzma_base::reset(bool compress,bool realloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678150"></a>

## boost::iostreams::detail::lzma_base::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 171 · prototype

```
void boost::iostreams::detail::lzma_base::do_init(const lzma_params & p,bool compress,lzma::alloc_func,lzma::free_func,void * derived)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 158](symbols-1679.md#sym-1678144)

<a id="sym-1678151"></a>

## boost::iostreams::detail::lzma_base::init_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 175 · prototype

```
void boost::iostreams::detail::lzma_base::init_stream(bool compress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678152"></a>

## boost::iostreams::detail::lzma_compressor_impl::lzma_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 189 · prototype

```
boost::iostreams::detail::lzma_compressor_impl::lzma_compressor_impl(const lzma_params &=lzma_params ())
```

[Разбор связанной реализации](symbols-1679.md#sym-1678166)

<a id="sym-1678153"></a>

## boost::iostreams::detail::lzma_compressor_impl::~lzma_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 190 · prototype

```
boost::iostreams::detail::lzma_compressor_impl::~lzma_compressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678167)

<a id="sym-1678154"></a>

## boost::iostreams::detail::lzma_compressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 191 · prototype

```
bool boost::iostreams::detail::lzma_compressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678168)

<a id="sym-1678155"></a>

## boost::iostreams::detail::lzma_compressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 193 · prototype

```
void boost::iostreams::detail::lzma_compressor_impl::close()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678169)

<a id="sym-1678156"></a>

## boost::iostreams::detail::lzma_decompressor_impl::lzma_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 204 · prototype

```
boost::iostreams::detail::lzma_decompressor_impl::lzma_decompressor_impl(const lzma_params &)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678170)

<a id="sym-1678157"></a>

## boost::iostreams::detail::lzma_decompressor_impl::lzma_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 205 · prototype

```
boost::iostreams::detail::lzma_decompressor_impl::lzma_decompressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678172)

<a id="sym-1678158"></a>

## boost::iostreams::detail::lzma_decompressor_impl::~lzma_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 206 · prototype

```
boost::iostreams::detail::lzma_decompressor_impl::~lzma_decompressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678171)

<a id="sym-1678159"></a>

## boost::iostreams::detail::lzma_decompressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 207 · prototype

```
bool boost::iostreams::detail::lzma_decompressor_impl::filter(const char * & begin_in,const char * end_in,char * & begin_out,char * end_out,bool flush)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678173)

<a id="sym-1678160"></a>

## boost::iostreams::detail::lzma_decompressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 209 · prototype

```
void boost::iostreams::detail::lzma_decompressor_impl::close()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678174)

<a id="sym-1678161"></a>

## boost::iostreams::basic_lzma_compressor::basic_lzma_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 229 · prototype

```
boost::iostreams::basic_lzma_compressor::basic_lzma_compressor(const lzma_params &=lzma_params (),std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678175)

<a id="sym-1678162"></a>

## boost::iostreams::basic_lzma_decompressor::basic_lzma_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 251 · prototype

```
boost::iostreams::basic_lzma_decompressor::basic_lzma_decompressor(std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678176)

<a id="sym-1678163"></a>

## boost::iostreams::basic_lzma_decompressor::basic_lzma_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 252 · prototype

```
boost::iostreams::basic_lzma_decompressor::basic_lzma_decompressor(const lzma_params & p,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678177)

<a id="sym-1678164"></a>

## boost::iostreams::detail::lzma_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 266 · function

```
void * boost::iostreams::detail::lzma_allocator::allocate(void * self,size_t items,size_t size)
```

AST с фрагментами · строки 266–279

```
269 Объявляет — size_type len = items * size;
270 Объявляет — char* ptr = static_cast<allocator_type*>(self)->allocate (len + sizeof(size_type) #if BOOST_WORKAROUND(BOOST_DINKUMWARE_STDLIB, == 1) , (char*)0 #endif );
277 Записывает в *reinterpret_cast<size_type*>(ptr) значение len
278 Возвращает ptr + sizeof(size_type)
```

<a id="sym-1678165"></a>

## boost::iostreams::detail::lzma_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 282 · function

```
void boost::iostreams::detail::lzma_allocator::deallocate(void * self,void * address)
```

AST · строки 282–287

```
284 Объявляет — char* ptr = reinterpret_cast<char*>(address) - sizeof(size_type);
285 Объявляет — size_type len = *reinterpret_cast<size_type*>(ptr) + sizeof(size_type);
286 Вызывает static_cast<allocator_type*>(self)->deallocate(ptr, len)
```

<a id="sym-1678166"></a>

## boost::iostreams::detail::lzma_compressor_impl::lzma_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 292 · function

```
boost::iostreams::detail::lzma_compressor_impl::lzma_compressor_impl(const lzma_params & p)
```

AST · строки 292–293

```
293 Вызывает init(p, true, static_cast<lzma_allocator<Alloc>&>(*this))
```

<a id="sym-1678167"></a>

## boost::iostreams::detail::lzma_compressor_impl::~lzma_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 296 · function

```
boost::iostreams::detail::lzma_compressor_impl::~lzma_compressor_impl()
```

Передаёт управление reset с аргументами true, false. Сам вызов записан как отдельная инструкция.

AST · строки 296–297

```
297 Вызывает reset(true, false)
```

<a id="sym-1678168"></a>

## boost::iostreams::detail::lzma_compressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 300 · function

```
bool boost::iostreams::detail::lzma_compressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

AST · строки 300–309

```
304 Вызывает before(src_begin, src_end, dest_begin, dest_end)
305 Объявляет — int result = deflate(flush ? lzma::finish : lzma::run);
306 Вызывает after(src_begin, dest_begin, true)
307 Объявляет — lzma_error::check BOOST_PREVENT_MACRO_SUBSTITUTION(result);
308 Возвращает result != lzma::stream_end
```

<a id="sym-1678169"></a>

## boost::iostreams::detail::lzma_compressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 312 · function

```
void boost::iostreams::detail::lzma_compressor_impl::close()
```

Передаёт управление reset с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 312–312

```
312 Вызывает reset(true, true)
```

<a id="sym-1678170"></a>

## boost::iostreams::detail::lzma_decompressor_impl::lzma_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 317 · function

```
boost::iostreams::detail::lzma_decompressor_impl::lzma_decompressor_impl(const lzma_params & p)
```

AST · строки 317–318

```
318 Вызывает init(p, false, static_cast<lzma_allocator<Alloc>&>(*this))
```

<a id="sym-1678171"></a>

## boost::iostreams::detail::lzma_decompressor_impl::~lzma_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 321 · function

```
boost::iostreams::detail::lzma_decompressor_impl::~lzma_decompressor_impl()
```

Передаёт управление reset с аргументами false, false. Сам вызов записан как отдельная инструкция.

AST · строки 321–322

```
322 Вызывает reset(false, false)
```

<a id="sym-1678172"></a>

## boost::iostreams::detail::lzma_decompressor_impl::lzma_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 325 · function

```
boost::iostreams::detail::lzma_decompressor_impl::lzma_decompressor_impl()
```

AST · строки 325–329

```
327 Объявляет — lzma_params p;
328 Вызывает init(p, false, static_cast<lzma_allocator<Alloc>&>(*this))
```

<a id="sym-1678173"></a>

## boost::iostreams::detail::lzma_decompressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 332 · function

```
bool boost::iostreams::detail::lzma_decompressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

AST · строки 332–341

```
336 Вызывает before(src_begin, src_end, dest_begin, dest_end)
337 Объявляет — int result = inflate(flush ? lzma::finish : lzma::run);
338 Вызывает after(src_begin, dest_begin, false)
339 Объявляет — lzma_error::check BOOST_PREVENT_MACRO_SUBSTITUTION(result);
340 Возвращает result != lzma::stream_end
```

<a id="sym-1678174"></a>

## boost::iostreams::detail::lzma_decompressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 344 · function

```
void boost::iostreams::detail::lzma_decompressor_impl::close()
```

Передаёт управление reset с аргументами false, true. Сам вызов записан как отдельная инструкция.

AST · строки 344–344

```
344 Вызывает reset(false, true)
```

<a id="sym-1678175"></a>

## boost::iostreams::basic_lzma_compressor::basic_lzma_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 351 · function

```
boost::iostreams::basic_lzma_compressor::basic_lzma_compressor(const lzma_params & p,std::streamsize buffer_size)
```

AST · строки 351–353

```
353 Инициализирует — : base_type(buffer_size, p)
353 Пустое тело функции.
```

<a id="sym-1678176"></a>

## boost::iostreams::basic_lzma_decompressor::basic_lzma_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 358 · function

```
boost::iostreams::basic_lzma_decompressor::basic_lzma_decompressor(std::streamsize buffer_size)
```

AST · строки 358–360

```
360 Инициализирует — : base_type(buffer_size)
360 Пустое тело функции.
```

<a id="sym-1678177"></a>

## boost::iostreams::basic_lzma_decompressor::basic_lzma_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/lzma.hpp, строка 363 · function

```
boost::iostreams::basic_lzma_decompressor::basic_lzma_decompressor(const lzma_params & p,std::streamsize buffer_size)
```

AST · строки 363–365

```
365 Инициализирует — : base_type(buffer_size, p)
365 Пустое тело функции.
```

<a id="sym-1678178"></a>

## boost::iostreams::detail::newline_base::is_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 64 · function

```
bool boost::iostreams::detail::newline_base::is_posix() const
```

AST · строки 64–67

```
66 Возвращает !is_mixed() && (flags_ & newline::posix) != 0
```

<a id="sym-1678179"></a>

## boost::iostreams::detail::newline_base::is_dos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 68 · function

```
bool boost::iostreams::detail::newline_base::is_dos() const
```

AST · строки 68–71

```
70 Возвращает !is_mixed() && (flags_ & newline::dos) != 0
```

<a id="sym-1678180"></a>

## boost::iostreams::detail::newline_base::is_mac

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 72 · function

```
bool boost::iostreams::detail::newline_base::is_mac() const
```

AST · строки 72–75

```
74 Возвращает !is_mixed() && (flags_ & newline::mac) != 0
```

<a id="sym-1678181"></a>

## boost::iostreams::detail::newline_base::is_mixed_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 76 · function

```
bool boost::iostreams::detail::newline_base::is_mixed_posix() const
```

AST · строки 76–76

```
76 Возвращает (flags_ & newline::posix) != 0
```

<a id="sym-1678182"></a>

## boost::iostreams::detail::newline_base::is_mixed_dos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 77 · function

```
bool boost::iostreams::detail::newline_base::is_mixed_dos() const
```

AST · строки 77–77

```
77 Возвращает (flags_ & newline::dos) != 0
```

<a id="sym-1678183"></a>

## boost::iostreams::detail::newline_base::is_mixed_mac

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 78 · function

```
bool boost::iostreams::detail::newline_base::is_mixed_mac() const
```

AST · строки 78–78

```
78 Возвращает (flags_ & newline::mac) != 0
```

<a id="sym-1678184"></a>

## boost::iostreams::detail::newline_base::is_mixed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 79 · function

```
bool boost::iostreams::detail::newline_base::is_mixed() const
```

AST · строки 79–90

```
81 Объявляет — int platform = (flags_ & newline::posix) != 0 ? newline::posix : (flags_ & newline::dos) != 0 ? newline::dos : (flags_ & newline::mac) != 0 ? newline::mac : 0;
89 Возвращает (flags_ & ~platform & newline::platform_mask) != 0
```

<a id="sym-1678185"></a>

## boost::iostreams::detail::newline_base::has_final_newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 91 · function

```
bool boost::iostreams::detail::newline_base::has_final_newline() const
```

AST · строки 91–94

```
93 Возвращает (flags_ & newline::final_newline) != 0
```

<a id="sym-1678186"></a>

## boost::iostreams::detail::newline_base::newline_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 96 · function

```
boost::iostreams::detail::newline_base::newline_base(int flags)
```

AST · строки 96–96

```
96 Инициализирует — : flags_(flags)
96 Пустое тело функции.
```

<a id="sym-1678187"></a>

## boost::iostreams::newline_error::newline_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 107 · function

```
boost::iostreams::newline_error::newline_error(int flags)
```

AST · строки 107–110

```
108 Инициализирует — : BOOST_IOSTREAMS_FAILURE("bad line endings"), detail::newline_base(flags)
110 Пустое тело функции.
```

<a id="sym-1678188"></a>

## boost::iostreams::newline_filter::newline_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 122 · function

```
boost::iostreams::newline_filter::newline_filter(int target)
```

AST · строки 122–130

```
122 Инициализирует — : flags_(target)
124 Если ( target != iostreams::newline::posix && target != iostreams::newline::dos && target != iostreams::newline::mac )
128   Вызывает boost::throw_exception(std::logic_error("bad flags"))
```

<a id="sym-1678189"></a>

## boost::iostreams::newline_filter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 133 · function

```
int boost::iostreams::newline_filter::get(Source & src)
```

AST · строки 133–182

```
135 Объявляет — using iostreams::newline::CR;
136 Объявляет — using iostreams::newline::LF;
138 Вызывает BOOST_ASSERT((flags_ & f_write) == 0)
139 Обновляет flags_ операцией |= с f_read
141 Если (flags_ & (f_has_LF | f_has_EOF))
142   Если (flags_ & f_has_LF)
143     Возвращает newline()
144   Иначе
145     Возвращает EOF
148 Объявляет — int c = (flags_ & f_has_CR) == 0 ? iostreams::get(src) : CR;
153 Если (c == WOULD_BLOCK )
154   Возвращает WOULD_BLOCK
156 Если (c == CR)
157   Обновляет flags_ операцией |= с f_has_CR
159   Объявляет — int d = iostreams::get(src);
160   Если (d == WOULD_BLOCK)
161     Возвращает WOULD_BLOCK
163   Если (d == LF)
164     Обновляет flags_ операцией &= с ~f_has_CR
165     Возвращает newline()
168   Если (d == EOF)
169     Обновляет flags_ операцией |= с f_has_EOF
170   Иначе
171     Вызывает iostreams::putback(src, d)
174   Обновляет flags_ операцией &= с ~f_has_CR
175   Возвращает newline()
178 Если (c == LF)
179   Возвращает newline()
181 Возвращает c
```

<a id="sym-1678190"></a>

## boost::iostreams::newline_filter::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 185 · function

```
bool boost::iostreams::newline_filter::put(Sink & dest,char c)
```

AST · строки 185–212

```
187 Объявляет — using iostreams::newline::CR;
188 Объявляет — using iostreams::newline::LF;
190 Вызывает BOOST_ASSERT((flags_ & f_read) == 0)
191 Обновляет flags_ операцией |= с f_write
193 Если ((flags_ & f_has_LF) != 0)
194   Возвращает c == LF ? newline(dest) : newline(dest) && this->put(dest, c)
198 Если (c == LF)
199   Возвращает newline(dest)
201 Если ((flags_ & f_has_CR) != 0)
202   Возвращает newline(dest) ? this->put(dest, c) : false
206 Если (c == CR)
207   Обновляет flags_ операцией |= с f_has_CR
208   Возвращает true
211 Возвращает iostreams::put(dest, c)
```

<a id="sym-1678191"></a>

## boost::iostreams::newline_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 215 · function

```
void boost::iostreams::newline_filter::close(Sink & dest,BOOST_IOS::openmode)
```

AST · строки 215–220

```
217 Если ((flags_ & f_write) != 0 && (flags_ & f_has_CR) != 0)
218   Вызывает newline_if_sink(dest)
219 Обновляет flags_ операцией &= с ~f_has_LF
```

<a id="sym-1678192"></a>

## boost::iostreams::newline_filter::newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 224 · function

```
int boost::iostreams::newline_filter::newline()
```

AST · строки 224–244

```
226 Объявляет — using iostreams::newline::CR;
227 Объявляет — using iostreams::newline::LF;
229 Выбор ветви — switch (flags_ & iostreams::newline::platform_mask)
230   Ветка iostreams::newline::posix
231     Возвращает LF
232   Ветка iostreams::newline::mac
233     Возвращает CR
234   Ветка iostreams::newline::dos
235     Если (flags_ & f_has_LF)
236       Обновляет flags_ операцией &= с ~f_has_LF
237       Возвращает LF
238     Иначе
239       Обновляет flags_ операцией |= с f_has_LF
240       Возвращает CR
243 Возвращает BOOST_IOSTREAMS_ASSERT_UNREACHABLE(0)
```

<a id="sym-1678193"></a>

## boost::iostreams::newline_filter::newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 248 · function

```
bool boost::iostreams::newline_filter::newline(Sink & dest)
```

AST · строки 248–276

```
250 Объявляет — using iostreams::newline::CR;
251 Объявляет — using iostreams::newline::LF;
253 Объявляет — bool success = false;
254 Выбор ветви — switch (flags_ & iostreams::newline::platform_mask)
255   Ветка iostreams::newline::posix
256     Записывает в success значение boost::iostreams::put(dest, LF)
257     Выходит из ближайшего цикла или switch — break;
258   Ветка iostreams::newline::mac
259     Записывает в success значение boost::iostreams::put(dest, CR)
260     Выходит из ближайшего цикла или switch — break;
261   Ветка iostreams::newline::dos
262     Если ((flags_ & f_has_LF) != 0)
263       Записывает в success значение boost::iostreams::put(dest, LF)
264       Если (success)
265         Обновляет flags_ операцией &= с ~f_has_LF
266     Иначе
266       Если (boost::iostreams::put(dest, CR))
267         Записывает в success значение boost::iostreams::put(dest, LF)
268         Если (!success)
269           Обновляет flags_ операцией |= с f_has_LF
271     Выходит из ближайшего цикла или switch — break;
273 Если (success)
274   Обновляет flags_ операцией &= с ~f_has_CR
275 Возвращает success
```

<a id="sym-1678194"></a>

## boost::iostreams::newline_filter::newline_if_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 280 · function

```
void boost::iostreams::newline_filter::newline_if_sink(Device & dest)
```

AST · строки 280–284

```
282 Операция — typedef typename iostreams::category_of<Device>::type category;
283 Вызывает newline_if_sink(dest, is_convertible<category, output>())
```

<a id="sym-1678195"></a>

## boost::iostreams::newline_filter::newline_if_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 287 · function

```
void boost::iostreams::newline_filter::newline_if_sink(Sink & dest,mpl::true_)
```

Передаёт управление newline с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 287–287

```
287 Вызывает newline(dest)
```

<a id="sym-1678196"></a>

## boost::iostreams::newline_filter::newline_if_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 290 · function

```
void boost::iostreams::newline_filter::newline_if_sink(Source &,mpl::false_)
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-1678197"></a>

## boost::iostreams::newline_checker::newline_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 311 · function

```
boost::iostreams::newline_checker::newline_checker(int target=newline::mixed)
```

AST · строки 311–313

```
312 Инициализирует — : detail::newline_base(0), target_(target), open_(false)
313 Пустое тело функции.
```

<a id="sym-1678198"></a>

## boost::iostreams::newline_checker::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 315 · function

```
int boost::iostreams::newline_checker::get(Source & src)
```

AST · строки 315–361

```
317 Объявляет — using newline::CR;
318 Объявляет — using newline::LF;
320 Если (!open_)
321   Записывает в open_ значение true
322   Вложенное определение — source() = 0;
325 Объявляет — int c;
326 Если ((c = iostreams::get(src)) == WOULD_BLOCK)
327   Возвращает WOULD_BLOCK
330 Если (c != EOF)
331   Обновляет source() операцией &= с ~f_line_complete
332 Если ((source() & f_has_CR) != 0)
333   Если (c == LF)
334     Обновляет source() операцией |= с newline::dos
335     Обновляет source() операцией |= с f_line_complete
336   Иначе
337     Обновляет source() операцией |= с newline::mac
338     Если (c == EOF)
339       Обновляет source() операцией |= с f_line_complete
341 Иначе
341   Если (c == LF)
342     Обновляет source() операцией |= с newline::posix
343     Обновляет source() операцией |= с f_line_complete
345 Записывает в source() значение (source() & ~f_has_CR) | (c == CR ? f_has_CR : 0)
348 Если ( c == EOF && (target_ & newline::final_newline) != 0 && (source() & f_line_complete) == 0 )
352   Вызывает fail()
354 Если ( (target_ & newline::platform_mask) != 0 && (source() & ~target_ & newline::platform_mask) != 0 )
357   Вызывает fail()
360 Возвращает c
```

<a id="sym-1678199"></a>

## boost::iostreams::newline_checker::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 364 · function

```
bool boost::iostreams::newline_checker::put(Sink & dest,int c)
```

AST · строки 364–400

```
366 Объявляет — using iostreams::newline::CR;
367 Объявляет — using iostreams::newline::LF;
369 Если (!open_)
370   Записывает в open_ значение true
371   Вложенное определение — source() = 0;
374 Если (!iostreams::put(dest, c))
375   Возвращает false
378 Обновляет source() операцией &= с ~f_line_complete
379 Если ((source() & f_has_CR) != 0)
380   Если (c == LF)
381     Обновляет source() операцией |= с newline::dos
382     Обновляет source() операцией |= с f_line_complete
383   Иначе
384     Обновляет source() операцией |= с newline::mac
386 Иначе
386   Если (c == LF)
387     Обновляет source() операцией |= с newline::posix
388     Обновляет source() операцией |= с f_line_complete
390 Записывает в source() значение (source() & ~f_has_CR) | (c == CR ? f_has_CR : 0)
393 Если ( (target_ & newline::platform_mask) != 0 && (source() & ~target_ & newline::platform_mask) != 0 )
396   Вызывает fail()
399 Возвращает true
```

<a id="sym-1678200"></a>

## boost::iostreams::newline_checker::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 403 · function

```
void boost::iostreams::newline_checker::close(Sink &,BOOST_IOS::openmode)
```

AST · строки 403–423

```
405 Объявляет — using iostreams::newline::final_newline;
408 Если ( (source() & f_has_CR) != 0 || (source() & f_line_complete) != 0 )
411   Обновляет source() операцией |= с final_newline
415 Обновляет source() операцией &= с ~(f_has_CR | f_line_complete)
418 Если ( (target_ & final_newline) != 0 && (source() & final_newline) == 0 )
421   Вызывает fail()
```

<a id="sym-1678201"></a>

## boost::iostreams::newline_checker::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 425 · function

```
void boost::iostreams::newline_checker::fail()
```

AST · строки 425–425

```
425 Вызывает boost::throw_exception(newline_error(source()))
```

<a id="sym-1678202"></a>

## boost::iostreams::newline_checker::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 426 · function

```
int & boost::iostreams::newline_checker::source()
```

Границы Ctags · строки 426–426

```
426 Возвращает flags_
```

<a id="sym-1678203"></a>

## boost::iostreams::newline_checker::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/newline.hpp, строка 427 · function

```
int boost::iostreams::newline_checker::source() const
```

AST · строки 427–427

```
427 Возвращает flags_
```

<a id="sym-1678204"></a>

## boost::iostreams::basic_regex_filter::basic_regex_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/regex.hpp, строка 38 · function

```
boost::iostreams::basic_regex_filter::basic_regex_filter(const regex_type & re,const formatter & replace,flag_type flags=regex_constants::match_default)
```

AST · строки 38–41

```
41 Инициализирует — : re_(re), replace_(replace), flags_(flags)
41 Пустое тело функции.
```

<a id="sym-1678205"></a>

## boost::iostreams::basic_regex_filter::basic_regex_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/regex.hpp, строка 42 · function

```
boost::iostreams::basic_regex_filter::basic_regex_filter(const regex_type & re,const string_type & fmt,flag_type flags=regex_constants::match_default,flag_type fmt_flags=regex_constants::format_default)
```

AST · строки 42–46

```
46 Инициализирует — : re_(re), replace_(simple_formatter(fmt, fmt_flags)), flags_(flags)
46 Пустое тело функции.
```

<a id="sym-1678206"></a>

## boost::iostreams::basic_regex_filter::basic_regex_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/regex.hpp, строка 47 · function

```
boost::iostreams::basic_regex_filter::basic_regex_filter(const regex_type & re,const char_type * fmt,flag_type flags=regex_constants::match_default,flag_type fmt_flags=regex_constants::format_default)
```

AST · строки 47–51

```
51 Инициализирует — : re_(re), replace_(simple_formatter(fmt, fmt_flags)), flags_(flags)
51 Пустое тело функции.
```

<a id="sym-1678207"></a>

## boost::iostreams::basic_regex_filter::do_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/regex.hpp, строка 54 · function

```
void boost::iostreams::basic_regex_filter::do_filter(const vector_type & src,vector_type & dest)
```

AST · строки 54–77

```
56 Операция — typedef regex_iterator<const Ch*, Ch, Tr> iterator;
57 Если (src.empty())
58   Завершает вызов без значения
59 Объявляет — iterator first(&src[0], &src[0] + src.size(), re_, flags_);
60 Объявляет — iterator last;
61 Объявляет — const Ch* suffix = 0;
62 Цикл — for (; first != last; ++first)
63   Вызывает dest.insert( dest.end(), first->prefix().first, first->prefix().second )
66   Объявляет — string_type replacement = replace_(*first);
67   Вызывает dest.insert( dest.end(), replacement.begin(), replacement.end() )
70   Записывает в suffix значение first->suffix().first
72 Если (suffix)
73   Вызывает dest.insert(dest.end(), suffix, &src[0] + src.size())
74 Иначе
75   Вызывает dest.insert(dest.end(), &src[0], &src[0] + src.size())
```

<a id="sym-1678208"></a>

## boost::iostreams::basic_regex_filter::simple_formatter::simple_formatter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/regex.hpp, строка 79 · function

```
boost::iostreams::basic_regex_filter::simple_formatter::simple_formatter(const string_type & fmt,flag_type fmt_flags)
```

AST · строки 79–80

```
80 Инициализирует — : fmt_(fmt), fmt_flags_(fmt_flags)
80 Пустое тело функции.
```

<a id="sym-1678209"></a>

## boost::iostreams::basic_regex_filter::simple_formatter::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/regex.hpp, строка 81 · function

```
string_type boost::iostreams::basic_regex_filter::simple_formatter::operator () (const match_type & match) const
```

Возвращает результат match.format с аргументами fmt_, fmt_flags_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–82

```
82 Возвращает match.format(fmt_, fmt_flags_)
```

<a id="sym-1678210"></a>

## boost::iostreams::basic_stdio_filter::standard_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 44 · function

```
std::istream & boost::iostreams::basic_stdio_filter::standard_input(char *)
```

Границы Ctags · строки 44–44

```
44 Возвращает std::cin
```

<a id="sym-1678211"></a>

## boost::iostreams::basic_stdio_filter::standard_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 45 · function

```
std::ostream & boost::iostreams::basic_stdio_filter::standard_output(char *)
```

Границы Ctags · строки 45–45

```
45 Возвращает std::cout
```

<a id="sym-1678212"></a>

## boost::iostreams::basic_stdio_filter::standard_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 47 · function

```
std::wistream & boost::iostreams::basic_stdio_filter::standard_input(wchar_t *)
```

Границы Ctags · строки 47–47

```
47 Возвращает std::wcin
```

<a id="sym-1678213"></a>

## boost::iostreams::basic_stdio_filter::standard_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 48 · function

```
std::wostream & boost::iostreams::basic_stdio_filter::standard_output(wchar_t *)
```

Границы Ctags · строки 48–48

```
48 Возвращает std::wcout
```

<a id="sym-1678214"></a>

## boost::iostreams::basic_stdio_filter::scoped_redirector::scoped_redirector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 55 · function

```
boost::iostreams::basic_stdio_filter::scoped_redirector::scoped_redirector(ios_type & ios,streambuf_type * newbuf)
```

AST · строки 55–58

```
57 Инициализирует — : ios_(ios), old_(ios.rdbuf(newbuf))
58 Пустое тело функции.
```

<a id="sym-1678215"></a>

## boost::iostreams::basic_stdio_filter::scoped_redirector::~scoped_redirector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 59 · function

```
boost::iostreams::basic_stdio_filter::scoped_redirector::~scoped_redirector()
```

Передаёт управление ios_.rdbuf с аргументами old_. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает ios_.rdbuf(old_)
```

<a id="sym-1678216"></a>

## boost::iostreams::basic_stdio_filter::scoped_redirector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 60 · prototype

```
scoped_redirector & boost::iostreams::basic_stdio_filter::scoped_redirector::operator =(const scoped_redirector &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678217"></a>

## boost::iostreams::basic_stdio_filter::do_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 65 · prototype

```
void boost::iostreams::basic_stdio_filter::do_filter()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1678218"></a>

## boost::iostreams::basic_stdio_filter::do_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/stdio.hpp, строка 66 · function

```
void boost::iostreams::basic_stdio_filter::do_filter(const vector_type & src,vector_type & dest)
```

AST · строки 66–75

```
68 Объявляет — stream_buffer< basic_array_source<Ch> > srcbuf(&src[0], &src[0] + src.size());
70 Объявляет — stream_buffer< back_insert_device<vector_type> > destbuf(iostreams::back_inserter(dest));
72 Объявляет — scoped_redirector redirect_input(standard_input((Ch*)0), &srcbuf);
73 Объявляет — scoped_redirector redirect_output(standard_output((Ch*)0), &destbuf);
74 Вызывает do_filter()
```

<a id="sym-1678219"></a>

## boost::iostreams::symmetric_filter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 100 · function

```
std::streamsize boost::iostreams::symmetric_filter::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 100–138

```
102 Объявляет — using namespace std;
103 Если (!(state() & f_read))
104   Вызывает begin_read()
106 Объявляет — buffer_type& buf = pimpl_->buf_;
107 Объявляет — int status = (state() & f_eof) != 0 ? f_eof : f_good;
108 Объявляет — char_type *next_s = s, *end_s = s + n;
110 Цикл с условием — while (true)
114   Объявляет — bool flush = status == f_eof;
115   Если (buf.ptr() != buf.eptr() || flush)
116     Объявляет — const char_type* next = buf.ptr();
117     Объявляет — bool done = !filter().filter(next, buf.eptr(), next_s, end_s, flush);
119     Записывает в buf.ptr() значение buf.data() + (next - buf.data())
120     Если (done)
121       Возвращает detail::check_eof( static_cast<std::streamsize>(next_s - s) )
128   Если ( (status == f_would_block && buf.ptr() == buf.eptr()) || next_s == end_s )
131     Возвращает static_cast<std::streamsize>(next_s - s)
135   Если (status == f_good)
136     Записывает в status значение fill(src)
```

<a id="sym-1678220"></a>

## boost::iostreams::symmetric_filter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 141 · function

```
std::streamsize boost::iostreams::symmetric_filter::write(Sink & snk,const char_type * s,std::streamsize n)
```

AST · строки 141–157

```
143 Если (!(state() & f_write))
144   Вызывает begin_write()
146 Объявляет — buffer_type& buf = pimpl_->buf_;
147 Объявляет — const char_type *next_s, *end_s;
148 Цикл — for (next_s = s, end_s = s + n; next_s != end_s; )
149   Если (buf.ptr() == buf.eptr() && !flush(snk))
150     Выходит из ближайшего цикла или switch — break;
151   Если (!filter().filter(next_s, end_s, buf.ptr(), buf.eptr(), false))
152     Вызывает flush(snk)
153     Выходит из ближайшего цикла или switch — break;
156 Возвращает static_cast<std::streamsize>(next_s - s)
```

<a id="sym-1678221"></a>

## boost::iostreams::symmetric_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 160 · function

```
void boost::iostreams::symmetric_filter::close(Sink & snk,BOOST_IOS::openmode mode)
```

AST · строки 160–187

```
162 Если (mode == BOOST_IOS::out)
164   Если (!(state() & f_write))
165     Вызывает begin_write()
168   Защищённый блок — try
169     Объявляет — buffer_type& buf = pimpl_->buf_;
170     Объявляет — char_type dummy;
171     Объявляет — const char_type* end = &dummy;
172     Объявляет — bool again = true;
173     Цикл с условием — while (again)
174       Если (buf.ptr() != buf.eptr())
175         Записывает в again значение filter().filter( end, end, buf.ptr(), buf.eptr(), true )
177       Вызывает flush(snk)
179     Обработчик исключения — catch (...)
180       Защищённый блок — try
180         Вызывает close_impl()
180         Обработчик исключения — catch (...)
181       Выбрасывает исключение — throw;
183   Вызывает close_impl()
184 Иначе
185   Вызывает close_impl()
```

<a id="sym-1678222"></a>

## boost::iostreams::symmetric_filter::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 188 · function

```
SymmetricFilter & boost::iostreams::symmetric_filter::filter()
```

Границы Ctags · строки 188–188

```
188 Возвращает *pimpl_
```

<a id="sym-1678223"></a>

## boost::iostreams::symmetric_filter::unconsumed_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 189 · prototype

```
string_type boost::iostreams::symmetric_filter::unconsumed_input() const
```

[Разбор связанной реализации](symbols-1679.md#sym-1678237)

<a id="sym-1678224"></a>

## boost::iostreams::symmetric_filter::buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 197 · function

```
buffer_type & boost::iostreams::symmetric_filter::buf()
```

Границы Ctags · строки 197–197

```
197 Возвращает pimpl_->buf_
```

<a id="sym-1678225"></a>

## boost::iostreams::symmetric_filter::buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 198 · function

```
const buffer_type & boost::iostreams::symmetric_filter::buf() const
```

Границы Ctags · строки 198–198

```
198 Возвращает pimpl_->buf_
```

<a id="sym-1678226"></a>

## boost::iostreams::symmetric_filter::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 199 · function

```
int & boost::iostreams::symmetric_filter::state()
```

Границы Ctags · строки 199–199

```
199 Возвращает pimpl_->state_
```

<a id="sym-1678227"></a>

## boost::iostreams::symmetric_filter::begin_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 200 · prototype

```
void boost::iostreams::symmetric_filter::begin_read()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 104](symbols-1679.md#sym-1678219)

<a id="sym-1678228"></a>

## boost::iostreams::symmetric_filter::begin_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 201 · prototype

```
void boost::iostreams::symmetric_filter::begin_write()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678235)

<a id="sym-1678229"></a>

## boost::iostreams::symmetric_filter::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 204 · function

```
int boost::iostreams::symmetric_filter::fill(Source & src)
```

AST · строки 204–213

```
206 Объявляет — std::streamsize amt = iostreams::read(src, buf().data(), buf().size());
207 Если (amt == -1)
208   Обновляет state() операцией |= с f_eof
209   Возвращает f_eof
211 Вызывает buf().set(0, amt)
212 Возвращает amt != 0 ? f_good : f_would_block
```

<a id="sym-1678230"></a>

## boost::iostreams::symmetric_filter::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 218 · function

```
bool boost::iostreams::symmetric_filter::flush(Sink & snk)
```

AST · строки 218–223

```
220 Операция — typedef typename iostreams::category_of<Sink>::type category;
221 Операция — typedef is_convertible<category, output> can_write;
222 Возвращает flush(snk, can_write())
```

<a id="sym-1678231"></a>

## boost::iostreams::symmetric_filter::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 226 · function

```
bool boost::iostreams::symmetric_filter::flush(Sink & snk,mpl::true_)
```

AST · строки 226–236

```
228 Объявляет — std::streamsize amt = static_cast<std::streamsize>(buf().ptr() - buf().data());
230 Объявляет — std::streamsize result = boost::iostreams::write(snk, buf().data(), amt);
232 Если (result < amt && result > 0)
233   Вызывает traits_type::move(buf().data(), buf().data() + result, amt - result)
234 Вызывает buf().set(amt - result, buf().size())
235 Возвращает result != 0
```

<a id="sym-1678232"></a>

## boost::iostreams::symmetric_filter::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 239 · function

```
bool boost::iostreams::symmetric_filter::flush(Sink &,mpl::false_)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 239–239

```
239 Возвращает true
```

<a id="sym-1678233"></a>

## boost::iostreams::symmetric_filter::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 241 · prototype

```
void boost::iostreams::symmetric_filter::close_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678236)

<a id="sym-1678234"></a>

## boost::iostreams::symmetric_filter::begin_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 277 · function

```
BOOST_IOSTREAMS_PIPABLE (symmetric_filter,2)void boost::iostreams::symmetric_filter::begin_read()
```

AST · строки 277–282

```
279 Вызывает BOOST_ASSERT(!(state() & f_write))
280 Обновляет state() операцией |= с f_read
281 Вызывает buf().set(0, 0)
```

<a id="sym-1678235"></a>

## boost::iostreams::symmetric_filter::begin_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 285 · function

```
void boost::iostreams::symmetric_filter::begin_write()
```

AST · строки 285–290

```
287 Вызывает BOOST_ASSERT(!(state() & f_read))
288 Обновляет state() операцией |= с f_write
289 Вызывает buf().set(0, buf().size())
```

<a id="sym-1678236"></a>

## boost::iostreams::symmetric_filter::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 293 · function

```
void boost::iostreams::symmetric_filter::close_impl()
```

AST · строки 293–298

```
295 Вложенное определение — state() = 0;
296 Вызывает buf().set(0, 0)
297 Вызывает filter().close()
```

<a id="sym-1678237"></a>

## boost::iostreams::symmetric_filter::unconsumed_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/symmetric.hpp, строка 302 · function

```
symmetric_filter<SymmetricFilter,Alloc>::string_type boost::iostreams::symmetric_filter::unconsumed_input() const
```

AST · строки 302–303

```
303 Возвращает string_type(buf().ptr(), buf().eptr())
```

<a id="sym-1678238"></a>

## boost::iostreams::rand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 70 · function

```
std::streamsize boost::iostreams::rand(std::streamsize inc)
```

AST · строки 70–75

```
72 Объявляет — static rand48 random_gen;
73 Объявляет — static uniform_smallint<int> random_dist(0, static_cast<int>(inc));
74 Возвращает random_dist(random_gen)
```

<a id="sym-1678239"></a>

## boost::iostreams::rand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 77 · function

```
std::streamsize boost::iostreams::rand(std::streamsize inc)
```

AST · строки 77–80

```
79 Возвращает (std::rand() * inc + 1) / RAND_MAX
```

<a id="sym-1678240"></a>

## boost::iostreams::non_blocking_source::non_blocking_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 90 · function

```
boost::iostreams::non_blocking_source::non_blocking_source(const std::string & data,std::streamsize inc=default_increment)
```

AST · строки 90–93

```
92 Инициализирует — : data_(data), inc_(inc), pos_(0)
93 Пустое тело функции.
```

<a id="sym-1678241"></a>

## boost::iostreams::non_blocking_source::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 94 · function

```
std::streamsize boost::iostreams::non_blocking_source::read(char * s,std::streamsize n)
```

AST · строки 94–106

```
96 Объявляет — using namespace std;
97 Если (pos_ == static_cast<streamsize>(data_.size()))
98   Возвращает -1
99 Объявляет — streamsize avail = (std::min) (n, static_cast<streamsize>(data_.size() - pos_));
101 Объявляет — streamsize amt = (std::min) (rand(inc_), avail);
102 Если (amt)
103   Вызывает memcpy(s, data_.c_str() + pos_, static_cast<size_t>(amt))
104 Обновляет pos_ операцией += с amt
105 Возвращает amt
```

<a id="sym-1678242"></a>

## boost::iostreams::non_blocking_source::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 108 · function

```
bool boost::iostreams::non_blocking_source::putback(char c)
```

AST · строки 108–115

```
110 Если (pos_ > 0)
111   Записывает в data_[static_cast<std::string::size_type>(--pos_)] значение c
112   Возвращает true
114 Возвращает false
```

<a id="sym-1678243"></a>

## boost::iostreams::non_blocking_sink::non_blocking_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 123 · function

```
boost::iostreams::non_blocking_sink::non_blocking_sink(std::string & dest,std::streamsize inc=default_increment)
```

AST · строки 123–126

```
125 Инициализирует — : dest_(dest), inc_(inc)
126 Пустое тело функции.
```

<a id="sym-1678244"></a>

## boost::iostreams::non_blocking_sink::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 127 · function

```
std::streamsize boost::iostreams::non_blocking_sink::write(const char * s,std::streamsize n)
```

AST · строки 127–132

```
129 Объявляет — std::streamsize amt = (std::min) (rand(inc_), n);
130 Вызывает dest_.insert(dest_.end(), s, s + amt)
131 Возвращает amt
```

<a id="sym-1678245"></a>

## boost::iostreams::non_blocking_sink::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 134 · prototype

```
non_blocking_sink & boost::iostreams::non_blocking_sink::operator =(const non_blocking_sink &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678246"></a>

## boost::iostreams::test_input_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 142 · function

```
bool boost::iostreams::test_input_filter(Filter filter,const std::string & input,const std::string & output,mpl::true_)
```

AST · строки 142–158

```
147 Цикл — for ( int inc = default_increment; inc < default_increment * 40; inc += default_increment )
151   Объявляет — non_blocking_source src(input, inc);
152   Объявляет — std::string dest;
153   Вызывает iostreams::copy(compose(filter, src), iostreams::back_inserter(dest))
154   Если (dest != output)
155     Возвращает false
157 Возвращает true
```

<a id="sym-1678247"></a>

## boost::iostreams::test_input_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 161 · function

```
bool boost::iostreams::test_input_filter(Filter filter,const Source1 & input,const Source2 & output,mpl::false_)
```

AST · строки 161–171

```
166 Объявляет — std::string in;
167 Объявляет — std::string out;
168 Вызывает iostreams::copy(input, iostreams::back_inserter(in))
169 Вызывает iostreams::copy(output, iostreams::back_inserter(out))
170 Возвращает test_input_filter(filter, in, out)
```

<a id="sym-1678248"></a>

## boost::iostreams::test_input_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 174 · function

```
bool boost::iostreams::test_input_filter(Filter filter,const Source1 & input,const Source2 & output)
```

AST · строки 174–181

```
179 Возвращает test_input_filter( filter, input, output, is_string<Source1>() )
```

<a id="sym-1678249"></a>

## boost::iostreams::test_output_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 186 · function

```
bool boost::iostreams::test_output_filter(Filter filter,const std::string & input,const std::string & output,mpl::true_)
```

AST · строки 186–202

```
191 Цикл — for ( int inc = default_increment; inc < default_increment * 40; inc += default_increment )
195   Объявляет — array_source src(input.data(), input.data() + input.size());
196   Объявляет — std::string dest;
197   Вызывает iostreams::copy(src, compose(filter, non_blocking_sink(dest, inc)))
198   Если (dest != output )
199     Возвращает false
201 Возвращает true
```

<a id="sym-1678250"></a>

## boost::iostreams::test_output_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 205 · function

```
bool boost::iostreams::test_output_filter(Filter filter,const Source1 & input,const Source2 & output,mpl::false_)
```

AST · строки 205–215

```
210 Объявляет — std::string in;
211 Объявляет — std::string out;
212 Вызывает iostreams::copy(input, iostreams::back_inserter(in))
213 Вызывает iostreams::copy(output, iostreams::back_inserter(out))
214 Возвращает test_output_filter(filter, in, out)
```

<a id="sym-1678251"></a>

## boost::iostreams::test_output_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 218 · function

```
bool boost::iostreams::test_output_filter(Filter filter,const Source1 & input,const Source2 & output)
```

AST · строки 218–225

```
223 Возвращает test_output_filter( filter, input, output, is_string<Source1>() )
```

<a id="sym-1678252"></a>

## boost::iostreams::test_filter_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 230 · function

```
bool boost::iostreams::test_filter_pair(OutputFilter out,InputFilter in,const std::string & data,mpl::true_)
```

AST · строки 230–295

```
235 Цикл — for ( int inc = default_increment; inc <= default_increment * 40; inc += default_increment )
240   Объявляет — array_source src(data.data(), data.data() + data.size());
241   Объявляет — std::string temp;
242   Объявляет — std::string dest;
243   Вызывает iostreams::copy(src, compose(out, non_blocking_sink(temp, inc)))
244   Вызывает iostreams::copy( compose(in, non_blocking_source(temp, inc)), iostreams::back_inserter(dest) )
248   Если (dest != data)
249     Возвращает false
252   Объявляет — array_source src(data.data(), data.data() + data.size());
253   Объявляет — std::string temp;
254   Объявляет — std::string dest;
255   Вызывает iostreams::copy(src, compose(out, non_blocking_sink(temp, inc)))
258   Защищённый блок — try
259     Вызывает temp.resize(temp.size() / 2)
260     Вызывает iostreams::copy( compose(in, non_blocking_source(temp, inc)), iostreams::back_inserter(dest) )
264     Обработчик исключения — catch(std::ios_base::failure&)
267   Объявляет — array_source src(data.data(), data.data() + data.size());
268   Объявляет — std::string temp;
269   Объявляет — std::string dest;
270   Вызывает iostreams::copy(compose(out, src), non_blocking_sink(temp, inc))
271   Вызывает iostreams::copy( non_blocking_source(temp, inc), compose(in, iostreams::back_inserter(dest)) )
275   Если (dest != data)
276     Возвращает false
279   Объявляет — array_source src(data.data(), data.data() + data.size());
280   Объявляет — std::string temp;
281   Объявляет — std::string dest;
282   Вызывает iostreams::copy(compose(out, src), non_blocking_sink(temp, inc))
285   Защищённый блок — try
286     Вызывает temp.resize(temp.size() / 2)
287     Вызывает iostreams::copy( non_blocking_source(temp, inc), compose(in, iostreams::back_inserter(dest)) )
291     Обработчик исключения — catch(std::ios_base::failure&)
294 Возвращает true
```

<a id="sym-1678253"></a>

## boost::iostreams::test_filter_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 298 · function

```
bool boost::iostreams::test_filter_pair(OutputFilter out,InputFilter in,const Source & data,mpl::false_)
```

AST · строки 298–306

```
303 Объявляет — std::string str;
304 Вызывает iostreams::copy(data, iostreams::back_inserter(str))
305 Возвращает test_filter_pair(out, in, str)
```

<a id="sym-1678254"></a>

## boost::iostreams::test_filter_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/test.hpp, строка 309 · function

```
bool boost::iostreams::test_filter_pair(OutputFilter out,InputFilter in,const Source & data)
```

AST · строки 309–315

```
314 Возвращает test_filter_pair(out, in, data, is_string<Source>())
```

<a id="sym-1678255"></a>

## boost::iostreams::zlib_params::zlib_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 113 · function

```
boost::iostreams::zlib_params::zlib_params(int level_=zlib::default_compression,int method_=zlib::deflated,int window_bits_=zlib::default_window_bits,int mem_level_=zlib::default_mem_level,int strategy_=zlib::default_strategy,bool noheader_=zlib::default_noheader,bool calculate_crc_=zlib::default_crc)
```

AST · строки 113–123

```
120 Инициализирует — : level(level_), method(method_), window_bits(window_bits_), mem_level(mem_level_), strategy(strategy_), noheader(noheader_), calculate_crc(calculate_crc_)
123 Пустое тело функции.
```

<a id="sym-1678256"></a>

## boost::iostreams::zlib_error::zlib_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 140 · prototype

```
boost::iostreams::zlib_error::zlib_error(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678257"></a>

## boost::iostreams::zlib_error::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 141 · function

```
int boost::iostreams::zlib_error::error() const
```

AST · строки 141–141

```
141 Возвращает error_
```

<a id="sym-1678258"></a>

## boost::iostreams::zlib_error::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 142 · prototype

```
void check boost::iostreams::zlib_error::BOOST_PREVENT_MACRO_SUBSTITUTION(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678259"></a>

## boost::iostreams::detail::zlib_allocator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 173 · prototype

```
boost::iostreams::detail::zlib_allocator::BOOST_STATIC_CONSTANT(bool,custom=(!is_same<std::allocator<char>,Base>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1678260"></a>

## boost::iostreams::detail::zlib_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 176 · prototype

```
void * boost::iostreams::detail::zlib_allocator::allocate(void * self,zlib::uint items,zlib::uint size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678293)

<a id="sym-1678261"></a>

## boost::iostreams::detail::zlib_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 177 · prototype

```
void boost::iostreams::detail::zlib_allocator::deallocate(void * self,void * address)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678294)

<a id="sym-1678262"></a>

## boost::iostreams::detail::zlib_base::zlib_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 184 · prototype

```
boost::iostreams::detail::zlib_base::zlib_base()
```

Вхождение вызова · строки 184–184

```
184 В теле другой функции вызывается zlib_base(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1678263"></a>

## boost::iostreams::detail::zlib_base::~zlib_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 185 · prototype

```
boost::iostreams::detail::zlib_base::~zlib_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678264"></a>

## boost::iostreams::detail::zlib_base::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 186 · function

```
void * boost::iostreams::detail::zlib_base::stream()
```

AST · строки 186–186

```
186 Возвращает stream_
```

<a id="sym-1678265"></a>

## boost::iostreams::detail::zlib_base::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 188 · function

```
void boost::iostreams::detail::zlib_base::init(const zlib_params & p,bool compress,zlib_allocator<Alloc> & zalloc)
```

AST · строки 188–197

```
192 Объявляет — bool custom = zlib_allocator<Alloc>::custom;
193 Вызывает do_init( p, compress, custom ? zlib_allocator<Alloc>::allocate : 0, custom ? zlib_allocator<Alloc>::deallocate : 0, &zalloc )
```

<a id="sym-1678266"></a>

## boost::iostreams::detail::zlib_base::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 198 · prototype

```
void boost::iostreams::detail::zlib_base::before(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678267"></a>

## boost::iostreams::detail::zlib_base::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 200 · prototype

```
void boost::iostreams::detail::zlib_base::after(const char * & src_begin,char * & dest_begin,bool compress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678268"></a>

## boost::iostreams::detail::zlib_base::xdeflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 202 · prototype

```
int boost::iostreams::detail::zlib_base::xdeflate(int flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678269"></a>

## boost::iostreams::detail::zlib_base::xinflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 203 · prototype

```
int boost::iostreams::detail::zlib_base::xinflate(int flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678270"></a>

## boost::iostreams::detail::zlib_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 204 · prototype

```
void boost::iostreams::detail::zlib_base::reset(bool compress,bool realloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678271"></a>

## boost::iostreams::detail::zlib_base::crc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 206 · function

```
zlib::ulong boost::iostreams::detail::zlib_base::crc() const
```

AST · строки 206–206

```
206 Возвращает crc_
```

<a id="sym-1678272"></a>

## boost::iostreams::detail::zlib_base::total_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 207 · function

```
int boost::iostreams::detail::zlib_base::total_in() const
```

AST · строки 207–207

```
207 Возвращает total_in_
```

<a id="sym-1678273"></a>

## boost::iostreams::detail::zlib_base::total_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 208 · function

```
int boost::iostreams::detail::zlib_base::total_out() const
```

AST · строки 208–208

```
208 Возвращает total_out_
```

<a id="sym-1678274"></a>

## boost::iostreams::detail::zlib_base::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 210 · prototype

```
void boost::iostreams::detail::zlib_base::do_init(const zlib_params & p,bool compress,zlib::xalloc_func,zlib::xfree_func,void * derived)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 193](symbols-1679.md#sym-1678265)

<a id="sym-1678275"></a>

## boost::iostreams::detail::zlib_compressor_impl::zlib_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 230 · prototype

```
boost::iostreams::detail::zlib_compressor_impl::zlib_compressor_impl(const zlib_params &=zlib::default_compression)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678295)

<a id="sym-1678276"></a>

## boost::iostreams::detail::zlib_compressor_impl::~zlib_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 231 · prototype

```
boost::iostreams::detail::zlib_compressor_impl::~zlib_compressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678296)

<a id="sym-1678277"></a>

## boost::iostreams::detail::zlib_compressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 232 · prototype

```
bool boost::iostreams::detail::zlib_compressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678297)

<a id="sym-1678278"></a>

## boost::iostreams::detail::zlib_compressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 234 · prototype

```
void boost::iostreams::detail::zlib_compressor_impl::close()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678298)

<a id="sym-1678279"></a>

## boost::iostreams::detail::zlib_decompressor_impl::zlib_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 245 · prototype

```
boost::iostreams::detail::zlib_decompressor_impl::zlib_decompressor_impl(const zlib_params &)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678299)

<a id="sym-1678280"></a>

## boost::iostreams::detail::zlib_decompressor_impl::zlib_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 246 · prototype

```
boost::iostreams::detail::zlib_decompressor_impl::zlib_decompressor_impl(int window_bits=zlib::default_window_bits)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678301)

<a id="sym-1678281"></a>

## boost::iostreams::detail::zlib_decompressor_impl::~zlib_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 247 · prototype

```
boost::iostreams::detail::zlib_decompressor_impl::~zlib_decompressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678300)

<a id="sym-1678282"></a>

## boost::iostreams::detail::zlib_decompressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 248 · prototype

```
bool boost::iostreams::detail::zlib_decompressor_impl::filter(const char * & begin_in,const char * end_in,char * & begin_out,char * end_out,bool flush)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678302)

<a id="sym-1678283"></a>

## boost::iostreams::detail::zlib_decompressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 250 · prototype

```
void boost::iostreams::detail::zlib_decompressor_impl::close()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678303)

<a id="sym-1678284"></a>

## boost::iostreams::detail::zlib_decompressor_impl::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 251 · function

```
bool boost::iostreams::detail::zlib_decompressor_impl::eof() const
```

AST · строки 251–251

```
251 Возвращает eof_
```

<a id="sym-1678285"></a>

## boost::iostreams::basic_zlib_compressor::basic_zlib_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 273 · prototype

```
boost::iostreams::basic_zlib_compressor::basic_zlib_compressor(const zlib_params &=zlib::default_compression,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678304)

<a id="sym-1678286"></a>

## boost::iostreams::basic_zlib_compressor::crc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 275 · function

```
zlib::ulong boost::iostreams::basic_zlib_compressor::crc()
```

AST · строки 275–275

```
275 Возвращает this->filter().crc()
```

<a id="sym-1678287"></a>

## boost::iostreams::basic_zlib_compressor::total_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 276 · function

```
int boost::iostreams::basic_zlib_compressor::total_in()
```

AST · строки 276–276

```
276 Возвращает this->filter().total_in()
```

<a id="sym-1678288"></a>

## boost::iostreams::basic_zlib_decompressor::basic_zlib_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 297 · prototype

```
boost::iostreams::basic_zlib_decompressor::basic_zlib_decompressor(int window_bits=zlib::default_window_bits,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678305)

<a id="sym-1678289"></a>

## boost::iostreams::basic_zlib_decompressor::basic_zlib_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 299 · prototype

```
boost::iostreams::basic_zlib_decompressor::basic_zlib_decompressor(const zlib_params & p,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678306)

<a id="sym-1678290"></a>

## boost::iostreams::basic_zlib_decompressor::crc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 301 · function

```
zlib::ulong boost::iostreams::basic_zlib_decompressor::crc()
```

AST · строки 301–301

```
301 Возвращает this->filter().crc()
```

<a id="sym-1678291"></a>

## boost::iostreams::basic_zlib_decompressor::total_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 302 · function

```
int boost::iostreams::basic_zlib_decompressor::total_out()
```

AST · строки 302–302

```
302 Возвращает this->filter().total_out()
```

<a id="sym-1678292"></a>

## boost::iostreams::basic_zlib_decompressor::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 303 · function

```
bool boost::iostreams::basic_zlib_decompressor::eof()
```

AST · строки 303–303

```
303 Возвращает this->filter().eof()
```

<a id="sym-1678293"></a>

## boost::iostreams::detail::zlib_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 316 · function

```
void * boost::iostreams::detail::zlib_allocator::allocate(void * self,zlib::uint items,zlib::uint size)
```

AST с фрагментами · строки 316–329

```
319 Объявляет — size_type len = items * size;
320 Объявляет — char* ptr = static_cast<allocator_type*>(self)->allocate (len + sizeof(size_type) #if BOOST_WORKAROUND(BOOST_DINKUMWARE_STDLIB, == 1) , (char*)0 #endif );
327 Записывает в *reinterpret_cast<size_type*>(ptr) значение len
328 Возвращает ptr + sizeof(size_type)
```

<a id="sym-1678294"></a>

## boost::iostreams::detail::zlib_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 332 · function

```
void boost::iostreams::detail::zlib_allocator::deallocate(void * self,void * address)
```

AST · строки 332–337

```
334 Объявляет — char* ptr = reinterpret_cast<char*>(address) - sizeof(size_type);
335 Объявляет — size_type len = *reinterpret_cast<size_type*>(ptr) + sizeof(size_type);
336 Вызывает static_cast<allocator_type*>(self)->deallocate(ptr, len)
```

<a id="sym-1678295"></a>

## boost::iostreams::detail::zlib_compressor_impl::zlib_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 342 · function

```
boost::iostreams::detail::zlib_compressor_impl::zlib_compressor_impl(const zlib_params & p)
```

AST · строки 342–343

```
343 Вызывает init(p, true, static_cast<zlib_allocator<Alloc>&>(*this))
```

<a id="sym-1678296"></a>

## boost::iostreams::detail::zlib_compressor_impl::~zlib_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 346 · function

```
boost::iostreams::detail::zlib_compressor_impl::~zlib_compressor_impl()
```

Передаёт управление reset с аргументами true, false. Сам вызов записан как отдельная инструкция.

AST · строки 346–347

```
347 Вызывает reset(true, false)
```

<a id="sym-1678297"></a>

## boost::iostreams::detail::zlib_compressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 350 · function

```
bool boost::iostreams::detail::zlib_compressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

AST · строки 350–359

```
354 Вызывает before(src_begin, src_end, dest_begin, dest_end)
355 Объявляет — int result = xdeflate(flush ? zlib::finish : zlib::no_flush);
356 Вызывает after(src_begin, dest_begin, true)
357 Объявляет — zlib_error::check BOOST_PREVENT_MACRO_SUBSTITUTION(result);
358 Возвращает result != zlib::stream_end
```

<a id="sym-1678298"></a>

## boost::iostreams::detail::zlib_compressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 362 · function

```
void boost::iostreams::detail::zlib_compressor_impl::close()
```

Передаёт управление reset с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 362–362

```
362 Вызывает reset(true, true)
```

<a id="sym-1678299"></a>

## boost::iostreams::detail::zlib_decompressor_impl::zlib_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 367 · function

```
boost::iostreams::detail::zlib_decompressor_impl::zlib_decompressor_impl(const zlib_params & p)
```

AST · строки 367–369

```
368 Инициализирует — : eof_(false)
369 Вызывает init(p, false, static_cast<zlib_allocator<Alloc>&>(*this))
```

<a id="sym-1678300"></a>

## boost::iostreams::detail::zlib_decompressor_impl::~zlib_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 372 · function

```
boost::iostreams::detail::zlib_decompressor_impl::~zlib_decompressor_impl()
```

Передаёт управление reset с аргументами false, false. Сам вызов записан как отдельная инструкция.

AST · строки 372–373

```
373 Вызывает reset(false, false)
```

<a id="sym-1678301"></a>

## boost::iostreams::detail::zlib_decompressor_impl::zlib_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 376 · function

```
boost::iostreams::detail::zlib_decompressor_impl::zlib_decompressor_impl(int window_bits)
```

AST · строки 376–381

```
378 Объявляет — zlib_params p;
379 Записывает в p.window_bits значение window_bits
380 Вызывает init(p, false, static_cast<zlib_allocator<Alloc>&>(*this))
```

<a id="sym-1678302"></a>

## boost::iostreams::detail::zlib_decompressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 384 · function

```
bool boost::iostreams::detail::zlib_decompressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool)
```

AST · строки 384–394

```
388 Вызывает before(src_begin, src_end, dest_begin, dest_end)
389 Объявляет — int result = xinflate(zlib::sync_flush);
390 Вызывает after(src_begin, dest_begin, false)
391 Объявляет — zlib_error::check BOOST_PREVENT_MACRO_SUBSTITUTION(result);
392 Записывает в eof_ значение result == zlib::stream_end
393 Возвращает !eof_
```

<a id="sym-1678303"></a>

## boost::iostreams::detail::zlib_decompressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 397 · function

```
void boost::iostreams::detail::zlib_decompressor_impl::close()
```

AST · строки 397–400

```
398 Записывает в eof_ значение false
399 Вызывает reset(false, true)
```

<a id="sym-1678304"></a>

## boost::iostreams::basic_zlib_compressor::basic_zlib_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 407 · function

```
boost::iostreams::basic_zlib_compressor::basic_zlib_compressor(const zlib_params & p,std::streamsize buffer_size)
```

AST · строки 407–409

```
409 Инициализирует — : base_type(buffer_size, p)
409 Пустое тело функции.
```

<a id="sym-1678305"></a>

## boost::iostreams::basic_zlib_decompressor::basic_zlib_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 414 · function

```
boost::iostreams::basic_zlib_decompressor::basic_zlib_decompressor(int window_bits,std::streamsize buffer_size)
```

AST · строки 414–416

```
416 Инициализирует — : base_type(buffer_size, window_bits)
416 Пустое тело функции.
```

<a id="sym-1678306"></a>

## boost::iostreams::basic_zlib_decompressor::basic_zlib_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zlib.hpp, строка 419 · function

```
boost::iostreams::basic_zlib_decompressor::basic_zlib_decompressor(const zlib_params & p,std::streamsize buffer_size)
```

AST · строки 419–421

```
421 Инициализирует — : base_type(buffer_size, p)
421 Пустое тело функции.
```

<a id="sym-1678307"></a>

## boost::iostreams::zstd_params::zstd_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 80 · function

```
boost::iostreams::zstd_params::zstd_params(uint32_t level=zstd::default_compression)
```

AST · строки 80–82

```
81 Инициализирует — : level(level)
82 Пустое тело функции.
```

<a id="sym-1678308"></a>

## boost::iostreams::zstd_error::zstd_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 93 · prototype

```
boost::iostreams::zstd_error::zstd_error(size_t error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678309"></a>

## boost::iostreams::zstd_error::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 94 · function

```
int boost::iostreams::zstd_error::error() const
```

AST · строки 94–94

```
94 Возвращает error_
```

<a id="sym-1678310"></a>

## boost::iostreams::zstd_error::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 95 · prototype

```
void check boost::iostreams::zstd_error::BOOST_PREVENT_MACRO_SUBSTITUTION(size_t error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678311"></a>

## boost::iostreams::detail::zstd_allocator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 126 · prototype

```
boost::iostreams::detail::zstd_allocator::BOOST_STATIC_CONSTANT(bool,custom=(!is_same<std::allocator<char>,Base>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1678312"></a>

## boost::iostreams::detail::zstd_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 129 · prototype

```
void * boost::iostreams::detail::zstd_allocator::allocate(void * self,size_t items,size_t size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678335)

<a id="sym-1678313"></a>

## boost::iostreams::detail::zstd_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 130 · prototype

```
void boost::iostreams::detail::zstd_allocator::deallocate(void * self,void * address)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678336)

<a id="sym-1678314"></a>

## boost::iostreams::detail::zstd_base::zstd_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 137 · prototype

```
boost::iostreams::detail::zstd_base::zstd_base()
```

Вхождение вызова · строки 137–137

```
137 В теле другой функции вызывается zstd_base(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1678315"></a>

## boost::iostreams::detail::zstd_base::~zstd_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 138 · prototype

```
boost::iostreams::detail::zstd_base::~zstd_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678316"></a>

## boost::iostreams::detail::zstd_base::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 140 · function

```
void boost::iostreams::detail::zstd_base::init(const zstd_params & p,bool compress,zstd_allocator<Alloc> & zalloc)
```

AST · строки 140–149

```
144 Объявляет — bool custom = zstd_allocator<Alloc>::custom;
145 Вызывает do_init( p, compress, custom ? zstd_allocator<Alloc>::allocate : 0, custom ? zstd_allocator<Alloc>::deallocate : 0, &zalloc )
```

<a id="sym-1678317"></a>

## boost::iostreams::detail::zstd_base::before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 150 · prototype

```
void boost::iostreams::detail::zstd_base::before(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678318"></a>

## boost::iostreams::detail::zstd_base::after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 152 · prototype

```
void boost::iostreams::detail::zstd_base::after(const char * & src_begin,char * & dest_begin,bool compress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678319"></a>

## boost::iostreams::detail::zstd_base::deflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 154 · prototype

```
int boost::iostreams::detail::zstd_base::deflate(int action)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678320"></a>

## boost::iostreams::detail::zstd_base::inflate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 155 · prototype

```
int boost::iostreams::detail::zstd_base::inflate(int action)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678321"></a>

## boost::iostreams::detail::zstd_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 156 · prototype

```
void boost::iostreams::detail::zstd_base::reset(bool compress,bool realloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678322"></a>

## boost::iostreams::detail::zstd_base::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 158 · prototype

```
void boost::iostreams::detail::zstd_base::do_init(const zstd_params & p,bool compress,zstd::alloc_func,zstd::free_func,void * derived)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 145](symbols-1679.md#sym-1678316)

<a id="sym-1678323"></a>

## boost::iostreams::detail::zstd_compressor_impl::zstd_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 178 · prototype

```
boost::iostreams::detail::zstd_compressor_impl::zstd_compressor_impl(const zstd_params &=zstd::default_compression)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678337)

<a id="sym-1678324"></a>

## boost::iostreams::detail::zstd_compressor_impl::~zstd_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 179 · prototype

```
boost::iostreams::detail::zstd_compressor_impl::~zstd_compressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678338)

<a id="sym-1678325"></a>

## boost::iostreams::detail::zstd_compressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 180 · prototype

```
bool boost::iostreams::detail::zstd_compressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678339)

<a id="sym-1678326"></a>

## boost::iostreams::detail::zstd_compressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 182 · prototype

```
void boost::iostreams::detail::zstd_compressor_impl::close()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678340)

<a id="sym-1678327"></a>

## boost::iostreams::detail::zstd_decompressor_impl::zstd_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 193 · prototype

```
boost::iostreams::detail::zstd_decompressor_impl::zstd_decompressor_impl(const zstd_params &)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678341)

<a id="sym-1678328"></a>

## boost::iostreams::detail::zstd_decompressor_impl::zstd_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 194 · prototype

```
boost::iostreams::detail::zstd_decompressor_impl::zstd_decompressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678343)

<a id="sym-1678329"></a>

## boost::iostreams::detail::zstd_decompressor_impl::~zstd_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 195 · prototype

```
boost::iostreams::detail::zstd_decompressor_impl::~zstd_decompressor_impl()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678342)

<a id="sym-1678330"></a>

## boost::iostreams::detail::zstd_decompressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 196 · prototype

```
bool boost::iostreams::detail::zstd_decompressor_impl::filter(const char * & begin_in,const char * end_in,char * & begin_out,char * end_out,bool flush)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678344)

<a id="sym-1678331"></a>

## boost::iostreams::detail::zstd_decompressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 198 · prototype

```
void boost::iostreams::detail::zstd_decompressor_impl::close()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678345)

<a id="sym-1678332"></a>

## boost::iostreams::basic_zstd_compressor::basic_zstd_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 218 · prototype

```
boost::iostreams::basic_zstd_compressor::basic_zstd_compressor(const zstd_params &=zstd::default_compression,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678346)

<a id="sym-1678333"></a>

## boost::iostreams::basic_zstd_decompressor::basic_zstd_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 240 · prototype

```
boost::iostreams::basic_zstd_decompressor::basic_zstd_decompressor(std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678347)

<a id="sym-1678334"></a>

## boost::iostreams::basic_zstd_decompressor::basic_zstd_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 241 · prototype

```
boost::iostreams::basic_zstd_decompressor::basic_zstd_decompressor(const zstd_params & p,std::streamsize buffer_size=default_device_buffer_size)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678348)

<a id="sym-1678335"></a>

## boost::iostreams::detail::zstd_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 255 · function

```
void * boost::iostreams::detail::zstd_allocator::allocate(void * self,size_t items,size_t size)
```

AST с фрагментами · строки 255–268

```
258 Объявляет — size_type len = items * size;
259 Объявляет — char* ptr = static_cast<allocator_type*>(self)->allocate (len + sizeof(size_type) #if BOOST_WORKAROUND(BOOST_DINKUMWARE_STDLIB, == 1) , (char*)0 #endif );
266 Записывает в *reinterpret_cast<size_type*>(ptr) значение len
267 Возвращает ptr + sizeof(size_type)
```

<a id="sym-1678336"></a>

## boost::iostreams::detail::zstd_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 271 · function

```
void boost::iostreams::detail::zstd_allocator::deallocate(void * self,void * address)
```

AST · строки 271–276

```
273 Объявляет — char* ptr = reinterpret_cast<char*>(address) - sizeof(size_type);
274 Объявляет — size_type len = *reinterpret_cast<size_type*>(ptr) + sizeof(size_type);
275 Вызывает static_cast<allocator_type*>(self)->deallocate(ptr, len)
```

<a id="sym-1678337"></a>

## boost::iostreams::detail::zstd_compressor_impl::zstd_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 281 · function

```
boost::iostreams::detail::zstd_compressor_impl::zstd_compressor_impl(const zstd_params & p)
```

AST · строки 281–282

```
282 Вызывает init(p, true, static_cast<zstd_allocator<Alloc>&>(*this))
```

<a id="sym-1678338"></a>

## boost::iostreams::detail::zstd_compressor_impl::~zstd_compressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 285 · function

```
boost::iostreams::detail::zstd_compressor_impl::~zstd_compressor_impl()
```

Передаёт управление reset с аргументами true, false. Сам вызов записан как отдельная инструкция.

AST · строки 285–286

```
286 Вызывает reset(true, false)
```

<a id="sym-1678339"></a>

## boost::iostreams::detail::zstd_compressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 289 · function

```
bool boost::iostreams::detail::zstd_compressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

AST · строки 289–297

```
293 Вызывает before(src_begin, src_end, dest_begin, dest_end)
294 Объявляет — int result = deflate(flush ? zstd::finish : zstd::run);
295 Вызывает after(src_begin, dest_begin, true)
296 Возвращает result != zstd::stream_end
```

<a id="sym-1678340"></a>

## boost::iostreams::detail::zstd_compressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 300 · function

```
void boost::iostreams::detail::zstd_compressor_impl::close()
```

Передаёт управление reset с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 300–300

```
300 Вызывает reset(true, true)
```

<a id="sym-1678341"></a>

## boost::iostreams::detail::zstd_decompressor_impl::zstd_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 305 · function

```
boost::iostreams::detail::zstd_decompressor_impl::zstd_decompressor_impl(const zstd_params & p)
```

AST · строки 305–306

```
306 Вызывает init(p, false, static_cast<zstd_allocator<Alloc>&>(*this))
```

<a id="sym-1678342"></a>

## boost::iostreams::detail::zstd_decompressor_impl::~zstd_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 309 · function

```
boost::iostreams::detail::zstd_decompressor_impl::~zstd_decompressor_impl()
```

Передаёт управление reset с аргументами false, false. Сам вызов записан как отдельная инструкция.

AST · строки 309–310

```
310 Вызывает reset(false, false)
```

<a id="sym-1678343"></a>

## boost::iostreams::detail::zstd_decompressor_impl::zstd_decompressor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 313 · function

```
boost::iostreams::detail::zstd_decompressor_impl::zstd_decompressor_impl()
```

AST · строки 313–317

```
315 Объявляет — zstd_params p;
316 Вызывает init(p, false, static_cast<zstd_allocator<Alloc>&>(*this))
```

<a id="sym-1678344"></a>

## boost::iostreams::detail::zstd_decompressor_impl::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 320 · function

```
bool boost::iostreams::detail::zstd_decompressor_impl::filter(const char * & src_begin,const char * src_end,char * & dest_begin,char * dest_end,bool flush)
```

AST · строки 320–328

```
324 Вызывает before(src_begin, src_end, dest_begin, dest_end)
325 Объявляет — int result = inflate(flush ? zstd::finish : zstd::run);
326 Вызывает after(src_begin, dest_begin, false)
327 Возвращает result != zstd::stream_end
```

<a id="sym-1678345"></a>

## boost::iostreams::detail::zstd_decompressor_impl::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 331 · function

```
void boost::iostreams::detail::zstd_decompressor_impl::close()
```

Передаёт управление reset с аргументами false, true. Сам вызов записан как отдельная инструкция.

AST · строки 331–331

```
331 Вызывает reset(false, true)
```

<a id="sym-1678346"></a>

## boost::iostreams::basic_zstd_compressor::basic_zstd_compressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 338 · function

```
boost::iostreams::basic_zstd_compressor::basic_zstd_compressor(const zstd_params & p,std::streamsize buffer_size)
```

AST · строки 338–340

```
340 Инициализирует — : base_type(buffer_size, p)
340 Пустое тело функции.
```

<a id="sym-1678347"></a>

## boost::iostreams::basic_zstd_decompressor::basic_zstd_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 345 · function

```
boost::iostreams::basic_zstd_decompressor::basic_zstd_decompressor(std::streamsize buffer_size)
```

AST · строки 345–347

```
347 Инициализирует — : base_type(buffer_size)
347 Пустое тело функции.
```

<a id="sym-1678348"></a>

## boost::iostreams::basic_zstd_decompressor::basic_zstd_decompressor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filter/zstd.hpp, строка 350 · function

```
boost::iostreams::basic_zstd_decompressor::basic_zstd_decompressor(const zstd_params & p,std::streamsize buffer_size)
```

AST · строки 350–352

```
352 Инициализирует — : base_type(buffer_size, p)
352 Пустое тело функции.
```

<a id="sym-1678349"></a>

## boost::iostreams::detail::filtering_stream_base::filtering_stream_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filtering_stream.hpp, строка 96 · function

```
boost::iostreams::detail::filtering_stream_base::filtering_stream_base()
```

AST · строки 96–96

```
96 Инициализирует — : stream_type(0)
96 Вызывает this->set_chain(&chain_)
```

<a id="sym-1678350"></a>

## boost::iostreams::detail::filtering_stream_base::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/filtering_stream.hpp, строка 98 · function

```
void boost::iostreams::detail::filtering_stream_base::notify()
```

AST · строки 98–98

```
98 Вызывает this->rdbuf(chain_.empty() ? 0 : &chain_.front())
```

<a id="sym-1678351"></a>

## boost::iostreams::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/flush.hpp, строка 40 · function

```
bool boost::iostreams::flush(T & t)
```

AST · строки 40–41

```
41 Возвращает detail::flush_device_impl<T>::flush(detail::unwrap(t))
```

<a id="sym-1678352"></a>

## boost::iostreams::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/flush.hpp, строка 44 · function

```
bool boost::iostreams::flush(T & t,Sink & snk)
```

AST · строки 44–45

```
45 Возвращает detail::flush_filter_impl<T>::flush(detail::unwrap(t), snk)
```

<a id="sym-1678353"></a>

## boost::iostreams::detail::flush_device_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/flush.hpp, строка 68 · function

```
bool boost::iostreams::detail::flush_device_impl::flush(T & t)
```

AST · строки 68–69

```
69 Возвращает t.rdbuf()->BOOST_IOSTREAMS_PUBSYNC() == 0
```

<a id="sym-1678354"></a>

## boost::iostreams::detail::flush_device_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/flush.hpp, строка 75 · function

```
bool boost::iostreams::detail::flush_device_impl::flush(T & t)
```

AST · строки 75–76

```
76 Возвращает t.BOOST_IOSTREAMS_PUBSYNC() == 0
```

<a id="sym-1678355"></a>

## boost::iostreams::detail::flush_device_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/flush.hpp, строка 82 · function

```
bool boost::iostreams::detail::flush_device_impl::flush(T & t)
```

Возвращает результат t.flush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает t.flush()
```

<a id="sym-1678356"></a>

## boost::iostreams::detail::flush_device_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/flush.hpp, строка 88 · function

```
bool boost::iostreams::detail::flush_device_impl::flush(T &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-1678357"></a>

## boost::iostreams::detail::flush_filter_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/flush.hpp, строка 110 · function

```
bool boost::iostreams::detail::flush_filter_impl::flush(T & t,Sink & snk)
```

Возвращает результат t.flush с аргументами snk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает t.flush(snk)
```

<a id="sym-1678358"></a>

## boost::iostreams::detail::flush_filter_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/flush.hpp, строка 116 · function

```
bool boost::iostreams::detail::flush_filter_impl::flush(T &,Sink &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-1678359"></a>

## boost::iostreams::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/imbue.hpp, строка 37 · function

```
void boost::iostreams::imbue(T & t,const Locale & loc)
```

AST · строки 37–38

```
38 Вызывает detail::imbue_impl<T>::imbue(detail::unwrap(t), loc)
```

<a id="sym-1678360"></a>

## boost::iostreams::detail::imbue_impl::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/imbue.hpp, строка 61 · function

```
void boost::iostreams::detail::imbue_impl::imbue(T &,const Locale &)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1678361"></a>

## boost::iostreams::detail::imbue_impl::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/imbue.hpp, строка 67 · function

```
void boost::iostreams::detail::imbue_impl::imbue(T & t,const Locale & loc)
```

Передаёт управление t.pubimbue с аргументами loc. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает t.pubimbue(loc)
```

<a id="sym-1678362"></a>

## boost::iostreams::detail::imbue_impl::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/imbue.hpp, строка 73 · function

```
void boost::iostreams::detail::imbue_impl::imbue(T & t,const Locale & loc)
```

Передаёт управление t.imbue с аргументами loc. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает t.imbue(loc)
```

<a id="sym-1678363"></a>

## boost::iostreams::input_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/input_sequence.hpp, строка 40 · function

```
std::pair<BOOST_DEDUCED_TYPENAME char_type_of<T>::type *,BOOST_DEDUCED_TYPENAME char_type_of<T>::type * > boost::iostreams::input_sequence(T & t)
```

AST · строки 40–41

```
41 Возвращает detail::input_sequence_impl<T>::input_sequence(t)
```

<a id="sym-1678364"></a>

## boost::iostreams::detail::input_sequence_impl::input_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/input_sequence.hpp, строка 63 · function

```
std::pair<BOOST_DEDUCED_TYPENAME char_type_of<U>::type *,BOOST_DEDUCED_TYPENAME char_type_of<U>::type * > boost::iostreams::detail::input_sequence_impl::input_sequence(U & u)
```

Возвращает результат u.input_sequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает u.input_sequence()
```

<a id="sym-1678365"></a>

## boost::iostreams::inverse::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 47 · prototype

```
boost::iostreams::inverse::BOOST_STATIC_ASSERT(is_filter<Filter>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1678366"></a>

## boost::iostreams::inverse::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 69 · function

```
boost::iostreams::inverse::inverse(const Filter & filter,std::streamsize buffer_size=default_filter_buffer_size)
```

AST · строки 69–73

```
72 Инициализирует — : pimpl_(new impl(filter, buffer_size))
73 Пустое тело функции.
```

<a id="sym-1678367"></a>

## boost::iostreams::inverse::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 76 · function

```
std::streamsize boost::iostreams::inverse::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 76–101

```
78 Операция — typedef detail::counted_array_sink<char_type> array_sink;
79 Операция — typedef composite<filter_ref, array_sink> filtered_array_sink;
81 Вызывает BOOST_ASSERT((flags() & f_write) == 0)
82 Если (flags() == 0)
83   Записывает в flags() значение f_read
84   Вызывает buf().set(0, 0)
87 Объявляет — filtered_array_sink snk(filter(), array_sink(s, n));
88 Объявляет — int_type status;
89 Цикл — for ( status = traits_type::good(); snk.second().count() < n && status == traits_type::good(); )
92   Записывает в status значение buf().fill(src)
93   Вызывает buf().flush(snk)
95 Возвращает snk.second().count() == 0 && status == traits_type::eof() ? -1 : snk.second().count()
```

<a id="sym-1678368"></a>

## boost::iostreams::inverse::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 104 · function

```
std::streamsize boost::iostreams::inverse::write(Sink & dest,const char_type * s,std::streamsize n)
```

AST · строки 104–121

```
106 Операция — typedef detail::counted_array_source<char_type> array_source;
107 Операция — typedef composite<filter_ref, array_source> filtered_array_source;
109 Вызывает BOOST_ASSERT((flags() & f_read) == 0)
110 Если (flags() == 0)
111   Записывает в flags() значение f_write
112   Вызывает buf().set(0, 0)
115 Объявляет — filtered_array_source src(filter(), array_source(s, n));
116 Цикл — for (bool good = true; src.second().count() < n && good; )
117   Вызывает buf().fill(src)
118   Записывает в good значение buf().flush(dest)
120 Возвращает src.second().count()
```

<a id="sym-1678369"></a>

## boost::iostreams::inverse::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 124 · function

```
void boost::iostreams::inverse::close(Device & dev)
```

AST · строки 124–131

```
126 Вызывает detail::execute_all( detail::flush_buffer(buf(), dev, (flags() & f_write) != 0), detail::call_close_all(pimpl_->filter_, dev), detail::clear_flags(flags()) )
```

<a id="sym-1678370"></a>

## boost::iostreams::inverse::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 133 · function

```
filter_ref boost::iostreams::inverse::filter()
```

Возвращает результат boost::ref с аргументами pimpl_->filter_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает boost::ref(pimpl_->filter_)
```

<a id="sym-1678371"></a>

## boost::iostreams::inverse::buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 134 · function

```
detail::buffer<char_type> & boost::iostreams::inverse::buf()
```

Границы Ctags · строки 134–134

```
134 Возвращает pimpl_->buf_
```

<a id="sym-1678372"></a>

## boost::iostreams::inverse::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 135 · function

```
int & boost::iostreams::inverse::flags()
```

Границы Ctags · строки 135–135

```
135 Возвращает pimpl_->flags_
```

<a id="sym-1678373"></a>

## boost::iostreams::inverse::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 142 · function

```
boost::iostreams::inverse::impl::impl(const Filter & filter,std::streamsize n)
```

AST · строки 142–144

```
143 Инициализирует — : filter_(filter), buf_(n), flags_(0)
144 Вызывает buf_.set(0, 0)
```

<a id="sym-1678374"></a>

## boost::iostreams::invert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/invert.hpp, строка 159 · function

```
inverse<Filter> boost::iostreams::invert(const Filter & f)
```

AST · строки 159–159

```
159 Возвращает inverse<Filter>(f)
```

<a id="sym-1678375"></a>

## boost::iostreams::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/optimal_buffer_size.hpp, строка 36 · function

```
std::streamsize boost::iostreams::optimal_buffer_size(const T & t)
```

AST · строки 36–40

```
38 Операция — typedef detail::optimal_buffer_size_impl<T> impl;
39 Возвращает impl::optimal_buffer_size(detail::unwrap(t))
```

<a id="sym-1678376"></a>

## boost::iostreams::detail::optimal_buffer_size_impl::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/optimal_buffer_size.hpp, строка 63 · function

```
std::streamsize boost::iostreams::detail::optimal_buffer_size_impl::optimal_buffer_size(const T & t)
```

Возвращает результат t.optimal_buffer_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–64

```
64 Возвращает t.optimal_buffer_size()
```

<a id="sym-1678377"></a>

## boost::iostreams::detail::optimal_buffer_size_impl::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/optimal_buffer_size.hpp, строка 70 · function

```
std::streamsize boost::iostreams::detail::optimal_buffer_size_impl::optimal_buffer_size(const T &)
```

AST · строки 70–71

```
71 Возвращает default_device_buffer_size
```

<a id="sym-1678378"></a>

## boost::iostreams::detail::optimal_buffer_size_impl::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/optimal_buffer_size.hpp, строка 77 · function

```
std::streamsize boost::iostreams::detail::optimal_buffer_size_impl::optimal_buffer_size(const T &)
```

AST · строки 77–78

```
78 Возвращает default_filter_buffer_size
```

<a id="sym-1678379"></a>

## boost::iostreams::output_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/output_sequence.hpp, строка 40 · function

```
std::pair<BOOST_DEDUCED_TYPENAME char_type_of<T>::type *,BOOST_DEDUCED_TYPENAME char_type_of<T>::type * > boost::iostreams::output_sequence(T & t)
```

AST · строки 40–41

```
41 Возвращает detail::output_sequence_impl<T>::output_sequence(t)
```

<a id="sym-1678380"></a>

## boost::iostreams::detail::output_sequence_impl::output_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/output_sequence.hpp, строка 63 · function

```
std::pair<BOOST_DEDUCED_TYPENAME char_type_of<U>::type *,BOOST_DEDUCED_TYPENAME char_type_of<U>::type * > boost::iostreams::detail::output_sequence_impl::output_sequence(U & u)
```

Возвращает результат u.output_sequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает u.output_sequence()
```

<a id="sym-1678381"></a>

## boost::iostreams::detail::pipeline_segment::pipeline_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 62 · function

```
boost::iostreams::detail::pipeline_segment::pipeline_segment(const Component & component)
```

AST · строки 62–64

```
63 Инициализирует — : component_(component)
64 Пустое тело функции.
```

<a id="sym-1678382"></a>

## boost::iostreams::detail::pipeline_segment::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 66 · function

```
void boost::iostreams::detail::pipeline_segment::for_each(Fn fn) const
```

Передаёт управление fn с аргументами component_. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает fn(component_)
```

<a id="sym-1678383"></a>

## boost::iostreams::detail::pipeline_segment::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 68 · function

```
void boost::iostreams::detail::pipeline_segment::push(Chain & chn) const
```

Передаёт управление chn.push с аргументами component_. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает chn.push(component_)
```

<a id="sym-1678384"></a>

## boost::iostreams::detail::pipeline_segment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 70 · prototype

```
pipeline_segment boost::iostreams::detail::pipeline_segment::operator =(const pipeline_segment &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678385"></a>

## boost::iostreams::pipeline::pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 82 · function

```
boost::iostreams::pipeline::pipeline(const Pipeline & p,const Component & component)
```

AST · строки 82–84

```
83 Инициализирует — : Pipeline(p), component_(component)
84 Пустое тело функции.
```

<a id="sym-1678386"></a>

## boost::iostreams::pipeline::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 86 · function

```
void boost::iostreams::pipeline::for_each(Fn fn) const
```

AST · строки 86–90

```
88 Вызывает Pipeline::for_each(fn)
89 Вызывает fn(component_)
```

<a id="sym-1678387"></a>

## boost::iostreams::pipeline::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 92 · function

```
void boost::iostreams::pipeline::push(Chain & chn) const
```

AST · строки 92–96

```
94 Вызывает Pipeline::push(chn)
95 Вызывает chn.push(component_)
```

<a id="sym-1678388"></a>

## boost::iostreams::pipeline::tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 97 · function

```
const Pipeline & boost::iostreams::pipeline::tail() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 97–97

```
97 Возвращает *this
```

<a id="sym-1678389"></a>

## boost::iostreams::pipeline::head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 98 · function

```
const Component & boost::iostreams::pipeline::head() const
```

Границы Ctags · строки 98–98

```
98 Возвращает component_
```

<a id="sym-1678390"></a>

## boost::iostreams::pipeline::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 100 · prototype

```
pipeline boost::iostreams::pipeline::operator =(const pipeline &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678391"></a>

## boost::iostreams::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/pipeline.hpp, строка 106 · function

```
pipeline<pipeline<Pipeline,Filter>,Component> boost::iostreams::operator |(const pipeline<Pipeline,Filter> & p,const Component & cmp)
```

AST · строки 106–110

```
108 Вызывает BOOST_STATIC_ASSERT(is_filter<Filter>::value)
109 Возвращает pipeline<pipeline<Pipeline, Filter>, Component>(p, cmp)
```

<a id="sym-1678392"></a>

## boost::iostreams::stream_offset_to_streamoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/positioning.hpp, строка 40 · function

```
std::streamoff boost::iostreams::stream_offset_to_streamoff(stream_offset off)
```

AST · строки 40–41

```
41 Возвращает static_cast<stream_offset>(off)
```

<a id="sym-1678393"></a>

## boost::iostreams::offset_to_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/positioning.hpp, строка 47 · function

```
std::streampos boost::iostreams::offset_to_position(stream_offset off)
```

AST · строки 47–47

```
47 Возвращает off
```

<a id="sym-1678394"></a>

## boost::iostreams::offset_to_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/positioning.hpp, строка 51 · function

```
std::streampos boost::iostreams::offset_to_position(stream_offset off)
```

AST · строки 51–52

```
52 Возвращает std::streampos(std::mbstate_t(), off)
```

<a id="sym-1678395"></a>

## boost::iostreams::position_to_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/positioning.hpp, строка 60 · function

```
stream_offset boost::iostreams::position_to_offset(PosType pos)
```

Возвращает результат std::streamoff с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–61

```
61 Возвращает std::streamoff(pos)
```

<a id="sym-1678396"></a>

## boost::iostreams::position_to_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/positioning.hpp, строка 65 · function

```
stream_offset boost::iostreams::position_to_offset(std::streampos pos)
```

AST · строки 65–65

```
65 Возвращает pos
```

<a id="sym-1678397"></a>

## boost::iostreams::fpos_t_to_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/positioning.hpp, строка 83 · function

```
stream_offset boost::iostreams::fpos_t_to_offset(std::fpos_t pos)
```

AST · строки 83–90

```
85 Ветка препроцессора — # if defined(_POSIX_) || (_INTEGRAL_MAX_BITS >= 64) || defined(__IBMCPP__)
86   Возвращает pos
87   Ветка препроцессора — # else
88     Возвращает BOOST_IOSTREAMS_FPOSOFF(pos)
```

<a id="sym-1678398"></a>

## boost::iostreams::streampos_to_fpos_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/positioning.hpp, строка 93 · function

```
std::fpos_t boost::iostreams::streampos_to_fpos_t(std::streampos pos)
```

AST · строки 93–100

```
95 Ветка препроцессора — # if defined (_CPPLIB_VER) || defined(__IBMCPP__)
96   Возвращает pos.seekpos()
97   Ветка препроцессора — # else
98     Возвращает pos.get_fpos_t()
```

<a id="sym-1678399"></a>

## boost::iostreams::position_to_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/positioning.hpp, строка 102 · function

```
stream_offset boost::iostreams::position_to_offset(std::streampos pos)
```

AST · строки 102–109

```
104 Возвращает fpos_t_to_offset(streampos_to_fpos_t(pos)) + static_cast<stream_offset>( static_cast<std::streamoff>(pos) - BOOST_IOSTREAMS_FPOSOFF(streampos_to_fpos_t(pos)) )
```

<a id="sym-1678400"></a>

## boost::iostreams::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 42 · function

```
int_type_of<T>::type boost::iostreams::get(T & t)
```

AST · строки 42–43

```
43 Возвращает detail::read_device_impl<T>::get(detail::unwrap(t))
```

<a id="sym-1678401"></a>

## boost::iostreams::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 47 · function

```
std::streamsize boost::iostreams::read(T & t,typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 47–48

```
48 Возвращает detail::read_device_impl<T>::read(detail::unwrap(t), s, n)
```

<a id="sym-1678402"></a>

## boost::iostreams::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 52 · function

```
std::streamsize boost::iostreams::read(T & t,Source & src,typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 52–53

```
53 Возвращает detail::read_filter_impl<T>::read(detail::unwrap(t), src, s, n)
```

<a id="sym-1678403"></a>

## boost::iostreams::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 56 · function

```
bool boost::iostreams::putback(T & t,typename char_type_of<T>::type c)
```

AST · строки 56–57

```
57 Возвращает detail::read_device_impl<T>::putback(detail::unwrap(t), c)
```

<a id="sym-1678404"></a>

## boost::iostreams::detail::check_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 64 · function

```
std::streamsize boost::iostreams::detail::check_eof(std::streamsize n)
```

AST · строки 64–64

```
64 Возвращает n != 0 ? n : -1
```

<a id="sym-1678405"></a>

## boost::iostreams::detail::true_eof_impl::true_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 73 · function

```
bool boost::iostreams::detail::true_eof_impl::true_eof(T & t)
```

Возвращает результат t.true_eof без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает t.true_eof()
```

<a id="sym-1678406"></a>

## boost::iostreams::detail::true_eof_impl::true_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 79 · function

```
bool boost::iostreams::detail::true_eof_impl::true_eof(T &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-1678407"></a>

## boost::iostreams::detail::true_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 83 · function

```
bool boost::iostreams::detail::true_eof(T & t)
```

AST · строки 83–87

```
85 Объявляет — const bool linked = is_linked<T>::value;
86 Возвращает true_eof_impl<linked>::true_eof(t)
```

<a id="sym-1678408"></a>

## boost::iostreams::detail::read_device_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 108 · function

```
int_type_of<T>::type boost::iostreams::detail::read_device_impl::get(T & t)
```

Возвращает результат t.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–109

```
109 Возвращает t.get()
```

<a id="sym-1678409"></a>

## boost::iostreams::detail::read_device_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 113 · function

```
std::streamsize boost::iostreams::detail::read_device_impl::read(T & t,typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 113–114

```
114 Возвращает check_eof(t.rdbuf()->sgetn(s, n))
```

<a id="sym-1678410"></a>

## boost::iostreams::detail::read_device_impl::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 117 · function

```
bool boost::iostreams::detail::read_device_impl::putback(T & t,typename char_type_of<T>::type c)
```

AST с фрагментами · строки 117–123

```
119 Операция — typedef typename char_type_of<T>::type char_type;
120 Операция — typedef BOOST_IOSTREAMS_CHAR_TRAITS(char_type)
120 Операция — traits_type
121 Возвращает !traits_type::eq_int_type( t.rdbuf()->sputbackc(c), traits_type::eof() )
```

<a id="sym-1678411"></a>

## boost::iostreams::detail::read_device_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 130 · function

```
int_type_of<T>::type boost::iostreams::detail::read_device_impl::get(T & t)
```

AST · строки 130–139

```
132 Операция — typedef typename char_type_of<T>::type char_type;
133 Операция — typedef iostreams::char_traits<char_type> traits_type;
134 Объявляет — typename int_type_of<T>::type c;
135 Возвращает !traits_type::is_eof(c = t.sbumpc()) || detail::true_eof(t) ? c : traits_type::would_block()
```

<a id="sym-1678412"></a>

## boost::iostreams::detail::read_device_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 143 · function

```
std::streamsize boost::iostreams::detail::read_device_impl::read(T & t,typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 143–151

```
145 Объявляет — std::streamsize amt;
146 Возвращает (amt = t.sgetn(s, n)) != 0 ? amt : detail::true_eof(t) ? -1 : 0
```

<a id="sym-1678413"></a>

## boost::iostreams::detail::read_device_impl::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 154 · function

```
bool boost::iostreams::detail::read_device_impl::putback(T & t,typename char_type_of<T>::type c)
```

AST · строки 154–159

```
156 Операция — typedef typename char_type_of<T>::type char_type;
157 Операция — typedef iostreams::char_traits<char_type> traits_type;
158 Возвращает !traits_type::is_eof(t.sputbackc(c))
```

<a id="sym-1678414"></a>

## boost::iostreams::detail::read_device_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 166 · function

```
int_type_of<T>::type boost::iostreams::detail::read_device_impl::get(T & t)
```

AST · строки 166–177

```
168 Операция — typedef typename char_type_of<T>::type char_type;
169 Операция — typedef iostreams::char_traits<char_type> traits_type;
170 Объявляет — char_type c;
171 Объявляет — std::streamsize amt;
172 Возвращает (amt = t.read(&c, 1)) == 1 ? traits_type::to_int_type(c) : amt == -1 ? traits_type::eof() : traits_type::would_block()
```

<a id="sym-1678415"></a>

## boost::iostreams::detail::read_device_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 181 · function

```
std::streamsize boost::iostreams::detail::read_device_impl::read(T & t,typename char_type_of<T>::type * s,std::streamsize n)
```

Возвращает результат t.read с аргументами s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–182

```
182 Возвращает t.read(s, n)
```

<a id="sym-1678416"></a>

## boost::iostreams::detail::read_device_impl::putback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 185 · function

```
bool boost::iostreams::detail::read_device_impl::putback(T & t,typename char_type_of<T>::type c)
```

Возвращает результат t.putback с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает t.putback(c)
```

<a id="sym-1678417"></a>

## boost::iostreams::detail::read_filter_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 210 · function

```
std::streamsize boost::iostreams::detail::read_filter_impl::read(T & t,Source & src,typename char_type_of<T>::type * s,std::streamsize n)
```

Возвращает результат t.read с аргументами src, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–212

```
212 Возвращает t.read(src, s, n)
```

<a id="sym-1678418"></a>

## boost::iostreams::detail::read_filter_impl::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/read.hpp, строка 218 · function

```
std::streamsize boost::iostreams::detail::read_filter_impl::read(T & t,Source & src,typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 218–232

```
221 Операция — typedef typename char_type_of<T>::type char_type;
222 Операция — typedef iostreams::char_traits<char_type> traits_type;
223 Цикл — for (std::streamsize off = 0; off < n; ++off)
224   Объявляет — typename traits_type::int_type c = t.get(src);
225   Если (traits_type::is_eof(c))
226     Возвращает check_eof(off)
227   Если (traits_type::would_block(c))
228     Возвращает off
229   Записывает в s[off] значение traits_type::to_char_type(c)
231 Возвращает n
```

<a id="sym-1678419"></a>

## boost::iostreams::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/seek.hpp, строка 43 · function

```
std::streampos boost::iostreams::seek(T & t,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 43–48

```
46 Объявляет — using namespace detail;
47 Возвращает seek_device_impl<T>::seek(detail::unwrap(t), off, way, which)
```

<a id="sym-1678420"></a>

## boost::iostreams::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/seek.hpp, строка 52 · function

```
std::streampos boost::iostreams::seek(T & t,Device & dev,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 52–57

```
55 Объявляет — using namespace detail;
56 Возвращает seek_filter_impl<T>::seek(detail::unwrap(t), dev, off, way, which)
```

<a id="sym-1678421"></a>

## boost::iostreams::detail::seek_impl_basic_ios::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/seek.hpp, строка 80 · function

```
std::streampos boost::iostreams::detail::seek_impl_basic_ios::seek(T & t,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

AST · строки 80–92

```
84 Если ( way == BOOST_IOS::beg && ( off < integer_traits<std::streamoff>::const_min || off > integer_traits<std::streamoff>::const_max ) )
88   Возвращает t.rdbuf()->pubseekpos(offset_to_position(off))
89 Иначе
90   Возвращает t.rdbuf()->pubseekoff(off, way, which)
```

<a id="sym-1678422"></a>

## boost::iostreams::detail::seek_device_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/seek.hpp, строка 107 · function

```
std::streampos boost::iostreams::detail::seek_device_impl::seek(T & t,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

AST · строки 107–119

```
111 Если ( way == BOOST_IOS::beg && ( off < integer_traits<std::streamoff>::const_min || off > integer_traits<std::streamoff>::const_max ) )
115   Возвращает t.BOOST_IOSTREAMS_PUBSEEKPOS(offset_to_position(off))
116 Иначе
117   Возвращает t.BOOST_IOSTREAMS_PUBSEEKOFF(off, way, which)
```

<a id="sym-1678423"></a>

## boost::iostreams::detail::seek_device_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/seek.hpp, строка 125 · function

```
std::streampos boost::iostreams::detail::seek_device_impl::seek(T & t,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

Возвращает результат t.seek с аргументами off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
128 Возвращает t.seek(off, way, which)
```

<a id="sym-1678424"></a>

## boost::iostreams::detail::seek_device_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/seek.hpp, строка 134 · function

```
std::streampos boost::iostreams::detail::seek_device_impl::seek(T & t,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode)
```

Возвращает результат t.seek с аргументами off, way. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
137 Возвращает t.seek(off, way)
```

<a id="sym-1678425"></a>

## boost::iostreams::detail::seek_filter_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/seek.hpp, строка 157 · function

```
std::streampos boost::iostreams::detail::seek_filter_impl::seek(T & t,Device & d,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode which)
```

Возвращает результат t.seek с аргументами d, off, way, which. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–161

```
161 Возвращает t.seek(d, off, way, which)
```

<a id="sym-1678426"></a>

## boost::iostreams::detail::seek_filter_impl::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/seek.hpp, строка 167 · function

```
std::streampos boost::iostreams::detail::seek_filter_impl::seek(T & t,Device & d,stream_offset off,BOOST_IOS::seekdir way,BOOST_IOS::openmode)
```

Возвращает результат t.seek с аргументами d, off, way. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–171

```
171 Возвращает t.seek(d, off, way)
```

<a id="sym-1678427"></a>

## boost::iostreams::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/skip.hpp, строка 33 · function

```
void boost::iostreams::detail::skip(Device & dev,stream_offset off,mpl::true_)
```

Передаёт управление iostreams::seek с аргументами dev, off, BOOST_IOS::cur. Сам вызов записан как отдельная инструкция.

AST · строки 33–34

```
34 Вызывает iostreams::seek(dev, off, BOOST_IOS::cur)
```

<a id="sym-1678428"></a>

## boost::iostreams::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/skip.hpp, строка 37 · function

```
void boost::iostreams::detail::skip(Device & dev,stream_offset off,mpl::false_)
```

AST · строки 37–48

```
39 Операция — typedef typename char_type_of<Device>::type char_type;
40 Операция — typedef iostreams::char_traits<char_type> traits_type;
41 Цикл — for (stream_offset z = 0; z < off; )
42   Объявляет — typename traits_type::int_type c;
43   Если (traits_type::is_eof(c = iostreams::get(dev)))
44     Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("bad skip offset"))
45   Если (!traits_type::would_block(c))
46     Операция — ++z
```

<a id="sym-1678429"></a>

## boost::iostreams::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/skip.hpp, строка 51 · function

```
void boost::iostreams::detail::skip(Filter & flt,Device & dev,stream_offset off,BOOST_IOS::openmode which,mpl::true_)
```

Передаёт управление boost::iostreams::seek с аргументами flt, dev, off, BOOST_IOS::cur, which. Сам вызов записан как отдельная инструкция.

AST · строки 51–53

```
53 Вызывает boost::iostreams::seek(flt, dev, off, BOOST_IOS::cur, which)
```

<a id="sym-1678430"></a>

## boost::iostreams::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/skip.hpp, строка 56 · function

```
void boost::iostreams::detail::skip(Filter & flt,Device & dev,stream_offset off,BOOST_IOS::openmode,mpl::false_)
```

AST · строки 56–68

```
59 Операция — typedef typename char_type_of<Device>::type char_type;
60 Объявляет — char_type c;
61 Цикл — for (stream_offset z = 0; z < off; )
62   Объявляет — std::streamsize amt;
63   Если ((amt = iostreams::read(flt, dev, &c, 1)) == -1)
64     Вызывает boost::throw_exception(BOOST_IOSTREAMS_FAILURE("bad skip offset"))
65   Если (amt == 1)
66     Операция — ++z
```

<a id="sym-1678431"></a>

## boost::iostreams::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/skip.hpp, строка 73 · function

```
void boost::iostreams::skip(Device & dev,stream_offset off)
```

AST · строки 73–84

```
75 Операция — typedef typename mode_of<Device>::type mode;
76 Операция — typedef mpl::or_< is_convertible<mode, input_seekable>, is_convertible<mode, output_seekable> > can_seek;
80 Вызывает BOOST_STATIC_ASSERT( (can_seek::value || is_convertible<mode, input>::value) )
83 Вызывает detail::skip(dev, off, can_seek())
```

<a id="sym-1678432"></a>

## boost::iostreams::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/skip.hpp, строка 87 · function

```
void boost::iostreams::skip(Filter & flt,Device & dev,stream_offset off,BOOST_IOS::openmode which=BOOST_IOS::in|BOOST_IOS::out)
```

AST · строки 87–108

```
90 Операция — typedef typename mode_of<Filter>::type filter_mode;
91 Операция — typedef typename mode_of<Device>::type device_mode;
92 Операция — typedef mpl::or_< mpl::and_< is_convertible<filter_mode, input_seekable>, is_convertible<device_mode, input_seekable> >, mpl::and_< is_convertible<filter_mode, output_seekable>, is_convertible<device_mode, output_seekable> > > can_seek;
102 Вызывает BOOST_STATIC_ASSERT( ( can_seek::value || (is_convertible<filter_mode, input>::value && is_convertible<device_mode, input>::value) ) )
107 Вызывает detail::skip(flt, dev, off, which, can_seek())
```

<a id="sym-1678433"></a>

## boost::iostreams::detail::stream_base::stream_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 90 · function

```
boost::iostreams::detail::stream_base::stream_base()
```

AST · строки 90–90

```
90 Инициализирует — : pbase_type(), stream_type(&member)
90 Пустое тело функции.
```

<a id="sym-1678434"></a>

## boost::iostreams::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 143 · function

```
boost::iostreams::stream::stream()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1678435"></a>

## boost::iostreams::stream::BOOST_IOSTREAMS_FORWARD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 144 · function

```
boost::iostreams::stream::BOOST_IOSTREAMS_FORWARD(stream,open_impl,Device,BOOST_IOSTREAMS_PUSH_PARAMS,BOOST_IOSTREAMS_PUSH_ARGS)
```

Возвращает результат this->member.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–147

```
147 Возвращает this->member.is_open()
```

<a id="sym-1678436"></a>

## boost::iostreams::stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 148 · function

```
void boost::iostreams::stream::close()
```

Передаёт управление this->member.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–148

```
148 Вызывает this->member.close()
```

<a id="sym-1678437"></a>

## boost::iostreams::stream::auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 149 · function

```
bool boost::iostreams::stream::auto_close() const
```

Возвращает результат this->member.auto_close без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает this->member.auto_close()
```

<a id="sym-1678438"></a>

## boost::iostreams::stream::set_auto_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 150 · function

```
void boost::iostreams::stream::set_auto_close(bool close)
```

Передаёт управление this->member.set_auto_close с аргументами close. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает this->member.set_auto_close(close)
```

<a id="sym-1678439"></a>

## boost::iostreams::stream::strict_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 151 · function

```
bool boost::iostreams::stream::strict_sync()
```

Возвращает результат this->member.strict_sync без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает this->member.strict_sync()
```

<a id="sym-1678440"></a>

## boost::iostreams::stream::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 152 · function

```
Device & boost::iostreams::stream::operator *()
```

Границы Ctags · строки 152–152

```
152 Возвращает *this->member
```

<a id="sym-1678441"></a>

## boost::iostreams::stream::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 153 · function

```
Device * boost::iostreams::stream::operator ->()
```

AST · строки 153–153

```
153 Возвращает &*this->member
```

<a id="sym-1678442"></a>

## boost::iostreams::stream::component

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 154 · function

```
Device * boost::iostreams::stream::component()
```

Возвращает результат this->member.component без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает this->member.component()
```

<a id="sym-1678443"></a>

## boost::iostreams::stream::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream.hpp, строка 156 · function

```
void boost::iostreams::stream::open_impl(const Device & dev BOOST_IOSTREAMS_PUSH_PARAMS ())
```

AST с фрагментами · строки 156–160

```
158 Вызывает this->clear()
159 Вызывает this->member.open(dev BOOST_IOSTREAMS_PUSH_ARGS())
```

<a id="sym-1678444"></a>

## boost::iostreams::stream_buffer::stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream_buffer.hpp, строка 86 · function

```
boost::iostreams::stream_buffer::stream_buffer()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1678445"></a>

## boost::iostreams::stream_buffer::~stream_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream_buffer.hpp, строка 87 · function

```
boost::iostreams::stream_buffer::~stream_buffer()
```

AST · строки 87–93

```
89 Защищённый блок — try
90   Если (this->is_open() && this->auto_close())
91     Вызывает this->close()
92   Обработчик исключения — catch (...)
```

<a id="sym-1678446"></a>

## boost::iostreams::stream_buffer::BOOST_IOSTREAMS_FORWARD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream_buffer.hpp, строка 94 · function

```
boost::iostreams::stream_buffer::BOOST_IOSTREAMS_FORWARD(stream_buffer,open_impl,T,BOOST_IOSTREAMS_PUSH_PARAMS,BOOST_IOSTREAMS_PUSH_ARGS)
```

Границы Ctags · строки 94–97

```
97 Возвращает *this->component()
```

<a id="sym-1678447"></a>

## boost::iostreams::stream_buffer::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream_buffer.hpp, строка 98 · function

```
T * boost::iostreams::stream_buffer::operator ->()
```

Возвращает результат this->component без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает this->component()
```

<a id="sym-1678448"></a>

## boost::iostreams::stream_buffer::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/stream_buffer.hpp, строка 100 · function

```
void boost::iostreams::stream_buffer::open_impl(const T & t BOOST_IOSTREAMS_PUSH_PARAMS ())
```

AST с фрагментами · строки 100–107

```
102 Если (this->is_open())
103   Вызывает boost::throw_exception( BOOST_IOSTREAMS_FAILURE("already open") )
106 Фрагмент с неоднозначным синтаксисом — base_type::open(t BOOST_IOSTREAMS_PUSH_ARGS())
106 Операция — ;
```

<a id="sym-1678449"></a>

## boost::iostreams::tee_filter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 51 · prototype

```
boost::iostreams::tee_filter::BOOST_STATIC_ASSERT(is_device<Device>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1678450"></a>

## boost::iostreams::tee_filter::tee_filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 58 · function

```
boost::iostreams::tee_filter::tee_filter(param_type dev)
```

AST · строки 58–60

```
59 Инициализирует — : detail::filter_adapter<Device>(dev)
60 Пустое тело функции.
```

<a id="sym-1678451"></a>

## boost::iostreams::tee_filter::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 63 · function

```
std::streamsize boost::iostreams::tee_filter::read(Source & src,char_type * s,std::streamsize n)
```

AST · строки 63–72

```
65 Объявляет — std::streamsize result = iostreams::read(src, s, n);
66 Если (result != -1)
67   Объявляет — std::streamsize result2 = iostreams::write(this->component(), s, result);
68   Операция — (void) result2
69   Вызывает BOOST_ASSERT(result == result2)
71 Возвращает result
```

<a id="sym-1678452"></a>

## boost::iostreams::tee_filter::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 75 · function

```
std::streamsize boost::iostreams::tee_filter::write(Sink & snk,const char_type * s,std::streamsize n)
```

AST · строки 75–82

```
77 Объявляет — std::streamsize result = iostreams::write(snk, s, n);
78 Объявляет — std::streamsize result2 = iostreams::write(this->component(), s, result);
79 Операция — (void) result2
80 Вызывает BOOST_ASSERT(result == result2)
81 Возвращает result
```

<a id="sym-1678453"></a>

## boost::iostreams::tee_filter::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 85 · function

```
void boost::iostreams::tee_filter::close(Next &,BOOST_IOS::openmode)
```

AST · строки 85–88

```
87 Вызывает detail::close_all(this->component())
```

<a id="sym-1678454"></a>

## boost::iostreams::tee_filter::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 91 · function

```
bool boost::iostreams::tee_filter::flush(Sink & snk)
```

AST · строки 91–96

```
93 Объявляет — bool r1 = iostreams::flush(snk);
94 Объявляет — bool r2 = iostreams::flush(this->component());
95 Возвращает r1 && r2
```

<a id="sym-1678455"></a>

## boost::iostreams::tee_device::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 124 · prototype

```
boost::iostreams::tee_device::BOOST_STATIC_ASSERT(is_device<Device>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Употребления имени в той же области · [строка 151](symbols-1679.md#sym-1678458) · [строка 167](symbols-1679.md#sym-1678459)

<a id="sym-1678456"></a>

## boost::iostreams::tee_device::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 125 · prototype

```
boost::iostreams::tee_device::BOOST_STATIC_ASSERT(is_device<Sink>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Употребления имени в той же области · [строка 151](symbols-1679.md#sym-1678458) · [строка 167](symbols-1679.md#sym-1678459)

<a id="sym-1678457"></a>

## boost::iostreams::tee_device::tee_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 146 · function

```
boost::iostreams::tee_device::tee_device(device_param device,sink_param sink)
```

AST · строки 146–148

```
147 Инициализирует — : dev_(device), sink_(sink)
148 Пустое тело функции.
```

<a id="sym-1678458"></a>

## boost::iostreams::tee_device::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 149 · function

```
std::streamsize boost::iostreams::tee_device::read(char_type * s,std::streamsize n)
```

AST с фрагментами · строки 149–164

```
151 Вызывает BOOST_STATIC_ASSERT(( is_convertible< BOOST_DEDUCED_TYPENAME iostreams::category_of<Device>::type, input >::value ))
156 Объявляет — std::streamsize result1 = iostreams::read(dev_, s, n);
157 Если (result1 != -1)
158   Объявляет — std::streamsize result2 = iostreams::write(sink_, s, result1);
159   Операция — (void) result1
160   Операция — (void) result2
161   Вызывает BOOST_ASSERT(result1 == result2)
163 Возвращает result1
```

<a id="sym-1678459"></a>

## boost::iostreams::tee_device::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 165 · function

```
std::streamsize boost::iostreams::tee_device::write(const char_type * s,std::streamsize n)
```

AST с фрагментами · строки 165–178

```
167 Вызывает BOOST_STATIC_ASSERT(( is_convertible< BOOST_DEDUCED_TYPENAME iostreams::category_of<Device>::type, output >::value ))
172 Объявляет — std::streamsize result1 = iostreams::write(dev_, s, n);
173 Объявляет — std::streamsize result2 = iostreams::write(sink_, s, n);
174 Операция — (void) result1
175 Операция — (void) result2
176 Вызывает BOOST_ASSERT(result1 == n && result2 == n)
177 Возвращает n
```

<a id="sym-1678460"></a>

## boost::iostreams::tee_device::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 179 · function

```
void boost::iostreams::tee_device::close()
```

AST · строки 179–183

```
181 Вызывает detail::execute_all( detail::call_close_all(dev_), detail::call_close_all(sink_) )
```

<a id="sym-1678461"></a>

## boost::iostreams::tee_device::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 184 · function

```
bool boost::iostreams::tee_device::flush()
```

AST · строки 184–189

```
186 Объявляет — bool r1 = iostreams::flush(dev_);
187 Объявляет — bool r2 = iostreams::flush(sink_);
188 Возвращает r1 && r2
```

<a id="sym-1678462"></a>

## boost::iostreams::tee_device::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 191 · function

```
void boost::iostreams::tee_device::imbue(const Locale & loc)
```

AST · строки 191–195

```
193 Вызывает iostreams::imbue(dev_, loc)
194 Вызывает iostreams::imbue(sink_, loc)
```

<a id="sym-1678463"></a>

## boost::iostreams::tee_device::optimal_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 196 · function

```
std::streamsize boost::iostreams::tee_device::optimal_buffer_size() const
```

AST · строки 196–200

```
198 Возвращает (std::max) ( iostreams::optimal_buffer_size(dev_), iostreams::optimal_buffer_size(sink_) )
```

<a id="sym-1678464"></a>

## boost::iostreams::tee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 207 · function

```
tee_filter<Sink> boost::iostreams::tee(Sink & snk)
```

AST · строки 207–208

```
208 Возвращает tee_filter<Sink>(snk)
```

<a id="sym-1678465"></a>

## boost::iostreams::tee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 211 · function

```
tee_filter<Sink> boost::iostreams::tee(const Sink & snk)
```

AST · строки 211–212

```
212 Возвращает tee_filter<Sink>(snk)
```

<a id="sym-1678466"></a>

## boost::iostreams::tee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 215 · function

```
tee_device<Device,Sink> boost::iostreams::tee(Device & dev,Sink & sink)
```

AST · строки 215–216

```
216 Возвращает tee_device<Device, Sink>(dev, sink)
```

<a id="sym-1678467"></a>

## boost::iostreams::tee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 219 · function

```
tee_device<Device,Sink> boost::iostreams::tee(const Device & dev,Sink & sink)
```

AST · строки 219–220

```
220 Возвращает tee_device<Device, Sink>(dev, sink)
```

<a id="sym-1678468"></a>

## boost::iostreams::tee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 223 · function

```
tee_device<Device,Sink> boost::iostreams::tee(Device & dev,const Sink & sink)
```

AST · строки 223–224

```
224 Возвращает tee_device<Device, Sink>(dev, sink)
```

<a id="sym-1678469"></a>

## boost::iostreams::tee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/tee.hpp, строка 227 · function

```
tee_device<Device,Sink> boost::iostreams::tee(const Device & dev,const Sink & sink)
```

AST · строки 227–228

```
228 Возвращает tee_device<Device, Sink>(dev, sink)
```

<a id="sym-1678470"></a>

## boost::iostreams::get_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/traits.hpp, строка 267 · function

```
category_of<T>::type boost::iostreams::get_category(const T &)
```

AST · строки 267–268

```
268 Операция — typedef typename category_of<T>::type category;
268 Возвращает category()
```

<a id="sym-1678471"></a>

## boost::iostreams::detail::io_mode_id::BOOST_SELECT_BY_SIZE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/traits.hpp, строка 308 · prototype

```
boost::iostreams::detail::io_mode_id::BOOST_SELECT_BY_SIZE(int,value,detail::io_mode_impl_helper (category ()))
```

[Одноимённые определения макроса](macros.md#macro-135)

<a id="sym-1678472"></a>

## boost::iostreams::detail::has_trait_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/traits.hpp, строка 331 · prototype

```
boost::iostreams::detail::has_trait_impl::BOOST_STATIC_CONSTANT(bool,value=(is_convertible<category,Tag>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1678473"></a>

## boost::iostreams::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 43 · function

```
bool boost::iostreams::put(T & t,typename char_type_of<T>::type c)
```

AST · строки 43–44

```
44 Возвращает detail::write_device_impl<T>::put(detail::unwrap(t), c)
```

<a id="sym-1678474"></a>

## boost::iostreams::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 47 · function

```
std::streamsize boost::iostreams::write(T & t,const typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 47–49

```
49 Возвращает detail::write_device_impl<T>::write(detail::unwrap(t), s, n)
```

<a id="sym-1678475"></a>

## boost::iostreams::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 53 · function

```
std::streamsize boost::iostreams::write(T & t,Sink & snk,const typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 53–55

```
55 Возвращает detail::write_filter_impl<T>::write(detail::unwrap(t), snk, s, n)
```

<a id="sym-1678476"></a>

## boost::iostreams::detail::write_device_impl::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 78 · function

```
bool boost::iostreams::detail::write_device_impl::put(T & t,typename char_type_of<T>::type c)
```

AST с фрагментами · строки 78–84

```
80 Операция — typedef typename char_type_of<T>::type char_type;
81 Операция — typedef BOOST_IOSTREAMS_CHAR_TRAITS(char_type)
81 Операция — traits_type
82 Возвращает !traits_type::eq_int_type( t.rdbuf()->sputc(c), traits_type::eof() )
```

<a id="sym-1678477"></a>

## boost::iostreams::detail::write_device_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 87 · function

```
std::streamsize boost::iostreams::detail::write_device_impl::write(T & t,const typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 87–89

```
89 Возвращает t.rdbuf()->sputn(s, n)
```

<a id="sym-1678478"></a>

## boost::iostreams::detail::write_device_impl::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 95 · function

```
bool boost::iostreams::detail::write_device_impl::put(T & t,typename char_type_of<T>::type c)
```

AST с фрагментами · строки 95–100

```
97 Операция — typedef typename char_type_of<T>::type char_type;
98 Операция — typedef BOOST_IOSTREAMS_CHAR_TRAITS(char_type)
98 Операция — traits_type
99 Возвращает !traits_type::eq_int_type(t.sputc(c), traits_type::eof())
```

<a id="sym-1678479"></a>

## boost::iostreams::detail::write_device_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 103 · function

```
std::streamsize boost::iostreams::detail::write_device_impl::write(T & t,const typename char_type_of<T>::type * s,std::streamsize n)
```

Возвращает результат t.sputn с аргументами s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
105 Возвращает t.sputn(s, n)
```

<a id="sym-1678480"></a>

## boost::iostreams::detail::write_device_impl::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 111 · function

```
bool boost::iostreams::detail::write_device_impl::put(T & t,typename char_type_of<T>::type c)
```

AST · строки 111–112

```
112 Возвращает t.write(&c, 1) == 1
```

<a id="sym-1678481"></a>

## boost::iostreams::detail::write_device_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 116 · function

```
std::streamsize boost::iostreams::detail::write_device_impl::write(T & t,const typename char_type_of<T>::type * s,std::streamsize n)
```

Возвращает результат t.write с аргументами s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–117

```
117 Возвращает t.write(s, n)
```

<a id="sym-1678482"></a>

## boost::iostreams::detail::write_filter_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 140 · function

```
std::streamsize boost::iostreams::detail::write_filter_impl::write(T & t,Sink & snk,const typename char_type_of<T>::type * s,std::streamsize n)
```

Возвращает результат t.write с аргументами snk, s, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
142 Возвращает t.write(snk, s, n)
```

<a id="sym-1678483"></a>

## boost::iostreams::detail::write_filter_impl::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iostreams/write.hpp, строка 149 · function

```
std::streamsize boost::iostreams::detail::write_filter_impl::write(T & t,Sink & snk,const typename char_type_of<T>::type * s,std::streamsize n)
```

AST · строки 149–156

```
152 Цикл — for (std::streamsize off = 0; off < n; ++off)
153   Если (!t.put(snk, s[off]))
154     Возвращает off
155 Возвращает n
```

<a id="sym-1678484"></a>

## boost::iterators::detail::advance_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/advance.hpp, строка 18 · function

```
BOOST_CXX14_CONSTEXPR void boost::iterators::detail::advance_impl(InputIterator & it,Distance n,incrementable_traversal_tag)
```

AST · строки 18–25

```
20 Цикл с условием — while (n > 0)
22   Операция — ++it
23   Операция — --n
```

<a id="sym-1678485"></a>

## boost::iterators::detail::advance_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/advance.hpp, строка 28 · function

```
BOOST_CXX14_CONSTEXPR void boost::iterators::detail::advance_impl(BidirectionalIterator & it,Distance n,bidirectional_traversal_tag)
```

AST · строки 28–46

```
30 Если (n >= 0)
32   Цикл с условием — while (n > 0)
34     Операция — ++it
35     Операция — --n
38 Иначе
40   Цикл с условием — while (n < 0)
42     Операция — --it
43     Операция — ++n
```

<a id="sym-1678486"></a>

## boost::iterators::detail::advance_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/advance.hpp, строка 49 · function

```
BOOST_CXX14_CONSTEXPR void boost::iterators::detail::advance_impl(RandomAccessIterator & it,Distance n,random_access_traversal_tag)
```

AST · строки 49–52

```
51 Обновляет it операцией += с n
```

<a id="sym-1678487"></a>

## boost::iterators::advance_adl_barrier::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/advance.hpp, строка 59 · function

```
BOOST_CXX14_CONSTEXPR void boost::iterators::advance_adl_barrier::advance(InputIterator & it,Distance n)
```

AST с фрагментами · строки 59–62

```
61 Фрагмент с неоднозначным синтаксисом — detail::advance_impl(it, n, typename iterator_traversal< InputIterator >::type())
61 Операция — ;
```

<a id="sym-1678488"></a>

## boost::iterators::detail::iterator_distance::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 139 · function

```
Difference boost::iterators::detail::iterator_distance::distance(Incrementable1 x,Incrementable2 y)
```

AST · строки 139–142

```
141 Возвращает y - x
```

<a id="sym-1678489"></a>

## boost::iterators::detail::number_distance::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 149 · function

```
Difference boost::iterators::detail::number_distance::distance(Incrementable1 x,Incrementable2 y)
```

Возвращает результат boost::detail::numeric_distance с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает boost::detail::numeric_distance(x, y)
```

<a id="sym-1678490"></a>

## boost::iterators::counting_iterator::counting_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 176 · prototype

```
boost::iterators::counting_iterator::counting_iterator()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678491"></a>

## boost::iterators::counting_iterator::counting_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 178 · prototype

```
boost::iterators::counting_iterator::counting_iterator(counting_iterator const &)
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678492"></a>

## boost::iterators::counting_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 179 · prototype

```
counting_iterator & boost::iterators::counting_iterator::operator =(counting_iterator const &)
```

Явное объявление · строки 179–179

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1678493"></a>

## boost::iterators::counting_iterator::counting_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 181 · function

```
boost::iterators::counting_iterator::counting_iterator(Incrementable x)
```

AST · строки 181–184

```
181 Инициализирует — : super_t(x)
183 Пустое тело функции.
```

<a id="sym-1678494"></a>

## boost::iterators::counting_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 187 · function

```
reference boost::iterators::counting_iterator::dereference() const
```

Возвращает результат this->base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает this->base_reference()
```

<a id="sym-1678495"></a>

## boost::iterators::counting_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 194 · function

```
difference_type boost::iterators::counting_iterator::distance_to(counting_iterator<OtherIncrementable,CategoryOrTraversal,Difference> const & y) const
```

AST · строки 194–203

```
196 Операция — using distance_traits = typename std::conditional< detail::is_numeric< Incrementable >::value, detail::number_distance< difference_type, Incrementable, OtherIncrementable >, detail::iterator_distance< difference_type, Incrementable, OtherIncrementable > >::type;
202 Возвращает distance_traits::distance(this->base(), y.base())
```

<a id="sym-1678496"></a>

## boost::iterators::make_counting_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/counting_iterator.hpp, строка 208 · function

```
counting_iterator<Incrementable> boost::iterators::make_counting_iterator(Incrementable x)
```

AST · строки 208–211

```
210 Возвращает counting_iterator< Incrementable >(x)
```

<a id="sym-1678497"></a>

## boost::iterators::detail::distance_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/distance.hpp, строка 20 · function

```
BOOST_CXX14_CONSTEXPR typename iterator_difference<SinglePassIterator>::type boost::iterators::detail::distance_impl(SinglePassIterator first,SinglePassIterator last,single_pass_traversal_tag)
```

AST · строки 20–29

```
22 Объявляет — typename iterator_difference< SinglePassIterator >::type n = 0;
23 Цикл с условием — while (first != last)
25   Операция — ++first
26   Операция — ++n
28 Возвращает n
```

<a id="sym-1678498"></a>

## boost::iterators::detail::distance_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/distance.hpp, строка 33 · function

```
BOOST_CXX14_CONSTEXPR typename iterator_difference<RandomAccessIterator>::type boost::iterators::detail::distance_impl(RandomAccessIterator first,RandomAccessIterator last,random_access_traversal_tag)
```

AST · строки 33–36

```
35 Возвращает last - first
```

<a id="sym-1678499"></a>

## boost::iterators::distance_adl_barrier::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/distance.hpp, строка 44 · function

```
BOOST_CXX14_CONSTEXPR typename iterator_difference<SinglePassIterator>::type boost::iterators::distance_adl_barrier::distance(SinglePassIterator first,SinglePassIterator last)
```

AST с фрагментами · строки 44–47

```
46 Возвращает detail::distance_impl(first, last, typename iterator_traversal< SinglePassIterator >::type())
```

<a id="sym-1678500"></a>

## boost::iterators::filter_iterator::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 63 · prototype

```
boost::iterators::filter_iterator::storage::storage()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678501"></a>

## boost::iterators::filter_iterator::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 74 · function

```
boost::iterators::filter_iterator::storage::storage(Iter && end)
```

AST · строки 74–77

```
74 Инициализирует — : predicate_base(boost::empty_init_t{}), m_end(static_cast< Iterator&& >(end))
76 Пустое тело функции.
```

<a id="sym-1678502"></a>

## boost::iterators::filter_iterator::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 80 · function

```
boost::iterators::filter_iterator::storage::storage(Pred && pred,Iter && end)
```

AST · строки 80–83

```
80 Инициализирует — : predicate_base(boost::empty_init_t{}, static_cast< Pred&& >(pred)), m_end(static_cast< Iter&& >(end))
82 Пустое тело функции.
```

<a id="sym-1678503"></a>

## boost::iterators::filter_iterator::storage::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 85 · function

```
Predicate & boost::iterators::filter_iterator::storage::predicate()
```

Возвращает результат predicate_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает predicate_base::get()
```

<a id="sym-1678504"></a>

## boost::iterators::filter_iterator::storage::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 86 · function

```
Predicate const & boost::iterators::filter_iterator::storage::predicate() const
```

Возвращает результат predicate_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–86

```
86 Возвращает predicate_base::get()
```

<a id="sym-1678505"></a>

## boost::iterators::filter_iterator::filter_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 90 · prototype

```
boost::iterators::filter_iterator::filter_iterator()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678506"></a>

## boost::iterators::filter_iterator::filter_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 92 · function

```
boost::iterators::filter_iterator::filter_iterator(Predicate f,Iterator x,Iterator end=Iterator ())
```

AST · строки 92–96

```
92 Инициализирует — : super_t(static_cast< Iterator&& >(x)), m_storage(static_cast< Predicate&& >(f), static_cast< Iterator&& >(end))
95 Вызывает satisfy_predicate()
```

<a id="sym-1678507"></a>

## boost::iterators::filter_iterator::filter_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 99 · function

```
boost::iterators::filter_iterator::filter_iterator(Iterator x,Iterator end=Iterator ())
```

AST · строки 99–103

```
99 Инициализирует — : super_t(static_cast< Iterator&& >(x)), m_storage(static_cast< Iterator&& >(end))
102 Вызывает satisfy_predicate()
```

<a id="sym-1678508"></a>

## boost::iterators::filter_iterator::filter_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 106 · function

```
boost::iterators::filter_iterator::filter_iterator(filter_iterator<Predicate,OtherIterator> const & t)
```

AST · строки 106–108

```
106 Инициализирует — : super_t(t.base()), m_storage(t.m_storage.predicate(), m_storage.m_end)
108 Пустое тело функции.
```

<a id="sym-1678509"></a>

## boost::iterators::filter_iterator::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 110 · function

```
Predicate boost::iterators::filter_iterator::predicate() const
```

Возвращает результат m_storage.predicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает m_storage.predicate()
```

<a id="sym-1678510"></a>

## boost::iterators::filter_iterator::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 111 · function

```
Iterator boost::iterators::filter_iterator::end() const
```

AST · строки 111–111

```
111 Возвращает m_storage.m_end
```

<a id="sym-1678511"></a>

## boost::iterators::filter_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 114 · function

```
void boost::iterators::filter_iterator::increment()
```

AST · строки 114–118

```
116 Операция — ++(this->base_reference())
117 Вызывает satisfy_predicate()
```

<a id="sym-1678512"></a>

## boost::iterators::filter_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 120 · function

```
void boost::iterators::filter_iterator::decrement()
```

AST · строки 120–123

```
122 Цикл с условием — while (!m_storage.predicate()(*--(this->base_reference())))
```

<a id="sym-1678513"></a>

## boost::iterators::filter_iterator::satisfy_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 125 · function

```
void boost::iterators::filter_iterator::satisfy_predicate()
```

AST · строки 125–129

```
127 Цикл с условием — while (this->base() != m_storage.m_end && !m_storage.predicate()(*this->base()))
128   Операция — ++(this->base_reference())
```

<a id="sym-1678514"></a>

## boost::iterators::make_filter_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 136 · function

```
filter_iterator<Predicate,Iterator> boost::iterators::make_filter_iterator(Predicate f,Iterator x,Iterator end=Iterator ())
```

AST · строки 136–139

```
138 Возвращает filter_iterator< Predicate, Iterator >(static_cast< Predicate&& >(f), static_cast< Iterator&& >(x), static_cast< Iterator&& >(end))
```

<a id="sym-1678515"></a>

## boost::iterators::make_filter_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/filter_iterator.hpp, строка 145 · function

```
std::enable_if<std::is_class<Predicate>::value,filter_iterator<Predicate,Iterator>>::type boost::iterators::make_filter_iterator(Iterator x,Iterator end=Iterator ())
```

AST · строки 145–148

```
147 Возвращает filter_iterator< Predicate, Iterator >(static_cast< Iterator&& >(x), static_cast< Iterator&& >(end))
```

<a id="sym-1678516"></a>

## boost::iterators::detail::function_object_input_iterator::function_object_input_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 50 · function

```
boost::iterators::detail::function_object_input_iterator::function_object_input_iterator(function_arg_type f,Input state)
```

AST · строки 50–52

```
50 Инициализирует — : m_f(std::addressof(f)), m_state(state)
52 Пустое тело функции.
```

<a id="sym-1678517"></a>

## boost::iterators::detail::function_pointer_input_iterator::function_pointer_input_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 74 · function

```
boost::iterators::detail::function_pointer_input_iterator::function_pointer_input_iterator(function_arg_type f,Input state)
```

AST · строки 74–76

```
74 Инициализирует — : m_f(f), m_state(state)
76 Пустое тело функции.
```

<a id="sym-1678518"></a>

## boost::iterators::function_input_iterator::function_input_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 108 · function

```
boost::iterators::function_input_iterator::function_input_iterator(function_arg_type f,Input i)
```

AST · строки 108–110

```
108 Инициализирует — : base_type(f, i)
110 Пустое тело функции.
```

<a id="sym-1678519"></a>

## boost::iterators::function_input_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 112 · function

```
void boost::iterators::function_input_iterator::increment()
```

AST · строки 112–119

```
114 Если (this->m_value)
115   Вызывает this->m_value.reset()
116 Иначе
117   Вызывает (*this->m_f)()
118 Операция — ++this->m_state
```

<a id="sym-1678520"></a>

## boost::iterators::function_input_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 121 · function

```
reference boost::iterators::function_input_iterator::dereference() const
```

AST · строки 121–126

```
123 Если (!this->m_value)
124   Записывает в this->m_value значение (*this->m_f)()
125 Возвращает this->m_value.get()
```

<a id="sym-1678521"></a>

## boost::iterators::function_input_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 128 · function

```
bool boost::iterators::function_input_iterator::equal(function_input_iterator const & other) const
```

AST · строки 128–131

```
130 Возвращает this->m_f == other.m_f && this->m_state == other.m_state
```

<a id="sym-1678522"></a>

## boost::iterators::make_function_input_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 135 · function

```
function_input_iterator<Function,Input> boost::iterators::make_function_input_iterator(Function & f,Input state)
```

AST · строки 135–138

```
137 Возвращает function_input_iterator< Function, Input >(f, state)
```

<a id="sym-1678523"></a>

## boost::iterators::make_function_input_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 141 · function

```
function_input_iterator<Function *,Input> boost::iterators::make_function_input_iterator(Function * f,Input state)
```

AST · строки 141–144

```
143 Возвращает function_input_iterator< Function*, Input >(f, state)
```

<a id="sym-1678524"></a>

## boost::iterators::infinite::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 148 · function

```
infinite & boost::iterators::infinite::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 148–148

```
148 Возвращает *this
```

<a id="sym-1678525"></a>

## boost::iterators::infinite::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 149 · function

```
infinite & boost::iterators::infinite::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 149–149

```
149 Возвращает *this
```

<a id="sym-1678526"></a>

## boost::iterators::infinite::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 150 · function

```
bool boost::iterators::infinite::operator ==(infinite &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-1678527"></a>

## boost::iterators::infinite::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_input_iterator.hpp, строка 151 · function

```
bool boost::iterators::infinite::operator ==(infinite const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-1678528"></a>

## boost::iterators::function_output_iterator::output_proxy::output_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 28 · function

```
boost::iterators::function_output_iterator::output_proxy::output_proxy(UnaryFunction & f)
```

AST · строки 28–30

```
28 Инициализирует — : m_f(f)
30 Пустое тело функции.
```

<a id="sym-1678529"></a>

## boost::iterators::function_output_iterator::output_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 36 · function

```
boost::iterators::function_output_iterator::output_proxy::operator =(T && value) const
```

AST · строки 36–40

```
38 Вызывает m_f(static_cast< T&& >(value))
39 Возвращает *this
```

<a id="sym-1678530"></a>

## boost::iterators::function_output_iterator::output_proxy::output_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 42 · prototype

```
boost::iterators::function_output_iterator::output_proxy::output_proxy(output_proxy const & that)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678531"></a>

## boost::iterators::function_output_iterator::output_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 43 · prototype

```
output_proxy & boost::iterators::function_output_iterator::output_proxy::operator =(output_proxy const &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1678532"></a>

## boost::iterators::function_output_iterator::function_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 60 · function

```
boost::iterators::function_output_iterator::function_output_iterator()
```

AST · строки 60–62

```
60 Инициализирует — : m_f()
62 Пустое тело функции.
```

<a id="sym-1678533"></a>

## boost::iterators::function_output_iterator::function_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 64 · function

```
boost::iterators::function_output_iterator::function_output_iterator(UnaryFunction const & f)
```

AST · строки 64–66

```
64 Инициализирует — : m_f(f)
66 Пустое тело функции.
```

<a id="sym-1678534"></a>

## boost::iterators::function_output_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 68 · function

```
output_proxy boost::iterators::function_output_iterator::operator *()
```

Возвращает результат output_proxy с аргументами m_f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает output_proxy(m_f)
```

<a id="sym-1678535"></a>

## boost::iterators::function_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 69 · function

```
function_output_iterator & boost::iterators::function_output_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 69–69

```
69 Возвращает *this
```

<a id="sym-1678536"></a>

## boost::iterators::function_output_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 70 · function

```
function_output_iterator & boost::iterators::function_output_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 70–70

```
70 Возвращает *this
```

<a id="sym-1678537"></a>

## boost::iterators::make_function_output_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/function_output_iterator.hpp, строка 77 · function

```
function_output_iterator<UnaryFunction> boost::iterators::make_function_output_iterator(UnaryFunction const & f=UnaryFunction ())
```

AST · строки 77–80

```
79 Возвращает function_output_iterator< UnaryFunction >(f)
```

<a id="sym-1678538"></a>

## boost::iterators::generator_iterator::generator_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/generator_iterator.hpp, строка 45 · function

```
boost::iterators::generator_iterator::generator_iterator()
```

AST · строки 45–48

```
45 Инициализирует — : m_g(nullptr), m_value()
48 Пустое тело функции.
```

<a id="sym-1678539"></a>

## boost::iterators::generator_iterator::generator_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/generator_iterator.hpp, строка 50 · function

```
boost::iterators::generator_iterator::generator_iterator(Generator * g)
```

AST · строки 50–53

```
50 Инициализирует — : m_g(g), m_value((*m_g)())
53 Пустое тело функции.
```

<a id="sym-1678540"></a>

## boost::iterators::generator_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/generator_iterator.hpp, строка 56 · function

```
void boost::iterators::generator_iterator::increment()
```

AST · строки 56–59

```
58 Записывает в m_value значение (*m_g)()
```

<a id="sym-1678541"></a>

## boost::iterators::generator_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/generator_iterator.hpp, строка 61 · function

```
super_t::reference boost::iterators::generator_iterator::dereference() const
```

AST · строки 61–64

```
63 Возвращает m_value
```

<a id="sym-1678542"></a>

## boost::iterators::generator_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/generator_iterator.hpp, строка 66 · function

```
bool boost::iterators::generator_iterator::equal(generator_iterator const & y) const
```

AST · строки 66–69

```
68 Возвращает m_g == y.m_g && m_value == y.m_value
```

<a id="sym-1678543"></a>

## boost::iterators::make_generator_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/generator_iterator.hpp, строка 83 · function

```
generator_iterator<Generator> boost::iterators::make_generator_iterator(Generator & gen)
```

AST · строки 83–86

```
85 Возвращает generator_iterator< Generator >(std::addressof(gen))
```

<a id="sym-1678544"></a>

## boost::iterators::indirect_iterator::indirect_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/indirect_iterator.hpp, строка 77 · prototype

```
boost::iterators::indirect_iterator::indirect_iterator()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678545"></a>

## boost::iterators::indirect_iterator::indirect_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/indirect_iterator.hpp, строка 79 · function

```
boost::iterators::indirect_iterator::indirect_iterator(Iterator iter)
```

AST · строки 79–81

```
79 Инициализирует — : super_t(iter)
81 Пустое тело функции.
```

<a id="sym-1678546"></a>

## boost::iterators::indirect_iterator::indirect_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/indirect_iterator.hpp, строка 91 · function

```
boost::iterators::indirect_iterator::indirect_iterator(indirect_iterator<Iterator2,Value2,Category2,Reference2,Difference2> const & y)
```

AST · строки 91–93

```
91 Инициализирует — : super_t(y.base())
93 Пустое тело функции.
```

<a id="sym-1678547"></a>

## boost::iterators::indirect_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/indirect_iterator.hpp, строка 96 · function

```
super_t::reference boost::iterators::indirect_iterator::dereference() const
```

AST · строки 96–99

```
98 Возвращает **this->base()
```

<a id="sym-1678548"></a>

## boost::iterators::make_indirect_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/indirect_iterator.hpp, строка 103 · function

```
indirect_iterator<Iter> boost::iterators::make_indirect_iterator(Iter x)
```

AST · строки 103–106

```
105 Возвращает indirect_iterator< Iter >(x)
```

<a id="sym-1678549"></a>

## boost::iterators::make_indirect_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/indirect_iterator.hpp, строка 109 · function

```
indirect_iterator<Iter,Value> boost::iterators::make_indirect_iterator(Iter x)
```

AST · строки 109–112

```
111 Возвращает indirect_iterator< Iter, Value >(x)
```

<a id="sym-1678550"></a>

## boost::iterators::detail::has_iterator_category_detail::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/is_iterator.hpp, строка 48 · prototype

```
yes_type boost::iterators::detail::has_iterator_category_detail::check(typename std::iterator_traits<T>::iterator_category *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678551"></a>

## boost::iterators::detail::has_iterator_category_detail::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/is_iterator.hpp, строка 56 · prototype

```
no_type boost::iterators::detail::has_iterator_category_detail::check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678552"></a>

## boost::iterators::iterator_adaptor::iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 131 · prototype

```
boost::iterators::iterator_adaptor::iterator_adaptor()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678553"></a>

## boost::iterators::iterator_adaptor::iterator_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 133 · function

```
boost::iterators::iterator_adaptor::iterator_adaptor(Base const & iter)
```

AST · строки 133–136

```
133 Инициализирует — : m_iterator(iter)
135 Пустое тело функции.
```

<a id="sym-1678554"></a>

## boost::iterators::iterator_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 138 · function

```
base_type const & boost::iterators::iterator_adaptor::base() const
```

Границы Ctags · строки 138–138

```
138 Возвращает m_iterator
```

<a id="sym-1678555"></a>

## boost::iterators::iterator_adaptor::base_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 147 · function

```
Base & boost::iterators::iterator_adaptor::base_reference()
```

Границы Ctags · строки 147–147

```
147 Возвращает m_iterator
```

<a id="sym-1678556"></a>

## boost::iterators::iterator_adaptor::base_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 148 · function

```
Base const & boost::iterators::iterator_adaptor::base_reference() const
```

Границы Ctags · строки 148–148

```
148 Возвращает m_iterator
```

<a id="sym-1678557"></a>

## boost::iterators::iterator_adaptor::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 157 · function

```
super_t::reference boost::iterators::iterator_adaptor::dereference() const
```

AST · строки 157–157

```
157 Возвращает *m_iterator
```

<a id="sym-1678558"></a>

## boost::iterators::iterator_adaptor::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 160 · function

```
bool boost::iterators::iterator_adaptor::equal(iterator_adaptor<OtherDerived,OtherIterator,V,C,R,D> const & x) const
```

AST · строки 160–167

```
166 Возвращает m_iterator == x.base()
```

<a id="sym-1678559"></a>

## boost::iterators::iterator_adaptor::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 171 · function

```
void boost::iterators::iterator_adaptor::advance(typename super_t::difference_type n)
```

AST · строки 171–176

```
173 Операция — static_assert(detail::is_traversal_at_least< my_traversal, random_access_traversal_tag >::value, "Iterator must support random access traversal.");
175 Обновляет m_iterator операцией += с n
```

<a id="sym-1678560"></a>

## boost::iterators::iterator_adaptor::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 178 · function

```
void boost::iterators::iterator_adaptor::increment()
```

AST · строки 178–178

```
178 Операция — ++m_iterator
```

<a id="sym-1678561"></a>

## boost::iterators::iterator_adaptor::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 180 · function

```
void boost::iterators::iterator_adaptor::decrement()
```

AST · строки 180–185

```
182 Операция — static_assert(detail::is_traversal_at_least< my_traversal, bidirectional_traversal_tag >::value, "Iterator must support bidirectional traversal.");
184 Операция — --m_iterator
```

<a id="sym-1678562"></a>

## boost::iterators::iterator_adaptor::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_adaptor.hpp, строка 188 · function

```
super_t::difference_type boost::iterators::iterator_adaptor::distance_to(iterator_adaptor<OtherDerived,OtherIterator,V,C,R,D> const & y) const
```

AST · строки 188–197

```
190 Операция — static_assert(detail::is_traversal_at_least< my_traversal, random_access_traversal_tag >::value, "Super iterator must support random access traversal.");
196 Возвращает y.base() - m_iterator
```

<a id="sym-1678563"></a>

## boost::iterators::detail::assign_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 72 · function

```
assign_proxy & boost::iterators::detail::assign_proxy::operator =(T)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 72–72

```
72 Возвращает *this
```

<a id="sym-1678564"></a>

## boost::iterators::detail::read_proxy::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 78 · function

```
boost::iterators::detail::read_proxy::operator T()
```

Границы Ctags · строки 78–78

```
78 Возвращает static_object<T>::get()
```

<a id="sym-1678565"></a>

## boost::iterators::detail::read_write_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 85 · function

```
read_write_proxy & boost::iterators::detail::read_write_proxy::operator =(T)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 85–85

```
85 Возвращает *this
```

<a id="sym-1678566"></a>

## boost::iterators::detail::arrow_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 91 · function

```
T const * boost::iterators::detail::arrow_proxy::operator ->() const
```

AST · строки 91–91

```
91 Возвращает 0
```

<a id="sym-1678567"></a>

## boost::iterators::detail::readable_operator_brackets::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 99 · function

```
read_proxy<ValueType> boost::iterators::detail::readable_operator_brackets::operator [](std::ptrdiff_t n) const
```

AST · строки 99–99

```
99 Возвращает read_proxy<ValueType>()
```

<a id="sym-1678568"></a>

## boost::iterators::detail::writable_operator_brackets::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 105 · function

```
read_write_proxy<ValueType> boost::iterators::detail::writable_operator_brackets::operator [](std::ptrdiff_t n) const
```

AST · строки 105–105

```
105 Возвращает read_write_proxy<ValueType>()
```

<a id="sym-1678569"></a>

## boost::iterators::detail::traversal_archetype_::traversal_archetype_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 136 · function

```
boost::iterators::detail::traversal_archetype_::traversal_archetype_()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1678570"></a>

## boost::iterators::detail::traversal_archetype_::traversal_archetype_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 138 · function

```
boost::iterators::detail::traversal_archetype_::traversal_archetype_(ctor_arg arg)
```

AST · строки 138–139

```
138 Инициализирует — : base(arg)
139 Пустое тело функции.
```

<a id="sym-1678571"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 148 · function

```
boost::iterators::detail::traversal_archetype_impl::archetype::archetype(ctor_arg)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1678572"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 153 · function

```
Derived & boost::iterators::detail::traversal_archetype_impl::archetype::operator ++()
```

Границы Ctags · строки 153–153

```
153 Возвращает (Derived&)static_object<Derived>::get()
```

<a id="sym-1678573"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 154 · function

```
Derived boost::iterators::detail::traversal_archetype_impl::archetype::operator ++(int) const
```

AST · строки 154–154

```
154 Возвращает (Derived&)static_object<Derived>::get()
```

<a id="sym-1678574"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 166 · function

```
boost::iterators::detail::traversal_archetype_impl::archetype::archetype(ctor_arg arg)
```

AST · строки 166–168

```
166 Инициализирует — : traversal_archetype_<Derived, Value, incrementable_traversal_tag>(arg)
168 Пустое тело функции.
```

<a id="sym-1678575"></a>

## boost::iterators::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 175 · function

```
bool boost::iterators::detail::operator ==(traversal_archetype_<Derived,Value,single_pass_traversal_tag> const &,traversal_archetype_<Derived,Value,single_pass_traversal_tag> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–177

```
177 Возвращает true
```

<a id="sym-1678576"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 186 · function

```
boost::iterators::detail::traversal_archetype_impl::archetype::archetype()
```

AST · строки 186–188

```
186 Инициализирует — : traversal_archetype_<Derived, Value, single_pass_traversal_tag>(ctor_arg())
188 Пустое тело функции.
```

<a id="sym-1678577"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 199 · function

```
Derived & boost::iterators::detail::traversal_archetype_impl::archetype::operator --()
```

Границы Ctags · строки 199–199

```
199 Возвращает static_object<Derived>::get()
```

<a id="sym-1678578"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 200 · function

```
Derived boost::iterators::detail::traversal_archetype_impl::archetype::operator --(int) const
```

AST · строки 200–200

```
200 Возвращает static_object<Derived>::get()
```

<a id="sym-1678579"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 211 · function

```
Derived & boost::iterators::detail::traversal_archetype_impl::archetype::operator +=(std::ptrdiff_t)
```

Границы Ctags · строки 211–211

```
211 Возвращает static_object<Derived>::get()
```

<a id="sym-1678580"></a>

## boost::iterators::detail::traversal_archetype_impl::archetype::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 212 · function

```
Derived & boost::iterators::detail::traversal_archetype_impl::archetype::operator -=(std::ptrdiff_t)
```

Границы Ctags · строки 212–212

```
212 Возвращает static_object<Derived>::get()
```

<a id="sym-1678581"></a>

## boost::iterators::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 217 · function

```
Derived & boost::iterators::detail::operator +(traversal_archetype_<Derived,Value,random_access_traversal_tag> const &,std::ptrdiff_t)
```

Границы Ctags · строки 217–219

```
219 Возвращает static_object<Derived>::get()
```

<a id="sym-1678582"></a>

## boost::iterators::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 222 · function

```
Derived & boost::iterators::detail::operator +(std::ptrdiff_t,traversal_archetype_<Derived,Value,random_access_traversal_tag> const &)
```

Границы Ctags · строки 222–225

```
225 Возвращает static_object<Derived>::get()
```

<a id="sym-1678583"></a>

## boost::iterators::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 228 · function

```
Derived & boost::iterators::detail::operator -(traversal_archetype_<Derived,Value,random_access_traversal_tag> const &,std::ptrdiff_t)
```

Границы Ctags · строки 228–230

```
230 Возвращает static_object<Derived>::get()
```

<a id="sym-1678584"></a>

## boost::iterators::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 233 · function

```
std::ptrdiff_t boost::iterators::detail::operator -(traversal_archetype_<Derived,Value,random_access_traversal_tag> const &,traversal_archetype_<Derived,Value,random_access_traversal_tag> const &)
```

AST · строки 233–236

```
236 Возвращает 0
```

<a id="sym-1678585"></a>

## boost::iterators::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 239 · function

```
bool boost::iterators::detail::operator <(traversal_archetype_<Derived,Value,random_access_traversal_tag> const &,traversal_archetype_<Derived,Value,random_access_traversal_tag> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 239–242

```
242 Возвращает true
```

<a id="sym-1678586"></a>

## boost::iterators::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 245 · function

```
bool boost::iterators::detail::operator >(traversal_archetype_<Derived,Value,random_access_traversal_tag> const &,traversal_archetype_<Derived,Value,random_access_traversal_tag> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 245–248

```
248 Возвращает true
```

<a id="sym-1678587"></a>

## boost::iterators::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 251 · function

```
bool boost::iterators::detail::operator <=(traversal_archetype_<Derived,Value,random_access_traversal_tag> const &,traversal_archetype_<Derived,Value,random_access_traversal_tag> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–254

```
254 Возвращает true
```

<a id="sym-1678588"></a>

## boost::iterators::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 257 · function

```
bool boost::iterators::detail::operator >=(traversal_archetype_<Derived,Value,random_access_traversal_tag> const &,traversal_archetype_<Derived,Value,random_access_traversal_tag> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 257–260

```
260 Возвращает true
```

<a id="sym-1678589"></a>

## boost::iterators::iterator_access_archetype_impl::archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 303 · function

```
value_type boost::iterators::iterator_access_archetype_impl::archetype::operator *() const
```

AST · строки 303–303

```
303 Возвращает static_object<value_type>::get()
```

<a id="sym-1678590"></a>

## boost::iterators::iterator_access_archetype_impl::archetype::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 305 · function

```
detail::arrow_proxy<Value> boost::iterators::iterator_access_archetype_impl::archetype::operator ->() const
```

AST · строки 305–305

```
305 Возвращает detail::arrow_proxy<Value>()
```

<a id="sym-1678591"></a>

## boost::iterators::iterator_access_archetype_impl::archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 320 · function

```
detail::assign_proxy<Value> boost::iterators::iterator_access_archetype_impl::archetype::operator *() const
```

AST · строки 320–320

```
320 Возвращает detail::assign_proxy<Value>()
```

<a id="sym-1678592"></a>

## boost::iterators::iterator_access_archetype_impl::archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 333 · function

```
detail::read_write_proxy<Value> boost::iterators::iterator_access_archetype_impl::archetype::operator *() const
```

AST · строки 333–333

```
333 Возвращает detail::read_write_proxy<Value>()
```

<a id="sym-1678593"></a>

## boost::iterators::iterator_access_archetype_impl::archetype::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 346 · function

```
Value & boost::iterators::iterator_access_archetype_impl::archetype::operator *() const
```

Границы Ctags · строки 346–346

```
346 Возвращает static_object<Value>::get()
```

<a id="sym-1678594"></a>

## boost::iterators::iterator_access_archetype_impl::archetype::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 347 · function

```
Value * boost::iterators::iterator_access_archetype_impl::archetype::operator ->() const
```

AST · строки 347–347

```
347 Возвращает 0
```

<a id="sym-1678595"></a>

## boost::iterators::iterator_archetype::iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 448 · function

```
boost::iterators::iterator_archetype::iterator_archetype()
```

AST · строки 448–448

```
448 Пустое тело функции.
```

<a id="sym-1678596"></a>

## boost::iterators::iterator_archetype::iterator_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 449 · function

```
boost::iterators::iterator_archetype::iterator_archetype(iterator_archetype const & x)
```

AST · строки 449–451

```
449 Инициализирует — : detail::iterator_archetype_base<Value, AccessCategory, TraversalCategory>(x)
451 Пустое тело функции.
```

<a id="sym-1678597"></a>

## boost::iterators::iterator_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_archetypes.hpp, строка 453 · function

```
iterator_archetype & boost::iterators::iterator_archetype::operator =(iterator_archetype const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 453–453

```
453 Возвращает *this
```

<a id="sym-1678598"></a>

## boost_concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_concepts.hpp, строка 40 · function

```
boost_concepts::BOOST_CONCEPT_USAGE(ReadableIterator)
```

AST · строки 40–45

```
43 Объявляет — value_type v = *i;
44 Вызывает boost::ignore_unused_variable_warning(v)
```

<a id="sym-1678599"></a>

## boost_concepts::WritableIterator::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_concepts.hpp, строка 57 · function

```
boost_concepts::WritableIterator::BOOST_CONCEPT_USAGE(WritableIterator)
```

AST · строки 57–60

```
59 Записывает в *i значение v
```

<a id="sym-1678600"></a>

## boost_concepts::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_concepts.hpp, строка 74 · function

```
boost_concepts::BOOST_CONCEPT_USAGE(SwappableIterator)
```

Передаёт управление std::iter_swap с аргументами i1, i2. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает std::iter_swap(i1, i2)
```

<a id="sym-1678601"></a>

## boost::iterators::detail::postfix_increment_proxy::postfix_increment_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 120 · function

```
boost::iterators::detail::postfix_increment_proxy::postfix_increment_proxy(Iterator const & x)
```

AST · строки 120–123

```
120 Инициализирует — : stored_iterator(x), stored_value(*x)
123 Пустое тело функции.
```

<a id="sym-1678602"></a>

## boost::iterators::detail::postfix_increment_proxy::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 130 · function

```
value_type & boost::iterators::detail::postfix_increment_proxy::operator *() const
```

Границы Ctags · строки 130–133

```
132 Возвращает stored_value
```

<a id="sym-1678603"></a>

## boost::iterators::detail::postfix_increment_proxy::operator Iterator const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 136 · function

```
boost::iterators::detail::postfix_increment_proxy::operator Iterator const&() const
```

Границы Ctags · строки 136–139

```
138 Возвращает stored_iterator
```

<a id="sym-1678604"></a>

## boost::iterators::detail::postfix_increment_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 142 · function

```
value_type * boost::iterators::detail::postfix_increment_proxy::operator ->() const
```

Возвращает результат std::addressof с аргументами stored_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает std::addressof(stored_value)
```

<a id="sym-1678605"></a>

## boost::iterators::detail::writable_postfix_increment_dereference_proxy::writable_postfix_increment_dereference_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 183 · function

```
boost::iterators::detail::writable_postfix_increment_dereference_proxy::writable_postfix_increment_dereference_proxy(Iterator const & x)
```

AST · строки 183–186

```
183 Инициализирует — : stored_iterator(x), stored_value(*x)
186 Пустое тело функции.
```

<a id="sym-1678606"></a>

## boost::iterators::detail::writable_postfix_increment_dereference_proxy::operator value_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 189 · function

```
boost::iterators::detail::writable_postfix_increment_dereference_proxy::operator value_type&() const
```

Границы Ctags · строки 189–192

```
191 Возвращает this->stored_value
```

<a id="sym-1678607"></a>

## boost::iterators::detail::writable_postfix_increment_dereference_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 196 · function

```
writable_postfix_increment_dereference_proxy const & boost::iterators::detail::writable_postfix_increment_dereference_proxy::operator =(writable_postfix_increment_dereference_proxy<OtherIterator> const & x) const
```

AST · строки 196–201

```
198 Операция — typedef typename iterator_value< OtherIterator >::type other_value_type;
199 Записывает в *this->stored_iterator значение static_cast< other_value_type& >(x)
200 Возвращает *this
```

<a id="sym-1678608"></a>

## boost::iterators::detail::writable_postfix_increment_dereference_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 208 · function

```
std::enable_if<is_not_writable_postfix_increment_dereference_proxy<T>::value,writable_postfix_increment_dereference_proxy const &>::type boost::iterators::detail::writable_postfix_increment_dereference_proxy::operator =(T && x) const
```

AST · строки 208–212

```
210 Записывает в *this->stored_iterator значение static_cast< T&& >(x)
211 Возвращает *this
```

<a id="sym-1678609"></a>

## boost::iterators::detail::writable_postfix_increment_proxy::writable_postfix_increment_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 225 · function

```
boost::iterators::detail::writable_postfix_increment_proxy::writable_postfix_increment_proxy(Iterator const & x)
```

AST · строки 225–227

```
225 Инициализирует — : dereference_proxy(x)
227 Пустое тело функции.
```

<a id="sym-1678610"></a>

## boost::iterators::detail::writable_postfix_increment_proxy::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 230 · function

```
writable_postfix_increment_dereference_proxy<Iterator> const & boost::iterators::detail::writable_postfix_increment_proxy::operator *() const
```

AST · строки 230–233

```
232 Возвращает dereference_proxy
```

<a id="sym-1678611"></a>

## boost::iterators::detail::writable_postfix_increment_proxy::operator Iterator const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 236 · function

```
boost::iterators::detail::writable_postfix_increment_proxy::operator Iterator const&() const
```

Границы Ctags · строки 236–239

```
238 Возвращает dereference_proxy.stored_iterator
```

<a id="sym-1678612"></a>

## boost::iterators::detail::writable_postfix_increment_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 242 · function

```
value_type * boost::iterators::detail::writable_postfix_increment_proxy::operator ->() const
```

Возвращает результат std::addressof с аргументами dereference_proxy.stored_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает std::addressof(dereference_proxy.stored_value)
```

<a id="sym-1678613"></a>

## boost::iterators::detail::operator_arrow_dispatch::proxy::proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 313 · function

```
boost::iterators::detail::operator_arrow_dispatch::proxy::proxy(Reference const & x)
```

AST · строки 313–313

```
313 Инициализирует — : m_ref(x)
313 Пустое тело функции.
```

<a id="sym-1678614"></a>

## boost::iterators::detail::operator_arrow_dispatch::proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 314 · function

```
Reference * boost::iterators::detail::operator_arrow_dispatch::proxy::operator ->()
```

Возвращает результат std::addressof с аргументами m_ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает std::addressof(m_ref)
```

<a id="sym-1678615"></a>

## boost::iterators::detail::operator_arrow_dispatch::proxy::operator Reference*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 317 · function

```
boost::iterators::detail::operator_arrow_dispatch::proxy::operator Reference*()
```

Возвращает результат std::addressof с аргументами m_ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 317–317

```
317 Возвращает std::addressof(m_ref)
```

<a id="sym-1678616"></a>

## boost::iterators::detail::operator_arrow_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 323 · function

```
result_type boost::iterators::detail::operator_arrow_dispatch::apply(Reference const & x)
```

Возвращает результат result_type с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает result_type(x)
```

<a id="sym-1678617"></a>

## boost::iterators::detail::operator_arrow_dispatch::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 334 · function

```
result_type boost::iterators::detail::operator_arrow_dispatch::apply(T & x)
```

Возвращает результат std::addressof с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает std::addressof(x)
```

<a id="sym-1678618"></a>

## boost::iterators::detail::operator_brackets_proxy::operator_brackets_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 352 · function

```
boost::iterators::detail::operator_brackets_proxy::operator_brackets_proxy(Iterator const & iter)
```

AST · строки 352–354

```
352 Инициализирует — : m_iter(iter)
354 Пустое тело функции.
```

<a id="sym-1678619"></a>

## boost::iterators::detail::operator_brackets_proxy::operator reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 356 · function

```
boost::iterators::detail::operator_brackets_proxy::operator reference() const
```

Границы Ctags · строки 356–359

```
358 Возвращает *m_iter
```

<a id="sym-1678620"></a>

## boost::iterators::detail::operator_brackets_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 361 · function

```
operator_brackets_proxy & boost::iterators::detail::operator_brackets_proxy::operator =(value_type const & val)
```

Границы Ctags · строки 361–365

```
363 Записывает в *m_iter значение val
364 Возвращает *this
```

<a id="sym-1678621"></a>

## boost::iterators::detail::make_operator_brackets_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 395 · function

```
operator_brackets_proxy<Iterator> boost::iterators::detail::make_operator_brackets_result(Iterator const & iter,std::true_type)
```

AST · строки 395–398

```
397 Возвращает operator_brackets_proxy< Iterator >(iter)
```

<a id="sym-1678622"></a>

## boost::iterators::detail::make_operator_brackets_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 401 · function

```
Iterator::value_type boost::iterators::detail::make_operator_brackets_result(Iterator const & iter,std::false_type)
```

AST · строки 401–404

```
403 Возвращает *iter
```

<a id="sym-1678623"></a>

## boost::iterators::iterator_core_access::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 508 · function

```
Facade::reference boost::iterators::iterator_core_access::dereference(Facade const & f)
```

Возвращает результат f.dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает f.dereference()
```

<a id="sym-1678624"></a>

## boost::iterators::iterator_core_access::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 514 · function

```
void boost::iterators::iterator_core_access::increment(Facade & f)
```

Передаёт управление f.increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает f.increment()
```

<a id="sym-1678625"></a>

## boost::iterators::iterator_core_access::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 520 · function

```
void boost::iterators::iterator_core_access::decrement(Facade & f)
```

Передаёт управление f.decrement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает f.decrement()
```

<a id="sym-1678626"></a>

## boost::iterators::iterator_core_access::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 526 · function

```
bool boost::iterators::iterator_core_access::equal(Facade1 const & f1,Facade2 const & f2,std::true_type)
```

Возвращает результат f1.equal с аргументами f2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает f1.equal(f2)
```

<a id="sym-1678627"></a>

## boost::iterators::iterator_core_access::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 532 · function

```
bool boost::iterators::iterator_core_access::equal(Facade1 const & f1,Facade2 const & f2,std::false_type)
```

Возвращает результат f2.equal с аргументами f1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает f2.equal(f1)
```

<a id="sym-1678628"></a>

## boost::iterators::iterator_core_access::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 538 · function

```
void boost::iterators::iterator_core_access::advance(Facade & f,typename Facade::difference_type n)
```

Передаёт управление f.advance с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает f.advance(n)
```

<a id="sym-1678629"></a>

## boost::iterators::iterator_core_access::distance_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 544 · function

```
Facade1::difference_type boost::iterators::iterator_core_access::distance_from(Facade1 const & f1,Facade2 const & f2,std::true_type)
```

AST · строки 544–547

```
546 Возвращает -f1.distance_to(f2)
```

<a id="sym-1678630"></a>

## boost::iterators::iterator_core_access::distance_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 550 · function

```
Facade2::difference_type boost::iterators::iterator_core_access::distance_from(Facade1 const & f1,Facade2 const & f2,std::false_type)
```

Возвращает результат f2.distance_to с аргументами f1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает f2.distance_to(f1)
```

<a id="sym-1678631"></a>

## boost::iterators::iterator_core_access::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 559 · function

```
I & boost::iterators::iterator_core_access::derived(iterator_facade<I,V,TC,R,D> & facade)
```

Границы Ctags · строки 559–562

```
561 Возвращает *static_cast< I* >(&facade)
```

<a id="sym-1678632"></a>

## boost::iterators::iterator_core_access::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 565 · function

```
I const & boost::iterators::iterator_core_access::derived(iterator_facade<I,V,TC,R,D> const & facade)
```

Границы Ctags · строки 565–568

```
567 Возвращает *static_cast< I const* >(&facade)
```

<a id="sym-1678633"></a>

## boost::iterators::iterator_core_access::iterator_core_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 571 · prototype

```
boost::iterators::iterator_core_access::iterator_core_access()
```

Явное объявление · строки 571–571

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1678634"></a>

## boost::iterators::detail::iterator_facade_base::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 606 · function

```
reference boost::iterators::detail::iterator_facade_base::operator *() const
```

AST · строки 606–609

```
608 Возвращает iterator_core_access::dereference(this->derived())
```

<a id="sym-1678635"></a>

## boost::iterators::detail::iterator_facade_base::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 611 · function

```
pointer boost::iterators::detail::iterator_facade_base::operator ->() const
```

AST · строки 611–614

```
613 Возвращает operator_arrow_dispatch_::apply(*this->derived())
```

<a id="sym-1678636"></a>

## boost::iterators::detail::iterator_facade_base::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 616 · function

```
Derived & boost::iterators::detail::iterator_facade_base::operator ++()
```

Границы Ctags · строки 616–620

```
618 Вызывает iterator_core_access::increment(this->derived())
619 Возвращает this->derived()
```

<a id="sym-1678637"></a>

## boost::iterators::detail::iterator_facade_base::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 626 · function

```
Derived & boost::iterators::detail::iterator_facade_base::derived()
```

Границы Ctags · строки 626–629

```
628 Возвращает *static_cast< Derived* >(this)
```

<a id="sym-1678638"></a>

## boost::iterators::detail::iterator_facade_base::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 631 · function

```
Derived const & boost::iterators::detail::iterator_facade_base::derived() const
```

Границы Ctags · строки 631–634

```
633 Возвращает *static_cast< Derived const* >(this)
```

<a id="sym-1678639"></a>

## boost::iterators::detail::iterator_facade_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 649 · function

```
Derived & boost::iterators::detail::iterator_facade_base::operator --()
```

Границы Ctags · строки 649–653

```
651 Вызывает iterator_core_access::decrement(this->derived())
652 Возвращает this->derived()
```

<a id="sym-1678640"></a>

## boost::iterators::detail::iterator_facade_base::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 655 · function

```
Derived boost::iterators::detail::iterator_facade_base::operator --(int)
```

AST · строки 655–660

```
657 Объявляет — Derived tmp(this->derived());
658 Операция — --*this
659 Возвращает tmp
```

<a id="sym-1678641"></a>

## boost::iterators::detail::iterator_facade_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 683 · function

```
boost::iterators::detail::operator_brackets_result<Derived,Value,reference>::type boost::iterators::detail::iterator_facade_base::operator [](difference_type n) const
```

AST · строки 683–689

```
685 Возвращает boost::iterators::detail::make_operator_brackets_result< Derived >( this->derived() + n, std::integral_constant< bool, boost::iterators::detail::use_operator_brackets_proxy< Value, Reference >::value >{} )
```

<a id="sym-1678642"></a>

## boost::iterators::detail::iterator_facade_base::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 691 · function

```
Derived & boost::iterators::detail::iterator_facade_base::operator +=(difference_type n)
```

Границы Ctags · строки 691–695

```
693 Вызывает iterator_core_access::advance(this->derived(), n)
694 Возвращает this->derived()
```

<a id="sym-1678643"></a>

## boost::iterators::detail::iterator_facade_base::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 697 · function

```
Derived & boost::iterators::detail::iterator_facade_base::operator -=(difference_type n)
```

Границы Ctags · строки 697–701

```
699 Вызывает iterator_core_access::advance(this->derived(), -n)
700 Возвращает this->derived()
```

<a id="sym-1678644"></a>

## boost::iterators::detail::iterator_facade_base::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 703 · function

```
Derived boost::iterators::detail::iterator_facade_base::operator -(difference_type x) const
```

AST · строки 703–707

```
705 Объявляет — Derived result(this->derived());
706 Возвращает result -= x
```

<a id="sym-1678645"></a>

## boost::iterators::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/iterator_facade.hpp, строка 741 · function

```
boost::iterators::detail::postfix_increment_result<I,V,R,TC>::type boost::iterators::operator ++(iterator_facade<I,V,TC,R,D> & i,int)
```

AST · строки 741–749

```
743 Объявляет — typename boost::iterators::detail::postfix_increment_result< I, V, R, TC >::type tmp(*static_cast< I* >(&i));
746 Операция — ++i
748 Возвращает tmp
```

<a id="sym-1678646"></a>

## boost::readable_iterator_traversal_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 47 · function

```
void boost::readable_iterator_traversal_test(Iterator i1,T v,std::true_type)
```

AST · строки 47–51

```
49 Объявляет — T v2(*i1++);
50 Вызывает BOOST_TEST(v == v2)
```

<a id="sym-1678647"></a>

## boost::readable_iterator_traversal_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 54 · function

```
void boost::readable_iterator_traversal_test(const Iterator i1,T v,std::false_type)
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1678648"></a>

## boost::writable_iterator_traversal_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 58 · function

```
void boost::writable_iterator_traversal_test(Iterator i1,T v,std::true_type)
```

AST · строки 58–64

```
60 Операция — ++i1
61 Записывает в *i1++ значение v
62 Объявляет — Iterator x(i1++);
63 Операция — (void)x
```

<a id="sym-1678649"></a>

## boost::writable_iterator_traversal_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 67 · function

```
void boost::writable_iterator_traversal_test(const Iterator i1,T v,std::false_type)
```

AST · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1678650"></a>

## boost::readable_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 72 · function

```
void boost::readable_iterator_test(const Iterator i1,T v)
```

AST · строки 72–92

```
74 Объявляет — Iterator i2(i1);
75 Операция — typedef typename std::iterator_traits<Iterator>::reference ref_t;
76 Объявляет — ref_t r1 = *i1;
77 Объявляет — ref_t r2 = *i2;
78 Объявляет — T v1 = r1;
79 Объявляет — T v2 = r2;
80 Вызывает BOOST_TEST(v1 == v)
81 Вызывает BOOST_TEST(v2 == v)
83 Вызывает readable_iterator_traversal_test( i1, v, std::integral_constant< bool, detail::is_postfix_incrementable<Iterator>::value>{})
90 Операция — static_assert(is_readable_iterator<Iterator>::value, "Iterator must be readable.");
```

<a id="sym-1678651"></a>

## boost::writable_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 95 · function

```
void boost::writable_iterator_test(Iterator i,T v,T v2)
```

AST · строки 95–106

```
97 Объявляет — Iterator i2(i);
98 Записывает в *i2 значение v
100 Вызывает writable_iterator_traversal_test( i, v2, iterators::detail::conjunction< std::integral_constant<bool, detail::is_incrementable<Iterator>::value>, std::integral_constant<bool, detail::is_postfix_incrementable<Iterator>::value> >())
```

<a id="sym-1678652"></a>

## boost::swappable_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 109 · function

```
void boost::swappable_iterator_test(Iterator i,Iterator j)
```

AST · строки 109–116

```
111 Объявляет — Iterator i2(i), j2(j);
112 Объявляет — typename std::iterator_traits<Iterator>::value_type bi = *i, bj = *j;
113 Вызывает iter_swap(i2, j2)
114 Объявляет — typename std::iterator_traits<Iterator>::value_type ai = *i, aj = *j;
115 Вызывает BOOST_TEST(bi == aj && bj == ai)
```

<a id="sym-1678653"></a>

## boost::constant_lvalue_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 119 · function

```
void boost::constant_lvalue_iterator_test(Iterator i,T v1)
```

AST · строки 119–134

```
121 Объявляет — Iterator i2(i);
122 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
123 Операция — typedef typename std::iterator_traits<Iterator>::reference reference;
124 Операция — static_assert(std::is_same<const value_type&, reference>::value, "reference type must be the same as const value_type& for " "constant lvalue iterator.");
127 Объявляет — const T& v2 = *i2;
128 Вызывает BOOST_TEST(v1 == v2)
129 Ветка препроцессора — #ifndef BOOST_NO_LVALUE_RETURN_DETECTION
130   Операция — static_assert(is_lvalue_iterator<Iterator>::value && !is_non_const_lvalue_iterator<Iterator>::value, "Iterator must be a const lvalue iterator.");
```

<a id="sym-1678654"></a>

## boost::non_const_lvalue_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 137 · function

```
void boost::non_const_lvalue_iterator_test(Iterator i,T v1,T v2)
```

AST · строки 137–158

```
139 Объявляет — Iterator i2(i);
140 Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
141 Операция — typedef typename std::iterator_traits<Iterator>::reference reference;
142 Операция — static_assert(std::is_same<value_type&, reference>::value, "reference type must be the same as value_type& for " "non-constant lvalue iterator.");
145 Объявляет — T& v3 = *i2;
146 Вызывает BOOST_TEST(v1 == v3)
150 Записывает в *i значение v2
152 Объявляет — T& v4 = *i2;
153 Вызывает BOOST_TEST(v2 == v4)
154 Операция — static_assert(is_lvalue_iterator<Iterator>::value, "Iterator must be an lvalue iterator.");
156 Операция — static_assert(is_non_const_lvalue_iterator<Iterator>::value, "Iterator must be non-const.");
```

<a id="sym-1678655"></a>

## boost::forward_readable_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 161 · function

```
void boost::forward_readable_iterator_test(Iterator i,Iterator j,T val1,T val2)
```

AST · строки 161–180

```
163 Объявляет — Iterator i2;
164 Объявляет — Iterator i3(i);
165 Записывает в i2 значение i
166 Вызывает BOOST_TEST(i2 == i3)
167 Вызывает BOOST_TEST(i != j)
168 Вызывает BOOST_TEST(i2 != j)
169 Вызывает readable_iterator_test(i, val1)
170 Вызывает readable_iterator_test(i2, val1)
171 Вызывает readable_iterator_test(i3, val1)
173 Вызывает BOOST_TEST(i == i2++)
174 Вызывает BOOST_TEST(i != ++i3)
176 Вызывает readable_iterator_test(i2, val2)
177 Вызывает readable_iterator_test(i3, val2)
179 Вызывает readable_iterator_test(i, val1)
```

<a id="sym-1678656"></a>

## boost::forward_swappable_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 183 · function

```
void boost::forward_swappable_iterator_test(Iterator i,Iterator j,T val1,T val2)
```

AST · строки 183–189

```
185 Вызывает forward_readable_iterator_test(i, j, val1, val2)
186 Объявляет — Iterator i2 = i;
187 Операция — ++i2
188 Вызывает swappable_iterator_test(i, i2)
```

<a id="sym-1678657"></a>

## boost::bidirectional_readable_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 194 · function

```
void boost::bidirectional_readable_iterator_test(Iterator i,T v1,T v2)
```

AST · строки 194–219

```
196 Объявляет — Iterator j(i);
197 Операция — ++j
198 Вызывает forward_readable_iterator_test(i, j, v1, v2)
199 Операция — ++i
201 Объявляет — Iterator i1 = i, i2 = i;
203 Вызывает BOOST_TEST(i == i1--)
204 Вызывает BOOST_TEST(i != --i2)
206 Вызывает readable_iterator_test(i, v2)
207 Вызывает readable_iterator_test(i1, v1)
208 Вызывает readable_iterator_test(i2, v1)
210 Операция — --i
211 Вызывает BOOST_TEST(i == i1)
212 Вызывает BOOST_TEST(i == i2)
213 Операция — ++i1
214 Операция — ++i2
216 Вызывает readable_iterator_test(i, v1)
217 Вызывает readable_iterator_test(i1, v2)
218 Вызывает readable_iterator_test(i2, v2)
```

<a id="sym-1678658"></a>

## boost::random_access_readable_iterator_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/new_iterator_tests.hpp, строка 224 · function

```
void boost::random_access_readable_iterator_test(Iterator i,int N,TrueVals vals)
```

AST · строки 224–260

```
226 Вызывает bidirectional_readable_iterator_test(i, vals[0], vals[1])
227 Объявляет — const Iterator j = i;
228 Объявляет — int c;
230 Цикл — for (c = 0; c < N - 1; ++c)
232   Вызывает BOOST_TEST(i == j + c)
233   Вызывает BOOST_TEST(*i == vals[c])
234   Объявляет — typename std::iterator_traits<Iterator>::value_type x = j[c];
235   Вызывает BOOST_TEST(*i == x)
236   Вызывает BOOST_TEST(*i == *(j + c))
237   Вызывает BOOST_TEST(*i == *(c + j))
238   Операция — ++i
239   Вызывает BOOST_TEST(i > j)
240   Вызывает BOOST_TEST(i >= j)
241   Вызывает BOOST_TEST(j <= i)
242   Вызывает BOOST_TEST(j < i)
245 Объявляет — Iterator k = j + N - 1;
246 Цикл — for (c = 0; c < N - 1; ++c)
248   Вызывает BOOST_TEST(i == k - c)
249   Вызывает BOOST_TEST(*i == vals[N - 1 - c])
250   Объявляет — typename std::iterator_traits<Iterator>::value_type x = j[N - 1 - c];
251   Вызывает BOOST_TEST(*i == x)
252   Объявляет — Iterator q = k - c;
253   Вызывает BOOST_TEST(*i == *q)
254   Вызывает BOOST_TEST(i > j)
255   Вызывает BOOST_TEST(i >= j)
256   Вызывает BOOST_TEST(j <= i)
257   Вызывает BOOST_TEST(j < i)
258   Операция — --i
```

<a id="sym-1678659"></a>

## boost::iterators::permutation_iterator::permutation_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/permutation_iterator.hpp, строка 44 · function

```
boost::iterators::permutation_iterator::permutation_iterator()
```

AST · строки 44–46

```
44 Инициализирует — : m_elt_iter()
46 Пустое тело функции.
```

<a id="sym-1678660"></a>

## boost::iterators::permutation_iterator::permutation_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/permutation_iterator.hpp, строка 48 · function

```
boost::iterators::permutation_iterator::permutation_iterator(ElementIterator x,IndexIterator y)
```

AST · строки 48–51

```
48 Инициализирует — : super_t(y), m_elt_iter(x)
51 Пустое тело функции.
```

<a id="sym-1678661"></a>

## boost::iterators::permutation_iterator::permutation_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/permutation_iterator.hpp, строка 59 · function

```
boost::iterators::permutation_iterator::permutation_iterator(permutation_iterator<OtherElementIterator,OtherIndexIterator> const & r)
```

AST · строки 59–62

```
59 Инициализирует — : super_t(r.base()), m_elt_iter(r.m_elt_iter)
62 Пустое тело функции.
```

<a id="sym-1678662"></a>

## boost::iterators::permutation_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/permutation_iterator.hpp, строка 65 · function

```
super_t::reference boost::iterators::permutation_iterator::dereference() const
```

AST · строки 65–65

```
65 Возвращает *(m_elt_iter + *this->base())
```

<a id="sym-1678663"></a>

## boost::iterators::make_permutation_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/permutation_iterator.hpp, строка 73 · function

```
permutation_iterator<ElementIterator,IndexIterator> boost::iterators::make_permutation_iterator(ElementIterator e,IndexIterator i)
```

AST · строки 73–76

```
75 Возвращает permutation_iterator< ElementIterator, IndexIterator >(e, i)
```

<a id="sym-1678664"></a>

## boost::iterators::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 26 · prototype

```
boost::iterators::reverse_iterator::reverse_iterator()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678665"></a>

## boost::iterators::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 28 · function

```
boost::iterators::reverse_iterator::reverse_iterator(Iterator x)
```

AST · строки 28–30

```
28 Инициализирует — : super_t(x)
30 Пустое тело функции.
```

<a id="sym-1678666"></a>

## boost::iterators::reverse_iterator::reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 36 · function

```
boost::iterators::reverse_iterator::reverse_iterator(reverse_iterator<OtherIterator> const & r)
```

AST · строки 36–38

```
36 Инициализирует — : super_t(r.base())
38 Пустое тело функции.
```

<a id="sym-1678667"></a>

## boost::iterators::reverse_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 41 · function

```
super_t::reference boost::iterators::reverse_iterator::dereference() const
```

AST · строки 41–46

```
43 Объявляет — Iterator it = this->base_reference();
44 Операция — --it
45 Возвращает *it
```

<a id="sym-1678668"></a>

## boost::iterators::reverse_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 48 · function

```
void boost::iterators::reverse_iterator::increment()
```

AST · строки 48–48

```
48 Операция — --this->base_reference()
```

<a id="sym-1678669"></a>

## boost::iterators::reverse_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 49 · function

```
void boost::iterators::reverse_iterator::decrement()
```

AST · строки 49–49

```
49 Операция — ++this->base_reference()
```

<a id="sym-1678670"></a>

## boost::iterators::reverse_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 51 · function

```
void boost::iterators::reverse_iterator::advance(typename super_t::difference_type n)
```

AST · строки 51–54

```
53 Обновляет this->base_reference() операцией -= с n
```

<a id="sym-1678671"></a>

## boost::iterators::reverse_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 57 · function

```
super_t::difference_type boost::iterators::reverse_iterator::distance_to(reverse_iterator<OtherIterator> const & y) const
```

AST · строки 57–60

```
59 Возвращает this->base_reference() - y.base()
```

<a id="sym-1678672"></a>

## boost::iterators::make_reverse_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/reverse_iterator.hpp, строка 64 · function

```
reverse_iterator<Iterator> boost::iterators::make_reverse_iterator(Iterator x)
```

AST · строки 64–67

```
66 Возвращает reverse_iterator< Iterator >(x)
```

<a id="sym-1678673"></a>

## boost::iterators::detail::shared_container_iterator_bsptr_holder::shared_container_iterator_bsptr_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 32 · function

```
boost::iterators::detail::shared_container_iterator_bsptr_holder::shared_container_iterator_bsptr_holder(boost::shared_ptr<T> const & ptr)
```

AST · строки 32–34

```
32 Инициализирует — : m_ptr(ptr)
34 Пустое тело функции.
```

<a id="sym-1678674"></a>

## boost::iterators::detail::shared_container_iterator_bsptr_holder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 36 · function

```
void boost::iterators::detail::shared_container_iterator_bsptr_holder::operator ()(T *) const
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1678675"></a>

## boost::iterators::shared_container_iterator::shared_container_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 58 · prototype

```
boost::iterators::shared_container_iterator::shared_container_iterator()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678676"></a>

## boost::iterators::shared_container_iterator::shared_container_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 60 · function

```
boost::iterators::shared_container_iterator::shared_container_iterator(iterator_t const & x,container_ref_t const & c)
```

AST · строки 60–63

```
60 Инициализирует — : super_t(x), m_container_ref(c)
63 Пустое тело функции.
```

<a id="sym-1678677"></a>

## boost::iterators::shared_container_iterator::shared_container_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 66 · function

```
boost::iterators::shared_container_iterator::shared_container_iterator(iterator_t const & x,boost::shared_ptr<Container> const & c)
```

AST · строки 66–69

```
66 Инициализирует — : super_t(x), m_container_ref(c.get(), detail::shared_container_iterator_bsptr_holder< Container >(c))
69 Пустое тело функции.
```

<a id="sym-1678678"></a>

## boost::iterators::make_shared_container_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 77 · function

```
shared_container_iterator<Container> boost::iterators::make_shared_container_iterator(typename Container::iterator iter,std::shared_ptr<Container> const & container)
```

AST · строки 77–80

```
79 Возвращает shared_container_iterator< Container >(iter, container)
```

<a id="sym-1678679"></a>

## boost::iterators::make_shared_container_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 84 · function

```
std::pair<shared_container_iterator<Container>,shared_container_iterator<Container>> boost::iterators::make_shared_container_range(std::shared_ptr<Container> const & container)
```

AST · строки 84–91

```
86 Возвращает std::make_pair ( iterators::make_shared_container_iterator(container->begin(), container), iterators::make_shared_container_iterator(container->end(), container) )
```

<a id="sym-1678680"></a>

## boost::iterators::make_shared_container_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 96 · function

```
shared_container_iterator<Container> boost::iterators::make_shared_container_iterator(typename Container::iterator iter,boost::shared_ptr<Container> const & container)
```

AST · строки 96–99

```
98 Возвращает shared_container_iterator< Container >(iter, container)
```

<a id="sym-1678681"></a>

## boost::iterators::make_shared_container_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/shared_container_iterator.hpp, строка 103 · function

```
std::pair<shared_container_iterator<Container>,shared_container_iterator<Container>> boost::iterators::make_shared_container_range(boost::shared_ptr<Container> const & container)
```

AST · строки 103–107

```
105 Объявляет — std::shared_ptr< Container > c(container.get(), detail::shared_container_iterator_bsptr_holder< Container >(container));
106 Возвращает iterators::make_shared_container_range(std::move(c))
```

<a id="sym-1678682"></a>

## boost::iterators::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/transform_iterator.hpp, строка 84 · prototype

```
boost::iterators::transform_iterator::transform_iterator()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678683"></a>

## boost::iterators::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/transform_iterator.hpp, строка 86 · function

```
boost::iterators::transform_iterator::transform_iterator(Iterator const & x,UnaryFunc f)
```

AST · строки 86–89

```
86 Инициализирует — : super_t(x), functor_base(boost::empty_init_t{}, f)
89 Пустое тело функции.
```

<a id="sym-1678684"></a>

## boost::iterators::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/transform_iterator.hpp, строка 94 · function

```
boost::iterators::transform_iterator::transform_iterator(Iterator const & x)
```

AST · строки 94–96

```
94 Инициализирует — : super_t(x)
96 Пустое тело функции.
```

<a id="sym-1678685"></a>

## boost::iterators::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/transform_iterator.hpp, строка 106 · function

```
boost::iterators::transform_iterator::transform_iterator(transform_iterator<OtherUnaryFunction,OtherIterator,OtherReference,OtherValue> const & t)
```

AST · строки 106–109

```
106 Инициализирует — : super_t(t.base()), functor_base(boost::empty_init_t{}, t.functor())
109 Пустое тело функции.
```

<a id="sym-1678686"></a>

## boost::iterators::transform_iterator::functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/transform_iterator.hpp, строка 111 · function

```
UnaryFunc boost::iterators::transform_iterator::functor() const
```

Возвращает результат functor_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает functor_base::get()
```

<a id="sym-1678687"></a>

## boost::iterators::transform_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/transform_iterator.hpp, строка 114 · function

```
super_t::reference boost::iterators::transform_iterator::dereference() const
```

AST · строки 114–114

```
114 Возвращает functor_base::get()(*this->base())
```

<a id="sym-1678688"></a>

## boost::iterators::make_transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/transform_iterator.hpp, строка 118 · function

```
transform_iterator<UnaryFunc,Iterator> boost::iterators::make_transform_iterator(Iterator it,UnaryFunc fun)
```

AST · строки 118–121

```
120 Возвращает transform_iterator< UnaryFunc, Iterator >(it, fun)
```

<a id="sym-1678689"></a>

## boost::iterators::make_transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/transform_iterator.hpp, строка 134 · function

```
std::enable_if<std::is_class<UnaryFunc>::value,transform_iterator<UnaryFunc,Iterator>>::type boost::iterators::make_transform_iterator(Iterator it)
```

AST · строки 134–137

```
136 Возвращает transform_iterator< UnaryFunc, Iterator >(it)
```

<a id="sym-1678690"></a>

## boost::iterators::detail::advance_iterator::advance_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 57 · function

```
boost::iterators::detail::advance_iterator::advance_iterator(DiffType step)
```

AST · строки 57–59

```
57 Инициализирует — : m_step(step)
59 Пустое тело функции.
```

<a id="sym-1678691"></a>

## boost::iterators::detail::advance_iterator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 62 · function

```
void boost::iterators::detail::advance_iterator::operator ()(Iterator & it) const
```

AST · строки 62–62

```
62 Обновляет it операцией += с m_step
```

<a id="sym-1678692"></a>

## boost::iterators::detail::increment_iterator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 71 · function

```
void boost::iterators::detail::increment_iterator::operator ()(Iterator & it) const
```

AST · строки 71–71

```
71 Операция — ++it
```

<a id="sym-1678693"></a>

## boost::iterators::detail::decrement_iterator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 77 · function

```
void boost::iterators::detail::decrement_iterator::operator ()(Iterator & it) const
```

AST · строки 77–77

```
77 Операция — --it
```

<a id="sym-1678694"></a>

## boost::iterators::detail::dereference_iterator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 94 · function

```
result<dereference_iterator (Iterator)>::type boost::iterators::detail::dereference_iterator::operator ()(Iterator const & it) const
```

AST · строки 94–97

```
96 Возвращает *it
```

<a id="sym-1678695"></a>

## boost::iterators::detail::converter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 232 · function

```
Reference boost::iterators::detail::converter::call(Seq seq)
```

AST · строки 232–236

```
234 Операция — using tag = typename fusion::traits::tag_of< Reference >::type;
235 Возвращает fusion::convert< tag >(seq)
```

<a id="sym-1678696"></a>

## boost::iterators::detail::converter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 245 · function

```
reference boost::iterators::detail::converter::call(Seq seq)
```

AST · строки 245–248

```
247 Возвращает reference(fusion::at_c< 0 >(seq), fusion::at_c< 1 >(seq))
```

<a id="sym-1678697"></a>

## boost::iterators::zip_iterator::zip_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 272 · prototype

```
boost::iterators::zip_iterator::zip_iterator()
```

Явное объявление · строки 272–272

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678698"></a>

## boost::iterators::zip_iterator::zip_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 275 · function

```
boost::iterators::zip_iterator::zip_iterator(IteratorTuple iterator_tuple)
```

AST · строки 275–277

```
275 Инициализирует — : m_iterator_tuple(iterator_tuple)
277 Пустое тело функции.
```

<a id="sym-1678699"></a>

## boost::iterators::zip_iterator::zip_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 281 · function

```
boost::iterators::zip_iterator::zip_iterator(zip_iterator<OtherIteratorTuple> const & other)
```

AST · строки 281–283

```
281 Инициализирует — : m_iterator_tuple(other.get_iterator_tuple())
283 Пустое тело функции.
```

<a id="sym-1678700"></a>

## boost::iterators::zip_iterator::get_iterator_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 286 · function

```
IteratorTuple const & boost::iterators::zip_iterator::get_iterator_tuple() const
```

Границы Ctags · строки 286–286

```
286 Возвращает m_iterator_tuple
```

<a id="sym-1678701"></a>

## boost::iterators::zip_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 294 · function

```
super_t::reference boost::iterators::zip_iterator::dereference() const
```

AST · строки 294–299

```
296 Операция — using reference = typename super_t::reference;
297 Операция — using gen = detail::converter< reference >;
298 Возвращает gen::call(fusion::transform(get_iterator_tuple(), detail::dereference_iterator()))
```

<a id="sym-1678702"></a>

## boost::iterators::zip_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 312 · function

```
bool boost::iterators::zip_iterator::equal(zip_iterator<OtherIteratorTuple> const & other) const
```

AST · строки 312–315

```
314 Возвращает fusion::equal_to(get_iterator_tuple(), other.get_iterator_tuple())
```

<a id="sym-1678703"></a>

## boost::iterators::zip_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 319 · function

```
void boost::iterators::zip_iterator::advance(typename super_t::difference_type n)
```

AST · строки 319–322

```
321 Вызывает fusion::for_each(m_iterator_tuple, detail::advance_iterator< typename super_t::difference_type >(n))
```

<a id="sym-1678704"></a>

## boost::iterators::zip_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 326 · function

```
void boost::iterators::zip_iterator::increment()
```

AST · строки 326–329

```
328 Вызывает fusion::for_each(m_iterator_tuple, detail::increment_iterator())
```

<a id="sym-1678705"></a>

## boost::iterators::zip_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 333 · function

```
void boost::iterators::zip_iterator::decrement()
```

AST · строки 333–336

```
335 Вызывает fusion::for_each(m_iterator_tuple, detail::decrement_iterator())
```

<a id="sym-1678706"></a>

## boost::iterators::zip_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 340 · function

```
super_t::difference_type boost::iterators::zip_iterator::distance_to(zip_iterator<OtherIteratorTuple> const & other) const
```

AST · строки 340–343

```
342 Возвращает fusion::at_c< 0 >(other.get_iterator_tuple()) - fusion::at_c< 0 >(this->get_iterator_tuple())
```

<a id="sym-1678707"></a>

## boost::iterators::make_zip_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/iterator/zip_iterator.hpp, строка 356 · function

```
zip_iterator<IteratorTuple> boost::iterators::make_zip_iterator(IteratorTuple t)
```

AST · строки 356–359

```
358 Возвращает zip_iterator< IteratorTuple >(t)
```

<a id="sym-1678708"></a>

## boost::json::array::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 101 · prototype

```
void boost::json::array::relocate(value * dest,value * src,std::size_t n)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679678)

<a id="sym-1678709"></a>

## boost::json::array::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 108 · prototype

```
void boost::json::array::destroy(value * first,value * last)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679724)

<a id="sym-1678710"></a>

## boost::json::array::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 114 · prototype

```
BOOST_JSON_DECL void boost::json::array::destroy()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 198](symbols-1680.md#sym-1679727) · [строка 464](symbols-1680.md#sym-1679741) · [строка 549](symbols-1680.md#sym-1679747) · [строка 577](symbols-1680.md#sym-1679750)

<a id="sym-1678711"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 118 · prototype

```
BOOST_JSON_DECL boost::json::array::array(detail::unchecked_array && ua)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679734) · [строка 356](symbols-1680.md#sym-1679735) · [строка 366](symbols-1680.md#sym-1679736)

<a id="sym-1678712"></a>

## boost::json::array::~array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 174 · prototype

```
BOOST_JSON_DECL boost::json::array::~array()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678713"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 191 · function

```
boost::json::array::array()
```

AST · строки 191–194

```
192 Инициализирует — : t_(&empty_)
193 Пустое тело функции.
```

<a id="sym-1678714"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 212 · function

```
boost::json::array::array(storage_ptr sp)
```

AST · строки 212–217

```
213 Инициализирует — : sp_(std::move(sp)) , k_(kind::array) , t_(&empty_)
216 Пустое тело функции.
```

<a id="sym-1678715"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 241 · prototype

```
BOOST_JSON_DECL boost::json::array::array(std::size_t count,value const & v,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679734) · [строка 356](symbols-1680.md#sym-1679735) · [строка 366](symbols-1680.md#sym-1679736)

<a id="sym-1678716"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 265 · prototype

```
BOOST_JSON_DECL boost::json::array::array(std::size_t count,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679734) · [строка 356](symbols-1680.md#sym-1679735) · [строка 366](symbols-1680.md#sym-1679736)

<a id="sym-1678717"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 311 · prototype

```
boost::json::array::array(InputIt first,InputIt last,storage_ptr sp={})
```

[Разбор связанной реализации](symbols-1680.md#sym-1679679)

<a id="sym-1678718"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 330 · prototype

```
BOOST_JSON_DECL boost::json::array::array(array const & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679734) · [строка 356](symbols-1680.md#sym-1679735) · [строка 366](symbols-1680.md#sym-1679736)

<a id="sym-1678719"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 351 · prototype

```
BOOST_JSON_DECL boost::json::array::array(array const & other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679734) · [строка 356](symbols-1680.md#sym-1679735) · [строка 366](symbols-1680.md#sym-1679736)

<a id="sym-1678720"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 377 · function

```
boost::json::array::array(pilfered<array> other)
```

AST · строки 377–382

```
378 Инициализирует — : sp_(std::move(other.get().sp_)) , t_(detail::exchange( other.get().t_, &empty_))
381 Пустое тело функции.
```

<a id="sym-1678721"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 404 · function

```
boost::json::array::array(array && other)
```

AST · строки 404–409

```
405 Инициализирует — : sp_(other.sp_) , t_(detail::exchange( other.t_, &empty_))
408 Пустое тело функции.
```

<a id="sym-1678722"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 443 · prototype

```
BOOST_JSON_DECL boost::json::array::array(array && other,storage_ptr sp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679734) · [строка 356](symbols-1680.md#sym-1679735) · [строка 366](symbols-1680.md#sym-1679736)

<a id="sym-1678723"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 467 · prototype

```
BOOST_JSON_DECL boost::json::array::array(std::initializer_list<value_ref> init,storage_ptr sp={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1680.md#sym-1679734) · [строка 356](symbols-1680.md#sym-1679735) · [строка 366](symbols-1680.md#sym-1679736)

<a id="sym-1678724"></a>

## boost::json::array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 489 · prototype

```
BOOST_JSON_DECL array & boost::json::array::operator =(array const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678725"></a>

## boost::json::array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 520 · prototype

```
BOOST_JSON_DECL array & boost::json::array::operator =(array && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678726"></a>

## boost::json::array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 538 · prototype

```
BOOST_JSON_DECL array & boost::json::array::operator =(std::initializer_list<value_ref> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678727"></a>

## boost::json::array::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 555 · function

```
storage_ptr const & boost::json::array::storage() const
```

AST · строки 555–558

```
557 Возвращает sp_
```

<a id="sym-1678728"></a>

## boost::json::array::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 572 · function

```
allocator_type boost::json::array::get_allocator() const
```

Возвращает результат sp_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает sp_.get()
```

<a id="sym-1678729"></a>

## boost::json::array::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 600 · prototype

```
BOOST_JSON_DECL system::result<value &> boost::json::array::try_at(std::size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678730"></a>

## boost::json::array::try_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 604 · prototype

```
BOOST_JSON_DECL system::result<value const &> boost::json::array::try_at(std::size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678731"></a>

## boost::json::array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 627 · prototype

```
value & boost::json::array::at(std::size_t pos,source_location const & loc=BOOST_CURRENT_LOCATION)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679683)

<a id="sym-1678732"></a>

## boost::json::array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 633 · prototype

```
value && boost::json::array::at(std::size_t pos,source_location const & loc=BOOST_CURRENT_LOCATION)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679684)

<a id="sym-1678733"></a>

## boost::json::array::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 639 · prototype

```
BOOST_JSON_DECL value const & boost::json::array::at(std::size_t pos,source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678734"></a>

## boost::json::array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 660 · prototype

```
value & boost::json::array::operator [](std::size_t pos)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679685)

<a id="sym-1678735"></a>

## boost::json::array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 664 · prototype

```
value && boost::json::array::operator [](std::size_t pos)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679686)

<a id="sym-1678736"></a>

## boost::json::array::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 668 · prototype

```
value const & boost::json::array::operator [](std::size_t pos) const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679687)

<a id="sym-1678737"></a>

## boost::json::array::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 684 · prototype

```
value & boost::json::array::front()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679688)

<a id="sym-1678738"></a>

## boost::json::array::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 688 · prototype

```
value && boost::json::array::front()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679689)

<a id="sym-1678739"></a>

## boost::json::array::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 692 · prototype

```
value const & boost::json::array::front() const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679690)

<a id="sym-1678740"></a>

## boost::json::array::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 708 · prototype

```
value & boost::json::array::back()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679691)

<a id="sym-1678741"></a>

## boost::json::array::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 712 · prototype

```
value && boost::json::array::back()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679692)

<a id="sym-1678742"></a>

## boost::json::array::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 716 · prototype

```
value const & boost::json::array::back() const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679693)

<a id="sym-1678743"></a>

## boost::json::array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 739 · prototype

```
value * boost::json::array::data()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679694)

<a id="sym-1678744"></a>

## boost::json::array::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 761 · prototype

```
value const * boost::json::array::data() const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679695)

<a id="sym-1678745"></a>

## boost::json::array::if_contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 785 · prototype

```
value const * boost::json::array::if_contains(std::size_t pos) const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679696)

<a id="sym-1678746"></a>

## boost::json::array::if_contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 809 · prototype

```
value * boost::json::array::if_contains(std::size_t pos)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679697)

<a id="sym-1678747"></a>

## boost::json::array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 829 · prototype

```
iterator boost::json::array::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678748"></a>

## boost::json::array::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 843 · prototype

```
const_iterator boost::json::array::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678749"></a>

## boost::json::array::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 857 · prototype

```
const_iterator boost::json::array::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678750"></a>

## boost::json::array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 872 · prototype

```
iterator boost::json::array::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678751"></a>

## boost::json::array::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 887 · prototype

```
const_iterator boost::json::array::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678752"></a>

## boost::json::array::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 902 · prototype

```
const_iterator boost::json::array::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678753"></a>

## boost::json::array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 918 · prototype

```
reverse_iterator boost::json::array::rbegin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678754"></a>

## boost::json::array::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 934 · prototype

```
const_reverse_iterator boost::json::array::rbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678755"></a>

## boost::json::array::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 950 · prototype

```
const_reverse_iterator boost::json::array::crbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678756"></a>

## boost::json::array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 967 · prototype

```
reverse_iterator boost::json::array::rend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678757"></a>

## boost::json::array::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 984 · prototype

```
const_reverse_iterator boost::json::array::rend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678758"></a>

## boost::json::array::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1001 · prototype

```
const_reverse_iterator boost::json::array::crend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678759"></a>

## boost::json::array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1023 · prototype

```
std::size_t boost::json::array::size() const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679710)

<a id="sym-1678760"></a>

## boost::json::array::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1042 · prototype

```
std::size_t boost::json::array::max_size()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679711)

<a id="sym-1678761"></a>

## boost::json::array::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1057 · prototype

```
std::size_t boost::json::array::capacity() const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679712)

<a id="sym-1678762"></a>

## boost::json::array::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1072 · prototype

```
bool boost::json::array::empty() const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679713)

<a id="sym-1678763"></a>

## boost::json::array::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1102 · prototype

```
void boost::json::array::reserve(std::size_t new_capacity)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679714)

<a id="sym-1678764"></a>

## boost::json::array::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1122 · prototype

```
BOOST_JSON_DECL void boost::json::array::shrink_to_fit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678765"></a>

## boost::json::array::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1146 · prototype

```
BOOST_JSON_DECL void boost::json::array::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678766"></a>

## boost::json::array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1175 · prototype

```
BOOST_JSON_DECL iterator boost::json::array::insert(const_iterator pos,value const & v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185](symbols-1680.md#sym-1679681)

<a id="sym-1678767"></a>

## boost::json::array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1208 · prototype

```
BOOST_JSON_DECL iterator boost::json::array::insert(const_iterator pos,value && v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185](symbols-1680.md#sym-1679681)

<a id="sym-1678768"></a>

## boost::json::array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1243 · prototype

```
BOOST_JSON_DECL iterator boost::json::array::insert(const_iterator pos,std::size_t count,value const & v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185](symbols-1680.md#sym-1679681)

<a id="sym-1678769"></a>

## boost::json::array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1304 · prototype

```
iterator boost::json::array::insert(const_iterator pos,InputIt first,InputIt last)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679680)

<a id="sym-1678770"></a>

## boost::json::array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1336 · prototype

```
BOOST_JSON_DECL iterator boost::json::array::insert(const_iterator pos,std::initializer_list<value_ref> init)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185](symbols-1680.md#sym-1679681)

<a id="sym-1678771"></a>

## boost::json::array::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1369 · prototype

```
iterator boost::json::array::emplace(const_iterator pos,Arg && arg)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679681)

<a id="sym-1678772"></a>

## boost::json::array::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1391 · prototype

```
BOOST_JSON_DECL iterator boost::json::array::erase(const_iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678773"></a>

## boost::json::array::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1416 · prototype

```
BOOST_JSON_DECL iterator boost::json::array::erase(const_iterator first,const_iterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678774"></a>

## boost::json::array::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1441 · prototype

```
BOOST_JSON_DECL void boost::json::array::push_back(value const & v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-1680.md#sym-1679682)

<a id="sym-1678775"></a>

## boost::json::array::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1465 · prototype

```
BOOST_JSON_DECL void boost::json::array::push_back(value && v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-1680.md#sym-1679682)

<a id="sym-1678776"></a>

## boost::json::array::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1494 · prototype

```
value & boost::json::array::emplace_back(Arg && arg)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679682)

<a id="sym-1678777"></a>

## boost::json::array::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1508 · prototype

```
BOOST_JSON_DECL void boost::json::array::pop_back()
```

Реализация для этой записи пока не установлена.

<a id="sym-1678778"></a>

## boost::json::array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1536 · prototype

```
BOOST_JSON_DECL void boost::json::array::resize(std::size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678779"></a>

## boost::json::array::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1566 · prototype

```
BOOST_JSON_DECL void boost::json::array::resize(std::size_t count,value const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678780"></a>

## boost::json::array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1598 · prototype

```
BOOST_JSON_DECL void boost::json::array::swap(array & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1678781"></a>

## boost::json::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1637 · function

```
void boost::json::swap(array & lhs,array & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1637–1640

```
1639 Вызывает lhs.swap(rhs)
```

<a id="sym-1678782"></a>

## boost::json::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1660 · function

```
bool boost::json::operator ==(array const & lhs,array const & rhs)
```

Возвращает результат lhs.equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1660–1665

```
1664 Возвращает lhs.equal(rhs)
```

<a id="sym-1678783"></a>

## boost::json::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1685 · function

```
bool boost::json::operator !=(array const & lhs,array const & rhs)
```

AST · строки 1685–1690

```
1689 Возвращает ! (lhs == rhs)
```

<a id="sym-1678784"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1722 · prototype

```
boost::json::array::array(InputIt first,InputIt last,storage_ptr sp,std::input_iterator_tag)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679715)

<a id="sym-1678785"></a>

## boost::json::array::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1728 · prototype

```
boost::json::array::array(InputIt first,InputIt last,storage_ptr sp,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679716)

<a id="sym-1678786"></a>

## boost::json::array::growth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1735 · prototype

```
std::size_t boost::json::array::growth(std::size_t new_size) const
```

[Разбор связанной реализации](symbols-1680.md#sym-1679754)

<a id="sym-1678787"></a>

## boost::json::array::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1739 · prototype

```
BOOST_JSON_DECL void boost::json::array::reserve_impl(std::size_t new_capacity)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 474](symbols-1680.md#sym-1679714)

<a id="sym-1678788"></a>

## boost::json::array::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1744 · prototype

```
BOOST_JSON_DECL value & boost::json::array::push_back(pilfered<value> pv)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-1680.md#sym-1679682)

<a id="sym-1678789"></a>

## boost::json::array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1749 · prototype

```
BOOST_JSON_DECL iterator boost::json::array::insert(const_iterator pos,pilfered<value> pv)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 185](symbols-1680.md#sym-1679681)

<a id="sym-1678790"></a>

## boost::json::array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1755 · prototype

```
iterator boost::json::array::insert(const_iterator pos,InputIt first,InputIt last,std::input_iterator_tag)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679717)

<a id="sym-1678791"></a>

## boost::json::array::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1762 · prototype

```
iterator boost::json::array::insert(const_iterator pos,InputIt first,InputIt last,std::forward_iterator_tag)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679718)

<a id="sym-1678792"></a>

## boost::json::array::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1769 · prototype

```
BOOST_JSON_DECL bool boost::json::array::equal(array const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678793"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/array.hpp, строка 1782 · prototype

```
BOOST_JSON_DECL std::size_t std::hash::operator ()(::boost::json::array const & ja) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1678794"></a>

## boost::json::basic_parser::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 318 · prototype

```
void boost::json::basic_parser::reserve()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678834)

<a id="sym-1678795"></a>

## boost::json::basic_parser::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 319 · prototype

```
const char * boost::json::basic_parser::sentinel()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678835)

<a id="sym-1678796"></a>

## boost::json::basic_parser::incomplete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 320 · prototype

```
bool boost::json::basic_parser::incomplete(const detail::const_stream_wrapper & cs)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678836)

<a id="sym-1678797"></a>

## boost::json::basic_parser::suspend_or_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 331 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::suspend_or_fail(state st)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1079](symbols-1679.md#sym-1678851) · [строка 1759](symbols-1679.md#sym-1678853) · [строка 1936](symbols-1679.md#sym-1678854)

<a id="sym-1678798"></a>

## boost::json::basic_parser::suspend_or_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 336 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::suspend_or_fail(state st,std::size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1079](symbols-1679.md#sym-1678851) · [строка 1759](symbols-1679.md#sym-1678853) · [строка 1936](symbols-1679.md#sym-1678854)

<a id="sym-1678799"></a>

## boost::json::basic_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 343 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::fail(const char * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 455](symbols-1679.md#sym-1678846) · [строка 812](symbols-1679.md#sym-1678850) · [строка 1007](symbols-1679.md#sym-1678851) · [строка 1225](symbols-1679.md#sym-1678852)

<a id="sym-1678800"></a>

## boost::json::basic_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 348 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::fail(const char * p,error ev,source_location const * loc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 455](symbols-1679.md#sym-1678846) · [строка 812](symbols-1679.md#sym-1678850) · [строка 1007](symbols-1679.md#sym-1678851) · [строка 1225](symbols-1679.md#sym-1678852)

<a id="sym-1678801"></a>

## boost::json::basic_parser::maybe_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 356 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::maybe_suspend(const char * p,state st)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 483](symbols-1679.md#sym-1678846) · [строка 554](symbols-1679.md#sym-1678847) · [строка 764](symbols-1679.md#sym-1678849) · [строка 1038](symbols-1679.md#sym-1678851)

<a id="sym-1678802"></a>

## boost::json::basic_parser::maybe_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 363 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::maybe_suspend(const char * p,state st,std::size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 483](symbols-1679.md#sym-1678846) · [строка 554](symbols-1679.md#sym-1678847) · [строка 764](symbols-1679.md#sym-1678849) · [строка 1038](symbols-1679.md#sym-1678851)

<a id="sym-1678803"></a>

## boost::json::basic_parser::maybe_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 371 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::maybe_suspend(const char * p,state st,const number & num)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 483](symbols-1679.md#sym-1678846) · [строка 554](symbols-1679.md#sym-1678847) · [строка 764](symbols-1679.md#sym-1678849) · [строка 1038](symbols-1679.md#sym-1678851)

<a id="sym-1678804"></a>

## boost::json::basic_parser::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 379 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::suspend(const char * p,state st)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 482](symbols-1679.md#sym-1678846) · [строка 601](symbols-1679.md#sym-1678847)

<a id="sym-1678805"></a>

## boost::json::basic_parser::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 386 · prototype

```
BOOST_NOINLINE const char * boost::json::basic_parser::suspend(const char * p,state st,const number & num)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 482](symbols-1679.md#sym-1678846) · [строка 601](symbols-1679.md#sym-1678847)

<a id="sym-1678806"></a>

## boost::json::basic_parser::parse_comment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 396 · prototype

```
const char * boost::json::basic_parser::parse_comment(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,bool terminal)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678846)

<a id="sym-1678807"></a>

## boost::json::basic_parser::parse_document

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 401 · prototype

```
const char * boost::json::basic_parser::parse_document(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678847)

<a id="sym-1678808"></a>

## boost::json::basic_parser::parse_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 406 · prototype

```
const char * boost::json::basic_parser::parse_value(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<bool,AllowComments_> allow_comments,bool allow_trailing,bool allow_bad_utf8,bool allow_bad_utf16)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678848)

<a id="sym-1678809"></a>

## boost::json::basic_parser::resume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 415 · prototype

```
const char * boost::json::basic_parser::resume_value(const char * p,std::integral_constant<bool,AllowComments_> allow_comments,bool allow_trailing,bool allow_bad_utf8,bool allow_bad_utf16)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678849)

<a id="sym-1678810"></a>

## boost::json::basic_parser::parse_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 423 · prototype

```
const char * boost::json::basic_parser::parse_object(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<bool,AllowComments_> allow_comments,bool allow_trailing,bool allow_bad_utf8,bool allow_bad_utf16)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678853)

<a id="sym-1678811"></a>

## boost::json::basic_parser::parse_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 432 · prototype

```
const char * boost::json::basic_parser::parse_array(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<bool,AllowComments_> allow_comments,bool allow_trailing,bool allow_bad_utf8,bool allow_bad_utf16)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678854)

<a id="sym-1678812"></a>

## boost::json::basic_parser::parse_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 440 · prototype

```
const char * boost::json::basic_parser::parse_literal(const char * p,Literal literal)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678850)

<a id="sym-1678813"></a>

## boost::json::basic_parser::parse_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 443 · prototype

```
const char * boost::json::basic_parser::parse_string(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<bool,IsKey_> is_key,bool allow_bad_utf8,bool allow_bad_utf16)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678851)

<a id="sym-1678814"></a>

## boost::json::basic_parser::parse_escaped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 450 · prototype

```
const char * boost::json::basic_parser::parse_escaped(const char * p,std::size_t & total,std::integral_constant<bool,StackEmpty_> stack_empty,bool is_key,bool allow_bad_utf16)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678852)

<a id="sym-1678815"></a>

## boost::json::basic_parser::parse_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 458 · prototype

```
const char * boost::json::basic_parser::parse_number(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<char,First_> first,std::integral_constant<number_precision,Numbers_> numbers)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678855)

<a id="sym-1678816"></a>

## boost::json::basic_parser::depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 465 · function

```
std::size_t boost::json::basic_parser::depth() const
```

AST · строки 465–468

```
467 Возвращает opt_.max_depth - depth_
```

<a id="sym-1678817"></a>

## boost::json::basic_parser::basic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 472 · prototype

```
boost::json::basic_parser::basic_parser(basic_parser const &)
```

Явное объявление · строки 472–472

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1678818"></a>

## boost::json::basic_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 476 · prototype

```
basic_parser & boost::json::basic_parser::operator =(basic_parser const &)
```

Явное объявление · строки 476–476

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1678819"></a>

## boost::json::basic_parser::~basic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 494 · prototype

```
boost::json::basic_parser::~basic_parser()
```

Явное объявление · строки 494–494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678820"></a>

## boost::json::basic_parser::basic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 517 · prototype

```
boost::json::basic_parser::basic_parser(parse_options const & opt,Args &&...args)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678856)

<a id="sym-1678821"></a>

## boost::json::basic_parser::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 533 · function

```
Handler & boost::json::basic_parser::handler()
```

AST · строки 533–536

```
535 Возвращает h_
```

<a id="sym-1678822"></a>

## boost::json::basic_parser::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 550 · function

```
Handler const & boost::json::basic_parser::handler() const
```

AST · строки 550–553

```
552 Возвращает h_
```

<a id="sym-1678823"></a>

## boost::json::basic_parser::last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 568 · function

```
system::error_code boost::json::basic_parser::last_error() const
```

AST · строки 568–571

```
570 Возвращает ec_
```

<a id="sym-1678824"></a>

## boost::json::basic_parser::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 592 · function

```
bool boost::json::basic_parser::done() const
```

AST · строки 592–595

```
594 Возвращает done_
```

<a id="sym-1678825"></a>

## boost::json::basic_parser::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 611 · prototype

```
void boost::json::basic_parser::reset()
```

[Разбор связанной реализации](symbols-1679.md#sym-1678857)

<a id="sym-1678826"></a>

## boost::json::basic_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 636 · prototype

```
void boost::json::basic_parser::fail(system::error_code ec)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678858)

<a id="sym-1678827"></a>

## boost::json::basic_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 690 · prototype

```
std::size_t boost::json::basic_parser::write_some(bool more,char const * data,std::size_t size,system::error_code & ec)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678859)

<a id="sym-1678828"></a>

## boost::json::basic_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser.hpp, строка 697 · prototype

```
std::size_t boost::json::basic_parser::write_some(bool more,char const * data,std::size_t size,std::error_code & ec)
```

[Разбор связанной реализации](symbols-1679.md#sym-1678860)

<a id="sym-1678829"></a>

## boost::json::detail::pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 55 · function

```
double boost::json::detail::pow10(int exp)
```

AST · строки 55–144

```
57 Объявляет — static double const tab[618] = { 1e-308, 1e-307, 1e-306, 1e-305, 1e-304, 1e-303, 1e-302, 1e-301, 1e-300, 1e-299, 1e-298, 1e-297, 1e-296, 1e-295, 1e-294, 1e-293, 1e-292, 1e-291, 1e-290, 1e-289, 1e-288, 1e-287, 1e-286, 1e-285, 1e-284, 1e-283, 1e-282, 1e-281, 1e-280, 1e-279, 1e-278, 1e-277, 1e-276, 1e-275, 1e-274, 1e-273, 1e-272, 1e-271, 1e-270, 1e-269, 1e-268, 1e-267, 1e-266, 1e-265, 1e-264, 1e-263, 1e-262, 1e-261, 1e-260, 1e-259, 1e-258, 1e-257, 1e-256, 1e-255, 1e-254, 1e-253, 1e-252, 1e-251, 1e-250, 1e-249, 1e-248, 1e-247, 1e-246, 1e-245, 1e-244, 1e-243, 1e-242, 1e-241, 1e-240, 1e-239, 1e-238, 1e-237, 1e-236, 1e-235, 1e-234, 1e-233, 1e-232, 1e-231, 1e-230, 1e-229, 1e-228, 1e-227, 1e-226, 1e-225, 1e-224, 1e-223, 1e-222, 1e-221, 1e-220, 1e-219, 1e-218, 1e-217, 1e-216, 1e-215, 1e-214, 1e-213, 1e-212, 1e-211, 1e-210, 1e-209, 1e-208, 1e-207, 1e-206, 1e-205, 1e-204, 1e-203, 1e-202, 1e-201, 1e-200, 1e-199, 1e-198, 1e-197, 1e-196, 1e-195, 1e-194, 1e-193, 1e-192, 1e-191, 1e-190, 1e-189, 1e-188, 1e-187, 1e-186, 1e-185, 1e-184, 1e-183, 1e-182, 1e-181, 1e-180, 1e-179, 1e-178, 1e-177, 1e-176, 1e-175, 1e-174, 1e-173, 1e-172, 1e-171, 1e-170, 1e-169, 1e-168, 1e-167, 1e-166, 1e-165, 1e-164, 1e-163, 1e-162, 1e-161, 1e-160, 1e-159, 1e-158, 1e-157, 1e-156, 1e-155, 1e-154, 1e-153, 1e-152, 1e-151, 1e-150, 1e-149, 1e-148, 1e-147, 1e-146, 1e-145, 1e-144, 1e-143, 1e-142, 1e-141, 1e-140, 1e-139, 1e-138, 1e-137, 1e-136, 1e-135, 1e-134, 1e-133, 1e-132, 1e-131, 1e-130, 1e-129, 1e-128, 1e-127, 1e-126, 1e-125, 1e-124, 1e-123, 1e-122, 1e-121, 1e-120, 1e-119, 1e-118, 1e-117, 1e-116, 1e-115, 1e-114, 1e-113, 1e-112, 1e-111, 1e-110, 1e-109, 1e-108, 1e-107, 1e-106, 1e-105, 1e-104, 1e-103, 1e-102, 1e-101, 1e-100, 1e-099, 1e-098, 1e-097, 1e-096, 1e-095, 1e-094, 1e-093, 1e-092, 1e-091, 1e-090, 1e-089, 1e-088, 1e-087, 1e-086, 1e-085, 1e-084, 1e-083, 1e-082, 1e-081, 1e-080, 1e-079, 1e-078, 1e-077, 1e-076, 1e-075, 1e-074, 1e-073, 1e-072, 1e-071, 1e-070, 1e-069, 1e-068, 1e-067, 1e-066, 1e-065, 1e-064, 1e-063, 1e-062, 1e-061, 1e-060, 1e-059, 1e-058, 1e-057, 1e-056, 1e-055, 1e-054, 1e-053, 1e-052, 1e-051, 1e-050, 1e-049, 1e-048, 1e-047, 1e-046, 1e-045, 1e-044, 1e-043, 1e-042, 1e-041, 1e-040, 1e-039, 1e-038, 1e-037, 1e-036, 1e-035, 1e-034, 1e-033, 1e-032, 1e-031, 1e-030, 1e-029, 1e-028, 1e-027, 1e-026, 1e-025, 1e-024, 1e-023, 1e-022, 1e-021, 1e-020, 1e-019, 1e-018, 1e-017, 1e-016, 1e-015, 1e-014, 1e-013, 1e-012, 1e-011, 1e-010, 1e-009, 1e-008, 1e-007, 1e-006, 1e-005, 1e-004, 1e-003, 1e-002, 1e-001, 1e+000, 1e+001, 1e+002, 1e+003, 1e+004, 1e+005, 1e+006, 1e+007, 1e+008, 1e+009, 1e+010, 1e+011, 1e+012, 1e+013, 1e+014, 1e+015, 1e+016, 1e+017, 1e+018, 1e+019, 1e+020, 1e+021, 1e+022, 1e+023, 1e+024, 1e+025, 1e+026, 1e+027, 1e+028, 1e+029, 1e+030, 1e+031, 1e+032, 1e+033, 1e+034, 1e+035, 1e+036, 1e+037, 1e+038, 1e+039, 1e+040, 1e+041, 1e+042, 1e+043, 1e+044, 1e+045, 1e+046, 1e+047, 1e+048, 1e+049, 1e+050, 1e+051, 1e+052, 1e+053, 1e+054, 1e+055, 1e+056, 1e+057, 1e+058, 1e+059, 1e+060, 1e+061, 1e+062, 1e+063, 1e+064, 1e+065, 1e+066, 1e+067, 1e+068, 1e+069, 1e+070, 1e+071, 1e+072, 1e+073, 1e+074, 1e+075, 1e+076, 1e+077, 1e+078, 1e+079, 1e+080, 1e+081, 1e+082, 1e+083, 1e+084, 1e+085, 1e+086, 1e+087, 1e+088, 1e+089, 1e+090, 1e+091, 1e+092, 1e+093, 1e+094, 1e+095, 1e+096, 1e+097, 1e+098, 1e+099, 1e+100, 1e+101, 1e+102, 1e+103, 1e+104, 1e+105, 1e+106, 1e+107, 1e+108, 1e+109, 1e+110, 1e+111, 1e+112, 1e+113, 1e+114, 1e+115, 1e+116, 1e+117, 1e+118, 1e+119, 1e+120, 1e+121, 1e+122, 1e+123, 1e+124, 1e+125, 1e+126, 1e+127, 1e+128, 1e+129, 1e+130, 1e+131, 1e+132, 1e+133, 1e+134, 1e+135, 1e+136, 1e+137, 1e+138, 1e+139, 1e+140, 1e+141, 1e+142, 1e+143, 1e+144, 1e+145, 1e+146, 1e+147, 1e+148, 1e+149, 1e+150, 1e+151, 1e+152, 1e+153, 1e+154, 1e+155, 1e+156, 1e+157, 1e+158, 1e+159, 1e+160, 1e+161, 1e+162, 1e+163, 1e+164, 1e+165, 1e+166, 1e+167, 1e+168, 1e+169, 1e+170, 1e+171, 1e+172, 1e+173, 1e+174, 1e+175, 1e+176, 1e+177, 1e+178, 1e+179, 1e+180, 1e+181, 1e+182, 1e+183, 1e+184, 1e+185, 1e+186, 1e+187, 1e+188, 1e+189, 1e+190, 1e+191, 1e+192, 1e+193, 1e+194, 1e+195, 1e+196, 1e+197, 1e+198, 1e+199, 1e+200, 1e+201, 1e+202, 1e+203, 1e+204, 1e+205, 1e+206, 1e+207, 1e+208, 1e+209, 1e+210, 1e+211, 1e+212, 1e+213, 1e+214, 1e+215, 1e+216, 1e+217, 1e+218, 1e+219, 1e+220, 1e+221, 1e+222, 1e+223, 1e+224, 1e+225, 1e+226, 1e+227, 1e+228, 1e+229, 1e+230, 1e+231, 1e+232, 1e+233, 1e+234, 1e+235, 1e+236, 1e+237, 1e+238, 1e+239, 1e+240, 1e+241, 1e+242, 1e+243, 1e+244, 1e+245, 1e+246, 1e+247, 1e+248, 1e+249, 1e+250, 1e+251, 1e+252, 1e+253, 1e+254, 1e+255, 1e+256, 1e+257, 1e+258, 1e+259, 1e+260, 1e+261, 1e+262, 1e+263, 1e+264, 1e+265, 1e+266, 1e+267, 1e+268, 1e+269, 1e+270, 1e+271, 1e+272, 1e+273, 1e+274, 1e+275, 1e+276, 1e+277, 1e+278, 1e+279, 1e+280, 1e+281, 1e+282, 1e+283, 1e+284, 1e+285, 1e+286, 1e+287, 1e+288, 1e+289, 1e+290, 1e+291, 1e+292, 1e+293, 1e+294, 1e+295, 1e+296, 1e+297, 1e+298, 1e+299, 1e+300, 1e+301, 1e+302, 1e+303, 1e+304, 1e+305, 1e+306, 1e+307, 1e+308 };
128 Если ( exp > 308 )
130   Возвращает std::numeric_limits<double>::infinity()
132 Иначе
132   Если ( exp < -308 )
136     Возвращает 0.0
138   Иначе
140     Обновляет exp операцией += с 308
141     Вызывает BOOST_ASSERT(exp >= 0 && exp < 618)
142     Возвращает tab[exp]
```

<a id="sym-1678830"></a>

## boost::json::detail::dec_to_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 148 · function

```
double boost::json::detail::dec_to_float(std::uint64_t m,std::int32_t e,bool neg)
```

AST · строки 148–168

```
154 Объявляет — double x = static_cast<double>(m);
155 Если (neg)
156   Записывает в x значение -x
158 Если (e < -305)
160   Обновляет x операцией *= с 1e-305
161   Обновляет e операцией += с 305
164 Если (e >= -22 && e < 0)
165   Возвращает x / pow10(-e)
167 Возвращает x * pow10(e)
```

<a id="sym-1678831"></a>

## boost::json::detail::is_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 172 · function

```
bool boost::json::detail::is_control(char c)
```

AST · строки 172–175

```
174 Возвращает static_cast<unsigned char>(c) < 32
```

<a id="sym-1678832"></a>

## boost::json::detail::hex_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 179 · function

```
int boost::json::detail::hex_digit(unsigned char c)
```

AST · строки 179–188

```
182 Если ( c >= '0' && c <= '9' )
183   Возвращает c - '0'
184 Обновляет c операцией &= с ~0x20
185 Если ( c >= 'A' && c <= 'F' )
186   Возвращает 10 + c - 'A'
187 Возвращает -1
```

<a id="sym-1678833"></a>

## boost::json::basic_parser::parse_number_helper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 204 · function

```
char const * boost::json::basic_parser::parse_number_helper::operator ()(mp11::mp_size_t<N>) const
```

AST · строки 204–212

```
206 Возвращает parser->parse_number( p, std::integral_constant<bool, StackEmpty_>(), std::integral_constant<char, First_>(), std::integral_constant< number_precision, static_cast<number_precision>(N)>() )
```

<a id="sym-1678834"></a>

## boost::json::basic_parser::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 220 · function

```
void boost::json::basic_parser::reserve()
```

AST · строки 220–234

```
222 Если (BOOST_JSON_LIKELY( ! st_.empty()))
224   Завершает вызов без значения
227 Вызывает st_.reserve( sizeof(state) + // document parsing state (sizeof(state) + sizeof(std::size_t)) * depth() + // array and object state + size sizeof(state) + // value parsing state sizeof(std::size_t) + // string size sizeof(state))
```

<a id="sym-1678835"></a>

## boost::json::basic_parser::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 246 · function

```
const char * boost::json::basic_parser::sentinel()
```

AST · строки 246–252

```
250 Возвращает reinterpret_cast< const char*>(this) + 1
```

<a id="sym-1678836"></a>

## boost::json::basic_parser::incomplete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 257 · function

```
bool boost::json::basic_parser::incomplete(const detail::const_stream_wrapper & cs)
```

AST · строки 257–261

```
260 Возвращает cs.begin() == sentinel()
```

<a id="sym-1678837"></a>

## boost::json::basic_parser::suspend_or_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 273 · function

```
const char * boost::json::basic_parser::suspend_or_fail(state st)
```

AST · строки 273–283

```
275 Если (BOOST_JSON_LIKELY( ! ec_ && more_))
279   Вызывает reserve()
280   Вызывает st_.push_unchecked(st)
282 Возвращает sentinel()
```

<a id="sym-1678838"></a>

## boost::json::basic_parser::suspend_or_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 288 · function

```
const char * boost::json::basic_parser::suspend_or_fail(state st,std::size_t n)
```

AST · строки 288–301

```
292 Если (BOOST_JSON_LIKELY( ! ec_ && more_))
296   Вызывает reserve()
297   Вызывает st_.push_unchecked(n)
298   Вызывает st_.push_unchecked(st)
300 Возвращает sentinel()
```

<a id="sym-1678839"></a>

## boost::json::basic_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 307 · function

```
const char * boost::json::basic_parser::fail(const char * p)
```

AST · строки 307–312

```
309 Вызывает BOOST_ASSERT( p != sentinel() )
310 Записывает в end_ значение p
311 Возвращает sentinel()
```

<a id="sym-1678840"></a>

## boost::json::basic_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 317 · function

```
const char * boost::json::basic_parser::fail(const char * p,error ev,source_location const * loc)
```

AST · строки 317–326

```
322 Вызывает BOOST_ASSERT( p != sentinel() )
323 Записывает в end_ значение p
324 Вызывает ec_.assign(ev, loc)
325 Возвращает sentinel()
```

<a id="sym-1678841"></a>

## boost::json::basic_parser::maybe_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 331 · function

```
const char * boost::json::basic_parser::maybe_suspend(const char * p,state st)
```

AST · строки 331–344

```
335 Если ( p != sentinel() )
336   Записывает в end_ значение p
337 Если (BOOST_JSON_LIKELY(more_))
340   Вызывает reserve()
341   Вызывает st_.push_unchecked(st)
343 Возвращает sentinel()
```

<a id="sym-1678842"></a>

## boost::json::basic_parser::maybe_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 349 · function

```
const char * boost::json::basic_parser::maybe_suspend(const char * p,state st,std::size_t n)
```

AST · строки 349–364

```
354 Вызывает BOOST_ASSERT( p != sentinel() )
355 Записывает в end_ значение p
356 Если (BOOST_JSON_LIKELY(more_))
359   Вызывает reserve()
360   Вызывает st_.push_unchecked(n)
361   Вызывает st_.push_unchecked(st)
363 Возвращает sentinel()
```

<a id="sym-1678843"></a>

## boost::json::basic_parser::maybe_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 369 · function

```
const char * boost::json::basic_parser::maybe_suspend(const char * p,state st,const number & num)
```

AST · строки 369–384

```
374 Вызывает BOOST_ASSERT( p != sentinel() )
375 Записывает в end_ значение p
376 Если (BOOST_JSON_LIKELY(more_))
379   Записывает в num_ значение num
380   Вызывает reserve()
381   Вызывает st_.push_unchecked(st)
381   Операция — ;
383 Возвращает sentinel()
```

<a id="sym-1678844"></a>

## boost::json::basic_parser::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 389 · function

```
const char * boost::json::basic_parser::suspend(const char * p,state st)
```

AST · строки 389–399

```
393 Вызывает BOOST_ASSERT( p != sentinel() )
394 Записывает в end_ значение p
396 Вызывает reserve()
397 Вызывает st_.push_unchecked(st)
398 Возвращает sentinel()
```

<a id="sym-1678845"></a>

## boost::json::basic_parser::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 404 · function

```
const char * boost::json::basic_parser::suspend(const char * p,state st,const number & num)
```

AST · строки 404–416

```
409 Вызывает BOOST_ASSERT( p != sentinel() )
410 Записывает в end_ значение p
412 Записывает в num_ значение num
413 Вызывает reserve()
414 Вызывает st_.push_unchecked(st)
415 Возвращает sentinel()
```

<a id="sym-1678846"></a>

## boost::json::basic_parser::parse_comment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 424 · function

```
const char * boost::json::basic_parser::parse_comment(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,bool terminal)
```

AST с фрагментами · строки 424–523

```
428 Объявляет — detail::const_stream_wrapper cs(p, end_);
429 Объявляет — const char* start = cs.begin();
430 Объявляет — std::size_t remain;
431 Если (! stack_empty && ! st_.empty())
433   Объявляет — state st;
434   Вызывает st_.pop(st)
435   Выбор ветви — switch(st)
437     Ветка default
437       Вызывает BOOST_JSON_UNREACHABLE()
438     Ветка state::com1
438       Переходит к метке — goto do_com1;
439     Ветка state::com2
439       Переходит к метке — goto do_com2;
440     Ветка state::com3
440       Переходит к метке — goto do_com3;
441     Ветка state::com4
441       Переходит к метке — goto do_com4;
444 Вызывает BOOST_ASSERT(*cs == '/')
445 Операция — ++cs
446 Операция — do_com1: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::com1);
449 Выбор ветви — switch(*cs)
451   Ветка default
453     Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
455     Возвращает fail(cs.begin(), error::syntax, &loc)
457   Ветка '/'
458     Операция — ++cs
459     Операция — do_com2: // KRYSTIAN TODO: this is a mess, we have to fix this remain = cs.remain();
462     Записывает в cs значение remain ? static_cast<const char*>( std::memchr(cs.begin(), '\n', remain)) : sentinel()
464     Если (! cs.begin())
465       Записывает в cs значение sentinel()
466     Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
471       Если (terminal && ! more_)
473         Если (BOOST_JSON_UNLIKELY(! h_.on_comment( {start, cs.remain(start)}, ec_)))
475           Возвращает fail(cs.end())
476         Возвращает cs.end()
478       Если (BOOST_JSON_UNLIKELY(! h_.on_comment_part( {start, cs.remain(start)}, ec_)))
480         Возвращает fail(cs.end())
481       Если (terminal)
482         Возвращает suspend(cs.end(), state::com2)
483       Возвращает maybe_suspend(cs.end(), state::com2)
485     Выходит из ближайшего цикла или switch — break;
486   Ветка '*'
487     Тело цикла — do
489       Операция — ++cs
490       Операция — do_com3: // KRYSTIAN TODO: this is a mess, we have to fix this remain = cs.remain();
493       Записывает в cs значение remain ? static_cast<const char*>( std::memchr(cs.begin(), '*', remain)) : sentinel()
495       Если (! cs.begin())
496         Записывает в cs значение sentinel()
498       Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
500         Если (BOOST_JSON_UNLIKELY(! h_.on_comment_part( {start, cs.remain(start)}, ec_)))
502           Возвращает fail(cs.end())
503         Возвращает maybe_suspend(cs.end(), state::com3)
506       Операция — ++cs
507       Операция — do_com4: if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(! h_.on_comment_part( {start, cs.used(start)}, ec_))) return fail(cs.begin()); return maybe_suspend(cs.begin(), state::com4); }
487     Условие продолжения — (*cs != '/')
518 Операция — ++cs
519 Если (BOOST_JSON_UNLIKELY(! h_.on_comment( {start, cs.used(start)}, ec_)))
521   Возвращает fail(cs.begin())
522 Возвращает cs.begin()
```

<a id="sym-1678847"></a>

## boost::json::basic_parser::parse_document

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 529 · function

```
const char * boost::json::basic_parser::parse_document(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty)
```

AST · строки 529–612

```
532 Объявляет — detail::const_stream_wrapper cs(p, end_);
533 Если (! stack_empty && ! st_.empty())
535   Объявляет — state st;
536   Вызывает st_.peek(st)
537   Выбор ветви — switch(st)
539     Ветка default
539       Переходит к метке — goto do_doc2;
540     Ветка state::doc1
541       Вызывает st_.pop(st)
542       Переходит к метке — goto do_doc1;
543     Ветка state::doc3
544       Вызывает st_.pop(st)
545       Переходит к метке — goto do_doc3;
546     Ветка state::com1
546     Ветка state::com2
547     Ветка state::com3
547     Ветка state::com4
548       Переходит к метке — goto do_doc4;
551 Операция — do_doc1: cs = detail::count_whitespace(cs.begin(), cs.end());
553 Если (BOOST_JSON_UNLIKELY(! cs))
554   Возвращает maybe_suspend(cs.begin(), state::doc1)
555 Операция — do_doc2: switch(+opt_.allow_comments | (opt_.allow_trailing_commas << 1) | (opt_.allow_invalid_utf8 << 2)) { // no extensions default: cs = parse_value(cs.begin(), stack_empty, std::false_type(), std::false_type(), std::false_type(), opt_.allow_invalid_utf16); break; // comments case 1: cs = parse_value(cs.begin(), stack_empty, std::true_type(), std::false_type(), std::false_type(), opt_.allow_invalid_utf16); break; // trailing case 2: cs = parse_value(cs.begin(), stack_empty, std::false_type(), std::true_type(), std::false_type(), opt_.allow_invalid_utf16); break; // comments & trailing case 3: cs = parse_value(cs.begin(), stack_empty, std::true_type(), std::true_type(), std::false_type(), opt_.allow_invalid_utf16); break; // skip validation case 4: cs = parse_value(cs.begin(), stack_empty, std::false_type(), std::false_type(), std::true_type(), opt_.allow_invalid_utf16); break; // comments & skip validation case 5: cs = parse_value(cs.begin(), stack_empty, std::true_type(), std::false_type(), std::true_type(), opt_.allow_invalid_utf16); break; // trailing & skip validation case 6: cs = parse_value(cs.begin(), stack_empty, std::false_type(), std::true_type(), std::true_type(), opt_.allow_invalid_utf16); break; // comments & trailing & skip validation case 7: cs = parse_value(cs.begin(), stack_empty, std::true_type(), std::true_type(), std::true_type(), opt_.allow_invalid_utf16); break; }
593 Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
595   Возвращает sentinel()
596 Операция — do_doc3: cs = detail::count_whitespace(cs.begin(), cs.end());
598 Если (BOOST_JSON_UNLIKELY(! cs))
600   Если (more_)
601     Возвращает suspend(cs.begin(), state::doc3)
603 Иначе
603   Если (opt_.allow_comments && *cs == '/')
605     Операция — do_doc4: cs = parse_comment(cs.begin(), stack_empty, std::true_type());
607     Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
608       Возвращает sentinel()
609     Переходит к метке — goto do_doc3;
611 Возвращает cs.begin()
```

<a id="sym-1678848"></a>

## boost::json::basic_parser::parse_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 622 · function

```
const char * boost::json::basic_parser::parse_value(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<bool,AllowComments_> allow_comments,bool allow_trailing,bool allow_bad_utf8,bool allow_bad_utf16)
```

AST с фрагментами · строки 622–707

```
629 Если (stack_empty || st_.empty())
631   Операция — loop: switch(*p) { case '0': return mp11::mp_with_index<3>( static_cast<unsigned char>(opt_.numbers), parse_number_helper<true, '0'>{ this, p }); case '-': return mp11::mp_with_index<3>( static_cast<unsigned char>(opt_.numbers), parse_number_helper<true, '-'>{ this, p }); case '1': case '2': case '3': case '4': case '5': case '6': case '7': case '8': case '9': return mp11::mp_with_index<3>( static_cast<unsigned char>(opt_.numbers), parse_number_helper<true, '+'>{ this, p }); case 'n': return parse_literal( p, detail::literals_c<detail::literals::null>() ); case 't': return parse_literal( p, detail::literals_c<detail::literals::true_>() ); case 'f': return parse_literal( p, detail::literals_c<detail::literals::false_>() ); case 'I': if( !opt_.allow_infinity_and_nan ) { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(p, error::syntax, &loc); } return parse_literal( p, detail::literals_c<detail::literals::infinity>() ); case 'N': if( !opt_.allow_infinity_and_nan ) { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(p, error::syntax, &loc); } return parse_literal(p, detail::literals_c<detail::literals::nan>() ); case '"': return parse_string(p, std::true_type(), std::false_type(), allow_bad_utf8, allow_bad_utf16); case '[': return parse_array(p, std::true_type(), allow_comments, allow_trailing, allow_bad_utf8, allow_bad_utf16); case '{': return parse_object(p, std::true_type(), allow_comments, allow_trailing, allow_bad_utf8, allow_bad_utf16); case '/': if(! allow_comments) { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(p, error::syntax, &loc); } p = parse_comment(p, stack_empty, std::false_type()); // KRYSTIAN NOTE: incomplete takes const_stream, we either // can add an overload, change the existing one to take a pointer, // or just leave it as is if(BOOST_JSON_UNLIKELY(p == sentinel())) return maybe_suspend(p, state::val2); BOOST_FALLTHROUGH; case ' ': case '\t': case '\n': case '\r': p = detail::count_whitespace(p, end_); if(BOOST_JSON_UNLIKELY(p == end_)) return maybe_suspend(p, state::val1); goto loop; default: { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(p, error::syntax, &loc); } }
706 Возвращает resume_value(p, allow_comments, allow_trailing, allow_bad_utf8, allow_bad_utf16)
```

<a id="sym-1678849"></a>

## boost::json::basic_parser::resume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 716 · function

```
const char * boost::json::basic_parser::resume_value(const char * p,std::integral_constant<bool,AllowComments_> allow_comments,bool allow_trailing,bool allow_bad_utf8,bool allow_bad_utf16)
```

AST · строки 716–786

```
722 Объявляет — state st;
723 Вызывает st_.peek(st)
724 Выбор ветви — switch(st)
726   Ветка default
726     Вызывает BOOST_JSON_UNREACHABLE()
727   Ветка state::lit1
728     Возвращает parse_literal(p, detail::literals_c<detail::literals::resume>() )
730   Ветка state::str1
730   Ветка state::str2
731   Ветка state::str8
732     Возвращает parse_string(p, std::false_type(), std::false_type(), allow_bad_utf8, allow_bad_utf16)
734   Ветка state::arr1
734   Ветка state::arr2
735   Ветка state::arr3
735   Ветка state::arr4
736   Ветка state::arr5
736   Ветка state::arr6
737     Возвращает parse_array(p, std::false_type(), allow_comments, allow_trailing, allow_bad_utf8, allow_bad_utf16)
739   Ветка state::obj1
739   Ветка state::obj2
740   Ветка state::obj3
740   Ветка state::obj4
741   Ветка state::obj5
741   Ветка state::obj6
742   Ветка state::obj7
742   Ветка state::obj8
743   Ветка state::obj9
743   Ветка state::obj10
744   Ветка state::obj11
745     Возвращает parse_object(p, std::false_type(), allow_comments, allow_trailing, allow_bad_utf8, allow_bad_utf16)
747   Ветка state::num1
747   Ветка state::num2
748   Ветка state::num3
748   Ветка state::num4
749   Ветка state::num5
749   Ветка state::num6
750   Ветка state::num7
750   Ветка state::num8
751   Ветка state::exp1
751   Ветка state::exp2
752   Ветка state::exp3
753     Возвращает mp11::mp_with_index<3>( static_cast<unsigned char>(opt_.numbers), parse_number_helper<false, 0>{ this, p })
758   Ветка state::val1
760     Вызывает st_.pop(st)
761     Вызывает BOOST_ASSERT(st_.empty())
762     Записывает в p значение detail::count_whitespace(p, end_)
763     Если (BOOST_JSON_UNLIKELY(p == end_))
764       Возвращает maybe_suspend(p, state::val1)
765     Возвращает parse_value(p, std::true_type(), allow_comments, allow_trailing, allow_bad_utf8, allow_bad_utf16)
768   Ветка state::val2
770     Вызывает st_.pop(st)
771     Записывает в p значение parse_comment(p, std::false_type(), std::false_type())
772     Если (BOOST_JSON_UNLIKELY(p == sentinel()))
773       Возвращает maybe_suspend(p, state::val2)
774     Если (BOOST_JSON_UNLIKELY( p == end_ ))
775       Возвращает maybe_suspend(p, state::val3)
776     Вызывает BOOST_ASSERT(st_.empty())
777     Возвращает parse_value(p, std::true_type(), std::true_type(), allow_trailing, allow_bad_utf8, allow_bad_utf16)
780   Ветка state::val3
782     Вызывает st_.pop(st)
783     Возвращает parse_value(p, std::true_type(), std::true_type(), allow_trailing, allow_bad_utf8, allow_bad_utf16)
```

<a id="sym-1678850"></a>

## boost::json::basic_parser::parse_literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 792 · function

```
const char * boost::json::basic_parser::parse_literal(const char * p,Literal)
```

AST с фрагментами · строки 792–955

```
794 Операция — using L = detail::literals;
796 Объявляет — std::size_t cur_lit;
797 Объявляет — std::size_t offset;
799 Объявляет — detail::const_stream_wrapper cs(p, end_);
800 Вызывает BOOST_IF_CONSTEXPR( Literal::value != L::resume )
802 Объявляет — constexpr std::size_t index = literal_index(Literal::value);
803 Объявляет — constexpr char const* literal = detail::literal_strings[index];
804 Объявляет — constexpr std::size_t sz = detail::literal_sizes[index];
806 Если (BOOST_JSON_LIKELY( cs.remain() >= sz ))
808   Объявляет — int const cmp = std::memcmp(cs.begin(), literal, sz);
809   Если ( cmp != 0 )
811     Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
812     Возвращает fail(cs.begin(), error::syntax, &loc)
815   Вызывает BOOST_IF_CONSTEXPR( Literal::value == L::null )
817   Если (BOOST_JSON_UNLIKELY( ! h_.on_null(ec_)))
819     Возвращает fail(cs.begin())
821   Объявляет — else BOOST_IF_CONSTEXPR( Literal::value == L::true_ )
823   Если (BOOST_JSON_UNLIKELY( ! h_.on_bool(true, ec_)))
825     Возвращает fail(cs.begin())
827   Объявляет — else BOOST_IF_CONSTEXPR( Literal::value == L::false_ )
829   Если (BOOST_JSON_UNLIKELY( ! h_.on_bool(false, ec_)))
831     Возвращает fail(cs.begin())
833   Объявляет — else BOOST_IF_CONSTEXPR( Literal::value == L::infinity )
835   Если (BOOST_JSON_UNLIKELY( ! h_.on_double( std::numeric_limits<double>::infinity(), string_view(literal, sz), ec_)))
840     Возвращает fail(cs.begin())
842   Объявляет — else BOOST_IF_CONSTEXPR( Literal::value == L::neg_infinity )
844   Если (BOOST_JSON_UNLIKELY( ! h_.on_double( -std::numeric_limits<double>::infinity(), string_view(literal, sz), ec_)))
849     Возвращает fail(cs.begin())
851   Объявляет — else BOOST_IF_CONSTEXPR( Literal::value == L::nan )
853   Если (BOOST_JSON_UNLIKELY( ! h_.on_double( std::numeric_limits<double>::quiet_NaN(), string_view(literal, sz), ec_)))
858     Возвращает fail(cs.begin())
860   Операция — else { BOOST_JSON_UNREACHABLE()
865 Обновляет cs операцией += с sz
866 Возвращает cs.begin()
869 Записывает в offset значение 0
870 Записывает в cur_lit значение index
```

<a id="sym-1678851"></a>

## boost::json::basic_parser::parse_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 963 · function

```
const char * boost::json::basic_parser::parse_string(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<bool,IsKey_> is_key,bool allow_bad_utf8,bool allow_bad_utf16)
```

AST с фрагментами · строки 963–1120

```
969 Объявляет — detail::const_stream_wrapper cs(p, end_);
970 Объявляет — std::size_t total;
971 Объявляет — char const* start;
972 Объявляет — std::size_t size;
973 Если (! stack_empty && ! st_.empty())
975   Объявляет — state st;
976   Вызывает st_.pop(st)
977   Вызывает st_.pop(total)
978   Выбор ветви — switch(st)
980     Ветка default
980       Вызывает BOOST_JSON_UNREACHABLE()
981     Ветка state::str2
981       Переходит к метке — goto do_str2;
982     Ветка state::str8
982       Переходит к метке — goto do_str8;
983     Ветка state::str1
983       Выходит из ближайшего цикла или switch — break;
986 Иначе
988   Вызывает BOOST_ASSERT(*cs == '\x22')
989   Операция — ++cs
990   Записывает в total значение 0
993 Операция — do_str1: start = cs.begin();
995 Записывает в cs значение allow_bad_utf8? detail::count_valid<true>(cs.begin(), cs.end()): detail::count_valid<false>(cs.begin(), cs.end())
998 Записывает в size значение cs.used(start)
999 Если (is_key)
1001   Вызывает BOOST_ASSERT(total <= Handler::max_key_size)
1002   Если (BOOST_JSON_UNLIKELY(size > Handler::max_key_size - total))
1005     Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1007     Возвращает fail(cs.begin(), error::key_too_large, &loc)
1010 Иначе
1012   Вызывает BOOST_ASSERT(total <= Handler::max_string_size)
1013   Если (BOOST_JSON_UNLIKELY(size > Handler::max_string_size - total))
1016     Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1018     Возвращает fail(cs.begin(), error::string_too_large, &loc)
1021 Обновляет total операцией += с size
1022 Если (BOOST_JSON_UNLIKELY(! cs))
1025   Если (BOOST_JSON_LIKELY(size))
1028     Объявляет — bool r = is_key? h_.on_key_part( {start, size}, total, ec_ ): h_.on_string_part( {start, size}, total, ec_ );
1032     Если (BOOST_JSON_UNLIKELY(!r))
1034       Возвращает fail(cs.begin())
1038   Возвращает maybe_suspend(cs.begin(), state::str1, total)
1043 Если (BOOST_JSON_UNLIKELY(*cs != '\x22'))
1046   Если ((*cs & 0x80) && !allow_bad_utf8)
1048     Вызывает seq_.save(cs.begin(), cs.remain())
1049     Если (BOOST_JSON_UNLIKELY(seq_.complete()))
1051       Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1053       Возвращает fail(cs.begin(), error::syntax, &loc)
1055     Если (BOOST_JSON_LIKELY(size))
1057       Объявляет — bool const r = is_key? h_.on_key_part( {start, size}, total, ec_ ): h_.on_string_part( {start, size}, total, ec_ );
1060       Если (BOOST_JSON_UNLIKELY( !r ))
1061         Возвращает fail( cs.begin() )
1063     Возвращает maybe_suspend(cs.end(), state::str8, total)
1065   Иначе
1065     Если (BOOST_JSON_LIKELY(*cs == '\\'))
1068       Если (BOOST_JSON_LIKELY(size))
1070         Объявляет — bool const r = is_key? h_.on_key_part( {start, size}, total, ec_ ): h_.on_string_part( {start, size}, total, ec_ );
1073         Если (BOOST_JSON_UNLIKELY( !r ))
1074           Возвращает fail( cs.begin() )
1076       Операция — do_str2: cs = parse_escaped(cs.begin(), total, stack_empty, is_key, allow_bad_utf16);
1078       Если (BOOST_JSON_UNLIKELY( incomplete(cs) ))
1079         Возвращает suspend_or_fail(state::str2, total)
1081       Переходит к метке — goto do_str1;
1084   Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1085   Возвращает fail(cs.begin(), error::syntax, &loc)
1089 Объявляет — bool r = is_key? h_.on_key( {start, size}, total, ec_ ): h_.on_string( {start, size}, total, ec_ );
1093 Если (BOOST_JSON_UNLIKELY(!r))
1095   Возвращает fail(cs.begin())
1099 Операция — ++cs
1100 Возвращает cs.begin()
1102 Операция — do_str8: uint8_t needed = seq_.needed();
1104 Если (BOOST_JSON_UNLIKELY( !seq_.append(cs.begin(), cs.remain()) ))
1105   Возвращает maybe_suspend(cs.end(), state::str8, total)
1106 Если (BOOST_JSON_UNLIKELY( !seq_.valid() ))
1108   Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1109   Возвращает fail(cs.begin(), error::syntax, &loc)
1112 Объявляет — bool const r = is_key? h_.on_key_part( {seq_.data(), seq_.length()}, total, ec_ ): h_.on_string_part( {seq_.data(), seq_.length()}, total, ec_ );
1115 Если (BOOST_JSON_UNLIKELY( !r ))
1116   Возвращает fail( cs.begin() )
1118 Обновляет cs операцией += с needed
1119 Переходит к метке — goto do_str1;
```

<a id="sym-1678852"></a>

## boost::json::basic_parser::parse_escaped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 1126 · function

```
const char * boost::json::basic_parser::parse_escaped(const char * p,std::size_t & total,std::integral_constant<bool,StackEmpty_> stack_empty,bool is_key,bool allow_bad_utf16)
```

AST с фрагментами · строки 1126–1688

```
1133 Объявляет — constexpr unsigned urc = 0xFFFD;
1134 Объявляет — auto const ev_too_large = is_key? error::key_too_large : error::string_too_large;
1136 Объявляет — auto const max_size = is_key? Handler::max_key_size : Handler::max_string_size;
1138 Объявляет — int digit;
1153 Объявляет — detail::buffer<BOOST_JSON_STACK_BUFFER_SIZE> temp;
1160 Объявляет — detail::clipped_const_stream cs(p, end_);
1161 Вызывает cs.clip(temp.max_size())
1163 Если (! stack_empty && ! st_.empty())
1165   Объявляет — state st;
1166   Вызывает st_.pop(st)
1167   Выбор ветви — switch(st)
1169     Ветка default
1169       Вызывает BOOST_JSON_UNREACHABLE()
1170     Ветка state::str3
1170       Переходит к метке — goto do_str3;
1171     Ветка state::str4
1171       Переходит к метке — goto do_str4;
1172     Ветка state::str5
1172       Переходит к метке — goto do_str5;
1173     Ветка state::str6
1173       Переходит к метке — goto do_str6;
1174     Ветка state::str7
1174       Переходит к метке — goto do_str7;
1175     Ветка state::sur1
1175       Переходит к метке — goto do_sur1;
1176     Ветка state::sur2
1176       Переходит к метке — goto do_sur2;
1177     Ветка state::sur3
1177       Переходит к метке — goto do_sur3;
1178     Ветка state::sur4
1178       Переходит к метке — goto do_sur4;
1179     Ветка state::sur5
1179       Переходит к метке — goto do_sur5;
1180     Ветка state::sur6
1180       Переходит к метке — goto do_sur6;
1184 Цикл с условием — while(true)
1186   Вызывает BOOST_ASSERT( temp.capacity() )
1187   Вызывает BOOST_ASSERT(*cs == '\\')
1188   Операция — ++cs
1189   Операция — do_str3: if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_LIKELY(! temp.empty())) { BOOST_ASSERT(total <= max_size); if(BOOST_JSON_UNLIKELY( temp.size() > max_size - total)) { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), ev_too_large, &loc); } total += temp.size(); { bool r = is_key ? h_.on_key_part(temp.get(), total, ec_) : h_.on_string_part(temp.get(), total, ec_); if(BOOST_JSON_UNLIKELY(!r)) { return fail(cs.begin()); } } temp.clear(); } cs.clip(temp.max_size()); if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::str3); }
1219   Выбор ветви — switch(*cs)
1221     Ветка default
1223       Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1225       Возвращает fail(cs.begin(), error::syntax, &loc)
1227     Ветка '\x22'
1228       Вызывает temp.push_back('\x22')
1229       Операция — ++cs
1230       Выходит из ближайшего цикла или switch — break;
1231     Ветка '\\'
1232       Вызывает temp.push_back('\\')
1233       Операция — ++cs
1234       Выходит из ближайшего цикла или switch — break;
1235     Ветка '/'
1236       Вызывает temp.push_back('/')
1237       Операция — ++cs
1238       Выходит из ближайшего цикла или switch — break;
1239     Ветка 'b'
1240       Вызывает temp.push_back('\x08')
1241       Операция — ++cs
1242       Выходит из ближайшего цикла или switch — break;
1243     Ветка 'f'
1244       Вызывает temp.push_back('\x0c')
1245       Операция — ++cs
1246       Выходит из ближайшего цикла или switch — break;
1247     Ветка 'n'
1248       Вызывает temp.push_back('\x0a')
1249       Операция — ++cs
1250       Выходит из ближайшего цикла или switch — break;
1251     Ветка 'r'
1252       Вызывает temp.push_back('\x0d')
1253       Операция — ++cs
1254       Выходит из ближайшего цикла или switch — break;
1255     Ветка 't'
1256       Вызывает temp.push_back('\x09')
1257       Операция — ++cs
1258       Выходит из ближайшего цикла или switch — break;
1259     Ветка 'u'
1264       Если (BOOST_JSON_LIKELY(cs.remain() > 10))
1268         Записывает в digit значение detail::load_little_endian<4>( cs.begin() + 1)
1270         Объявляет — int d4 = detail::hex_digit(static_cast< unsigned char>(digit >> 24));
1272         Объявляет — int d3 = detail::hex_digit(static_cast< unsigned char>(digit >> 16));
1274         Объявляет — int d2 = detail::hex_digit(static_cast< unsigned char>(digit >> 8));
1276         Объявляет — int d1 = detail::hex_digit(static_cast< unsigned char>(digit));
1278         Если (BOOST_JSON_UNLIKELY( (d1 | d2 | d3 | d4) == -1))
1281           Если (d1 != -1)
1282             Операция — ++cs
1283           Если (d2 != -1)
1284             Операция — ++cs
1285           Если (d3 != -1)
1286             Операция — ++cs
1287           Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1289           Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1292         Объявляет — unsigned u1 = (d1 << 12) + (d2 << 8) + (d3 << 4) + d4;
1299         Если (BOOST_JSON_LIKELY( u1 < 0xd800 || u1 > 0xdfff))
1302           Обновляет cs операцией += с 5
1303           Вызывает temp.append_utf8(u1)
1304           Выходит из ближайшего цикла или switch — break;
1306         Если (BOOST_JSON_UNLIKELY(u1 > 0xdbff))
1310           Если (!allow_bad_utf16)
1312             Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1314             Возвращает fail(cs.begin(), error::illegal_leading_surrogate, &loc)
1318           Иначе
1320             Обновляет cs операцией += с 5
1321             Вызывает temp.append_utf8(urc)
1322             Выходит из ближайшего цикла или switch — break;
1325         Обновляет cs операцией += с 5
1329         Если (BOOST_JSON_UNLIKELY(*cs != '\\'))
1333           Если (!allow_bad_utf16)
1335             Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1337             Возвращает fail(cs.begin(), error::syntax, &loc)
1341           Иначе
1343             Вызывает temp.append_utf8(urc)
1344             Выходит из ближайшего цикла или switch — break;
1347         Операция — ++cs
1348         Если (BOOST_JSON_UNLIKELY(*cs != 'u'))
1350           Если (!allow_bad_utf16)
1352             Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1354             Возвращает fail(cs.begin(), error::syntax, &loc)
1358           Иначе
1360             Вызывает temp.append_utf8(urc)
1361             Переходит к метке — goto do_str3;
1364         Операция — ++cs
1365         Записывает в digit значение detail::load_little_endian<4>(cs.begin())
1366         Записывает в d4 значение detail::hex_digit(static_cast< unsigned char>(digit >> 24))
1368         Записывает в d3 значение detail::hex_digit(static_cast< unsigned char>(digit >> 16))
1370         Записывает в d2 значение detail::hex_digit(static_cast< unsigned char>(digit >> 8))
1372         Записывает в d1 значение detail::hex_digit(static_cast< unsigned char>(digit))
1374         Если (BOOST_JSON_UNLIKELY( (d1 | d2 | d3 | d4) == -1))
1377           Если (d1 != -1)
1378             Операция — ++cs
1379           Если (d2 != -1)
1380             Операция — ++cs
1381           Если (d3 != -1)
1382             Операция — ++cs
1383           Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1385           Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1387         Объявляет — unsigned u2 = (d1 << 12) + (d2 << 8) + (d3 << 4) + d4;
1392         Если (BOOST_JSON_UNLIKELY( u2 < 0xdc00 || u2 > 0xdfff))
1396           Если (!allow_bad_utf16)
1398             Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1400             Возвращает fail(cs.begin(), error::illegal_trailing_surrogate, &loc)
1405           Обновляет cs операцией += с 4
1406           Вызывает temp.append_utf8(urc)
1410           Если (u2 < 0xd800 || u2 > 0xdbff)
1412             Вызывает temp.append_utf8(u2)
1413             Выходит из ближайшего цикла или switch — break;
1416           Иначе
1418             Записывает в u1_ значение u2
1419             Переходит к метке — goto do_sur1;
1422         Обновляет cs операцией += с 4
1425         Объявляет — unsigned cp = ((u1 - 0xd800) << 10) + ((u2 - 0xdc00)) + 0x10000;
1430         Вызывает temp.append_utf8(cp)
1431         Выходит из ближайшего цикла или switch — break;
1434       Если (BOOST_JSON_LIKELY(! temp.empty()))
1436         Вызывает BOOST_ASSERT(total <= max_size)
1437         Если (BOOST_JSON_UNLIKELY( temp.size() > max_size - total))
1440           Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1442           Возвращает fail(cs.begin(), ev_too_large, &loc)
1444         Обновляет total операцией += с temp.size()
1446         Объявляет — bool r = is_key ? h_.on_key_part(temp.get(), total, ec_) : h_.on_string_part(temp.get(), total, ec_);
1450         Если (BOOST_JSON_UNLIKELY(!r))
1452           Возвращает fail(cs.begin())
1455         Вызывает temp.clear()
1456         Вызывает cs.clip(temp.max_size())
1458       Операция — ++cs
1460       Операция — do_str4: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::str4);
1463       Записывает в digit значение detail::hex_digit(*cs)
1464       Если (BOOST_JSON_UNLIKELY(digit == -1))
1466         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1468         Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1470       Операция — ++cs
1471       Записывает в u1_ значение digit << 12
1472       Операция — do_str5: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::str5);
1475       Записывает в digit значение detail::hex_digit(*cs)
1476       Если (BOOST_JSON_UNLIKELY(digit == -1))
1478         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1480         Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1482       Операция — ++cs
1483       Обновляет u1_ операцией += с digit << 8
1484       Операция — do_str6: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::str6);
1487       Записывает в digit значение detail::hex_digit(*cs)
1488       Если (BOOST_JSON_UNLIKELY(digit == -1))
1490         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1492         Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1494       Операция — ++cs
1495       Обновляет u1_ операцией += с digit << 4
1496       Операция — do_str7: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::str7);
1499       Записывает в digit значение detail::hex_digit(*cs)
1500       Если (BOOST_JSON_UNLIKELY(digit == -1))
1502         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1504         Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1506       Операция — ++cs
1507       Обновляет u1_ операцией += с digit
1508       Если (BOOST_JSON_LIKELY( u1_ < 0xd800 || u1_ > 0xdfff))
1511         Вызывает BOOST_ASSERT(temp.empty())
1513         Вызывает temp.append_utf8(u1_)
1514         Выходит из ближайшего цикла или switch — break;
1516       Если (BOOST_JSON_UNLIKELY(u1_ > 0xdbff))
1520         Если (!allow_bad_utf16)
1522           Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1524           Возвращает fail(cs.begin(), error::illegal_leading_surrogate, &loc)
1527         Иначе
1529           Вызывает BOOST_ASSERT(temp.empty())
1530           Вызывает temp.append_utf8(urc)
1531           Выходит из ближайшего цикла или switch — break;
1534       Операция — do_sur1: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::sur1);
1537       Если (BOOST_JSON_UNLIKELY(*cs != '\\'))
1541         Если (!allow_bad_utf16)
1543           Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1545           Возвращает fail(cs.begin(), error::syntax, &loc)
1549         Иначе
1551           Вызывает temp.append_utf8(urc)
1552           Выходит из ближайшего цикла или switch — break;
1555       Операция — ++cs
1556       Операция — do_sur2: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::sur2);
1559       Если (BOOST_JSON_UNLIKELY(*cs != 'u'))
1561         Если (!allow_bad_utf16)
1563           Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1565           Возвращает fail(cs.begin(), error::syntax, &loc)
1569         Иначе
1571           Вызывает temp.append_utf8(urc)
1572           Переходит к метке — goto do_str3;
1575       Операция — ++cs
1576       Операция — do_sur3: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::sur3);
1579       Записывает в digit значение detail::hex_digit(*cs)
1580       Если (BOOST_JSON_UNLIKELY(digit == -1))
1582         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1584         Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1586       Операция — ++cs
1587       Записывает в u2_ значение digit << 12
1588       Операция — do_sur4: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::sur4);
1591       Записывает в digit значение detail::hex_digit(*cs)
1592       Если (BOOST_JSON_UNLIKELY(digit == -1))
1594         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1596         Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1598       Операция — ++cs
1599       Обновляет u2_ операцией += с digit << 8
1600       Операция — do_sur5: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::sur5);
1603       Записывает в digit значение detail::hex_digit(*cs)
1604       Если (BOOST_JSON_UNLIKELY(digit == -1))
1606         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1608         Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1610       Операция — ++cs
1611       Обновляет u2_ операцией += с digit << 4
1612       Операция — do_sur6: if(BOOST_JSON_UNLIKELY(! cs)) return maybe_suspend(cs.begin(), state::sur6);
1615       Записывает в digit значение detail::hex_digit(*cs)
1616       Если (BOOST_JSON_UNLIKELY(digit == -1))
1618         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1620         Возвращает fail(cs.begin(), error::expected_hex_digit, &loc)
1622       Операция — ++cs
1623       Обновляет u2_ операцией += с digit
1626       Если (BOOST_JSON_UNLIKELY( u2_ < 0xdc00 || u2_ > 0xdfff))
1630         Если (!allow_bad_utf16)
1632           Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1634           Возвращает fail(cs.begin(), error::illegal_trailing_surrogate, &loc)
1638         Вызывает temp.append_utf8(urc)
1642         Если (u2_ < 0xd800 || u2_ > 0xdbff)
1644           Вызывает temp.append_utf8(u2_)
1645           Выходит из ближайшего цикла или switch — break;
1648         Иначе
1650           Записывает в u1_ значение u2_
1651           Переходит к метке — goto do_sur1;
1656       Объявляет — unsigned cp = ((u1_ - 0xd800) << 10) + ((u2_ - 0xdc00)) + 0x10000;
1661       Вызывает temp.append_utf8(cp)
1665   Если (BOOST_JSON_UNLIKELY( !cs ) || *cs != '\\')
1666     Выходит из ближайшего цикла или switch — break;
1669 Если (BOOST_JSON_LIKELY( temp.size() ))
1671   Вызывает BOOST_ASSERT(total <= max_size)
1672   Если (BOOST_JSON_UNLIKELY( temp.size() > max_size - total ))
1674     Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1676     Возвращает fail(cs.begin(), ev_too_large, &loc)
1679   Обновляет total операцией += с temp.size()
1680   Объявляет — bool const r = is_key ? h_.on_key_part(temp.get(), total, ec_) : h_.on_string_part(temp.get(), total, ec_);
1683   Если (BOOST_JSON_UNLIKELY( !r ))
1684     Возвращает fail( cs.begin() )
1687 Возвращает cs.begin()
```

<a id="sym-1678853"></a>

## boost::json::basic_parser::parse_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 1700 · function

```
const char * boost::json::basic_parser::parse_object(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<bool,AllowComments_> allow_comments,bool allow_trailing,bool allow_bad_utf8,bool allow_bad_utf16)
```

AST с фрагментами · строки 1700–1857

```
1707 Объявляет — detail::const_stream_wrapper cs(p, end_);
1708 Объявляет — std::size_t size;
1709 Если (! stack_empty && ! st_.empty())
1712   Объявляет — state st;
1713   Вызывает st_.pop(st)
1714   Вызывает st_.pop(size)
1715   Выбор ветви — switch(st)
1717     Ветка default
1717       Вызывает BOOST_JSON_UNREACHABLE()
1718     Ветка state::obj1
1718       Переходит к метке — goto do_obj1;
1719     Ветка state::obj2
1719       Переходит к метке — goto do_obj2;
1720     Ветка state::obj3
1720       Переходит к метке — goto do_obj3;
1721     Ветка state::obj4
1721       Переходит к метке — goto do_obj4;
1722     Ветка state::obj5
1722       Переходит к метке — goto do_obj5;
1723     Ветка state::obj6
1723       Переходит к метке — goto do_obj6;
1724     Ветка state::obj7
1724       Переходит к метке — goto do_obj7;
1725     Ветка state::obj8
1725       Переходит к метке — goto do_obj8;
1726     Ветка state::obj9
1726       Переходит к метке — goto do_obj9;
1727     Ветка state::obj10
1727       Переходит к метке — goto do_obj10;
1728     Ветка state::obj11
1728       Переходит к метке — goto do_obj11;
1731 Вызывает BOOST_ASSERT(*cs == '{')
1732 Записывает в size значение 0
1733 Если (BOOST_JSON_UNLIKELY(! depth_))
1735   Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1736   Возвращает fail(cs.begin(), error::too_deep, &loc)
1738 Операция — --depth_
1739 Если (BOOST_JSON_UNLIKELY( ! h_.on_object_begin(ec_)))
1741   Возвращает fail(cs.begin())
1742 Операция — ++cs
1746 Операция — do_obj1: cs = detail::count_whitespace(cs.begin(), cs.end());
1748 Если (BOOST_JSON_UNLIKELY(! cs))
1749   Возвращает maybe_suspend(cs.begin(), state::obj1, size)
1750 Если (BOOST_JSON_LIKELY(*cs != '}'))
1752   Если (BOOST_JSON_UNLIKELY(*cs != '\x22'))
1754     Если (allow_comments && *cs == '/')
1756       Операция — do_obj2: cs = parse_comment(cs.begin(), stack_empty, std::false_type());
1758       Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
1759         Возвращает suspend_or_fail(state::obj2, size)
1760       Переходит к метке — goto do_obj1;
1762     Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1764     Возвращает fail(cs.begin(), error::syntax, &loc)
1766   Операция — loop: if(BOOST_JSON_UNLIKELY(++size > Handler::max_object_size)) { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::object_too_large, &loc); }
1774   Операция — do_obj3: cs = parse_string(cs.begin(), stack_empty, std::true_type(), allow_bad_utf8, allow_bad_utf16);
1776   Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
1777     Возвращает suspend_or_fail(state::obj3, size)
1778   Операция — do_obj4: cs = detail::count_whitespace(cs.begin(), cs.end());
1780   Если (BOOST_JSON_UNLIKELY(! cs))
1781     Возвращает maybe_suspend(cs.begin(), state::obj4, size)
1782   Если (BOOST_JSON_UNLIKELY(*cs != ':'))
1784     Если (allow_comments && *cs == '/')
1786       Операция — do_obj5: cs = parse_comment(cs.begin(), stack_empty, std::false_type());
1788       Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
1789         Возвращает suspend_or_fail(state::obj5, size)
1790       Переходит к метке — goto do_obj4;
1792     Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1794     Возвращает fail(cs.begin(), error::syntax, &loc)
1796   Операция — ++cs
1797   Операция — do_obj6: cs = detail::count_whitespace(cs.begin(), cs.end());
1799   Если (BOOST_JSON_UNLIKELY(! cs))
1800     Возвращает maybe_suspend(cs.begin(), state::obj6, size)
1801   Операция — do_obj7: cs = parse_value(cs.begin(), stack_empty, allow_comments, allow_trailing, allow_bad_utf8, allow_bad_utf16);
1803   Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
1804     Возвращает suspend_or_fail(state::obj7, size)
1805   Операция — do_obj8: cs = detail::count_whitespace(cs.begin(), cs.end());
1807   Если (BOOST_JSON_UNLIKELY(! cs))
1808     Возвращает maybe_suspend(cs.begin(), state::obj8, size)
1809   Если (BOOST_JSON_LIKELY(*cs == ','))
1811     Операция — ++cs
1812     Операция — do_obj9: cs = detail::count_whitespace(cs.begin(), cs.end());
1814     Если (BOOST_JSON_UNLIKELY(! cs))
1815       Возвращает maybe_suspend(cs.begin(), state::obj9, size)
1818     Если (BOOST_JSON_LIKELY(*cs == '\x22'))
1819       Переходит к метке — goto loop;
1820     Если (! allow_trailing || *cs != '}')
1822       Если (allow_comments && *cs == '/')
1824         Операция — do_obj10: cs = parse_comment(cs.begin(), stack_empty, std::false_type());
1826         Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
1827           Возвращает suspend_or_fail(state::obj10, size)
1828         Переходит к метке — goto do_obj9;
1830       Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1832       Возвращает fail(cs.begin(), error::syntax, &loc)
1835   Иначе
1835     Если (BOOST_JSON_UNLIKELY(*cs != '}'))
1837       Если (allow_comments && *cs == '/')
1839         Операция — do_obj11: cs = parse_comment(cs.begin(), stack_empty, std::false_type());
1841         Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
1842           Возвращает suspend_or_fail(state::obj11, size)
1843         Переходит к метке — goto do_obj8;
1845       Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1847       Возвращает fail(cs.begin(), error::syntax, &loc)
1851 Если (BOOST_JSON_UNLIKELY( ! h_.on_object_end(size, ec_)))
1853   Возвращает fail(cs.begin())
1854 Операция — ++depth_
1855 Операция — ++cs
1856 Возвращает cs.begin()
```

<a id="sym-1678854"></a>

## boost::json::basic_parser::parse_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 1869 · function

```
const char * boost::json::basic_parser::parse_array(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<bool,AllowComments_> allow_comments,bool allow_trailing,bool allow_bad_utf8,bool allow_bad_utf16)
```

AST с фрагментами · строки 1869–1974

```
1876 Объявляет — detail::const_stream_wrapper cs(p, end_);
1877 Объявляет — std::size_t size;
1878 Если (! stack_empty && ! st_.empty())
1881   Объявляет — state st;
1882   Вызывает st_.pop(st)
1883   Вызывает st_.pop(size)
1884   Выбор ветви — switch(st)
1886     Ветка default
1886       Вызывает BOOST_JSON_UNREACHABLE()
1887     Ветка state::arr1
1887       Переходит к метке — goto do_arr1;
1888     Ветка state::arr2
1888       Переходит к метке — goto do_arr2;
1889     Ветка state::arr3
1889       Переходит к метке — goto do_arr3;
1890     Ветка state::arr4
1890       Переходит к метке — goto do_arr4;
1891     Ветка state::arr5
1891       Переходит к метке — goto do_arr5;
1892     Ветка state::arr6
1892       Переходит к метке — goto do_arr6;
1895 Вызывает BOOST_ASSERT(*cs == '[')
1896 Записывает в size значение 0
1897 Если (BOOST_JSON_UNLIKELY(! depth_))
1899   Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1900   Возвращает fail(cs.begin(), error::too_deep, &loc)
1902 Операция — --depth_
1903 Если (BOOST_JSON_UNLIKELY( ! h_.on_array_begin(ec_)))
1905   Возвращает fail(cs.begin())
1906 Операция — ++cs
1910 Операция — do_arr1: cs = detail::count_whitespace(cs.begin(), cs.end());
1912 Если (BOOST_JSON_UNLIKELY(! cs))
1913   Возвращает maybe_suspend(cs.begin(), state::arr1, size)
1914 Если (BOOST_JSON_LIKELY(*cs != ']'))
1916   Операция — loop: if(allow_comments && *cs == '/') { do_arr2: cs = parse_comment(cs.begin(), stack_empty, std::false_type()); if(BOOST_JSON_UNLIKELY(incomplete(cs))) return suspend_or_fail(state::arr2, size); goto do_arr1; }
1925   Если (BOOST_JSON_UNLIKELY(++size > Handler::max_array_size))
1928     Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1930     Возвращает fail(cs.begin(), error::array_too_large, &loc)
1932   Операция — do_arr3: // array is not empty, value required cs = parse_value(cs.begin(), stack_empty, allow_comments, allow_trailing, allow_bad_utf8, allow_bad_utf16);
1935   Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
1936     Возвращает suspend_or_fail(state::arr3, size)
1937   Операция — do_arr4: cs = detail::count_whitespace(cs.begin(), cs.end());
1939   Если (BOOST_JSON_UNLIKELY(! cs))
1940     Возвращает maybe_suspend(cs.begin(), state::arr4, size)
1941   Если (BOOST_JSON_LIKELY(*cs == ','))
1943     Операция — ++cs
1944     Операция — do_arr5: cs = detail::count_whitespace(cs.begin(), cs.end());
1946     Если (BOOST_JSON_UNLIKELY(! cs))
1947       Возвращает maybe_suspend(cs.begin(), state::arr5, size)
1949     Если (! allow_trailing || *cs != ']')
1950       Переходит к метке — goto loop;
1952   Иначе
1952     Если (BOOST_JSON_UNLIKELY(*cs != ']'))
1954       Если (allow_comments && *cs == '/')
1956         Операция — do_arr6: cs = parse_comment(cs.begin(), stack_empty, std::false_type());
1958         Если (BOOST_JSON_UNLIKELY(incomplete(cs)))
1959           Возвращает suspend_or_fail(state::arr6, size)
1960         Переходит к метке — goto do_arr4;
1962       Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
1964       Возвращает fail(cs.begin(), error::syntax, &loc)
1968 Если (BOOST_JSON_UNLIKELY( ! h_.on_array_end(size, ec_)))
1970   Возвращает fail(cs.begin())
1971 Операция — ++depth_
1972 Операция — ++cs
1973 Возвращает cs.begin()
```

<a id="sym-1678855"></a>

## boost::json::basic_parser::parse_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 1982 · function

```
const char * boost::json::basic_parser::parse_number(const char * p,std::integral_constant<bool,StackEmpty_> stack_empty,std::integral_constant<char,First_> first,std::integral_constant<number_precision,Numbers_> mode)
```

AST с фрагментами · строки 1982–2756

```
1987 Объявляет — constexpr bool precise_parsing = mode == number_precision::precise;
1988 Объявляет — constexpr bool no_parsing = mode == number_precision::none;
1994 Объявляет — bool const negative = first == '-';
1995 Объявляет — bool const zero_first = first == '0';
1996 Объявляет — bool const nonzero_first = first == '+';
1997 Объявляет — detail::const_stream_wrapper cs(p, end_);
1998 Объявляет — number num;
1999 Объявляет — const char* begin = cs.begin();
2000 Если (stack_empty || st_.empty())
2002   Записывает в num.bias значение 0
2003   Записывает в num.exp значение 0
2004   Записывает в num.frac значение false
2005   Вызывает num_buf_.clear()
2012   Вызывает BOOST_ASSERT(cs)
2013   Если (negative)
2014     Операция — ++cs
2016   Записывает в num.neg значение negative
2017   Записывает в num.frac значение false
2018   Записывает в num.exp значение 0
2019   Записывает в num.bias значение 0
2022   Если ( cs.remain() >= 16 + 1 + 16 )
2024     Объявляет — int n1;
2026     Если ( nonzero_first || (negative && *cs != '0') )
2029       Записывает в n1 значение detail::count_digits( cs.begin() )
2030       Вызывает BOOST_ASSERT(n1 >= 0 && n1 <= 16)
2032       Если ( negative && n1 == 0 && opt_.allow_infinity_and_nan )
2034         Возвращает parse_literal( p - 1, detail::literals_c<detail::literals::neg_infinity>())
2039       Если ( ! nonzero_first && n1 == 0 )
2042         Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
2044         Возвращает fail(cs.begin(), error::syntax, &loc)
2047       Записывает в BOOST_IF_CONSTEXPR( !no_parsing ) num.mant значение detail::parse_unsigned( 0, cs.begin(), n1 )
2049       Объявляет — else num.mant = 0;
2052       Обновляет cs операцией += с n1
2056       Если ( n1 == 16 )
2058         Переходит к метке — goto do_num2;
2061     Иначе
2064       Записывает в num.mant значение 0
2065       Записывает в n1 значение 0
2066       Операция — ++cs
2070     Объявляет — const char c = *cs;
2071     Если (c != '.')
2073       Если ((c | 32) == 'e')
2075         Операция — ++cs
2076         Переходит к метке — goto do_exp1;
2078       Записывает в BOOST_IF_CONSTEXPR( negative && !no_parsing ) num.mant значение ~num.mant + 1
2080       Переходит к метке — goto finish_signed;
2086     Операция — ++cs
2088     Объявляет — int n2 = detail::count_digits( cs.begin() );
2089     Вызывает BOOST_ASSERT(n2 >= 0 && n2 <= 16)
2091     Если ( n2 == 0 )
2094       Объявляет — BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION;
2096       Возвращает fail(cs.begin(), error::syntax, &loc)
2100     Если ( n1 + n2 >= 19 )
2102       Переходит к метке — goto do_num7;
2105     Записывает в BOOST_IF_CONSTEXPR( !no_parsing ) num.mant значение detail::parse_unsigned( num.mant, cs.begin(), n2 )
2108     Вызывает BOOST_ASSERT(num.bias == 0)
2110     Обновляет num.bias операцией -= с n2
2112     Обновляет cs операцией += с n2
2114     Объявляет — char ch = *cs;
2116     Если ( (ch | 32) == 'e' )
2118       Операция — ++cs
2119       Переходит к метке — goto do_exp1;
2121     Иначе
2121       Если ( ch >= '0' && ch <= '9' )
2123         Переходит к метке — goto do_num8;
2126     Переходит к метке — goto finish_dub;
2129 Иначе
2131   Записывает в num значение num_
2132   Объявляет — state st;
2133   Вызывает st_.pop(st)
2134   Выбор ветви — switch(st)
2136     Ветка default
2136       Вызывает BOOST_JSON_UNREACHABLE()
2137     Ветка state::num1
2137       Переходит к метке — goto do_num1;
2138     Ветка state::num2
2138       Переходит к метке — goto do_num2;
2139     Ветка state::num3
2139       Переходит к метке — goto do_num3;
2140     Ветка state::num4
2140       Переходит к метке — goto do_num4;
2141     Ветка state::num5
2141       Переходит к метке — goto do_num5;
2142     Ветка state::num6
2142       Переходит к метке — goto do_num6;
2143     Ветка state::num7
2143       Переходит к метке — goto do_num7;
2144     Ветка state::num8
2144       Переходит к метке — goto do_num8;
2145     Ветка state::exp1
2145       Переходит к метке — goto do_exp1;
2146     Ветка state::exp2
2146       Переходит к метке — goto do_exp2;
2147     Ветка state::exp3
2147       Переходит к метке — goto do_exp3;
2156 Операция — do_num1: if(zero_first || nonzero_first || BOOST_JSON_LIKELY(cs)) { char const c = *cs; if(zero_first) { ++cs; num.mant = 0; goto do_num6; } else if(nonzero_first || BOOST_JSON_LIKELY( c >= '1' && c <= '9')) { ++cs; num.mant = c - '0'; } else if(BOOST_JSON_UNLIKELY( c == '0')) { ++cs; num.mant = 0; goto do_num6; } else if( (negative || num.neg) && opt_.allow_infinity_and_nan ) { st_.push(state::lit1); cur_lit_ = literal_index(detail::literals::neg_infinity); lit_offset_ = 1; return parse_literal( cs.begin(), detail::literals_c<detail::literals::resume>() ); } else { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::syntax, &loc); } } else { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return maybe_suspend( cs.begin(), state::num1, num); }
2213 Операция — do_num2: if(negative || (!stack_empty && num.neg)) { for(;;) { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::num2, num); } goto finish_int; } char const c = *cs; if(BOOST_JSON_LIKELY( c >= '0' && c <= '9')) { ++cs; // 9223372036854775808 INT64_MIN if( num.mant > 922337203685477580 || ( num.mant == 922337203685477580 && c > '8')) break; BOOST_IF_CONSTEXPR( !no_parsing ) num.mant = 10 * num.mant + ( c - '0' ); continue; } goto do_num6; // [.eE] } } else { for(;;) { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::num2, num); } goto finish_int; } char const c = *cs; if(BOOST_JSON_LIKELY( c >= '0' && c <= '9')) { ++cs; // 18446744073709551615 UINT64_MAX if( num.mant > 1844674407370955161 || ( num.mant == 1844674407370955161 && c > '5')) break; BOOST_IF_CONSTEXPR( !no_parsing ) num.mant = 10 * num.mant + ( c - '0' ); } else { goto do_num6; // [.eE] } } }
2286 Операция — ++num.bias
2293 Операция — do_num3: for(;;) { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::num3, num); } goto finish_dub; } char const c = *cs; if(BOOST_JSON_UNLIKELY( c >= '0' && c <= '9')) { if(BOOST_JSON_UNLIKELY( num.bias + 1 == INT_MAX )) { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::exponent_overflow, &loc); } ++cs; ++num.bias; } else if(BOOST_JSON_LIKELY( c == '.')) { ++cs; break; } else if((c | 32) == 'e') { ++cs; goto do_exp1; } else { goto finish_dub; } }
2347 Операция — do_num4: { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return maybe_suspend( cs.begin(), state::num4, num); } char const c = *cs; if(BOOST_JSON_LIKELY( //static_cast<unsigned char>(c - '0') < 10)) c >= '0' && c <= '9')) { ++cs; } else { // digit required BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::syntax, &loc); } }
2383 Операция — do_num5: for(;;) { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::num5, num); } goto finish_dub; } char const c = *cs; if(BOOST_JSON_LIKELY( c >= '0' && c <= '9')) { ++cs; } else if((c | 32) == 'e') { ++cs; goto do_exp1; } else { goto finish_dub; } }
2422 Операция — do_num6: { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::num6, num); } goto finish_int; } char const c = *cs; if(BOOST_JSON_LIKELY( c == '.')) { ++cs; } else if((c | 32) == 'e') { ++cs; goto do_exp1; } else { goto finish_int; } }
2462 Операция — do_num7: { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::num7, num); } // digit required BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::syntax, &loc); } char const c = *cs; if(BOOST_JSON_UNLIKELY( c < '0' || c > '9')) { // digit required BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::syntax, &loc); } }
2499 Операция — do_num8: for(;;) { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::num8, num); } goto finish_dub; } char const c = *cs; if(BOOST_JSON_LIKELY( c >= '0' && c <= '9')) { ++cs; if(!no_parsing && BOOST_JSON_LIKELY( num.mant <= 9007199254740991)) // 2^53-1 { if(BOOST_JSON_UNLIKELY( num.bias - 1 == INT_MIN )) { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::exponent_overflow, &loc); } --num.bias; num.mant = 10 * num.mant + ( c - '0' ); } else { goto do_num5; } } else if((c | 32) == 'e') { ++cs; goto do_exp1; } else { goto finish_dub; } }
2554 Операция — do_exp1: if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return maybe_suspend( cs.begin(), state::exp1, num); }
2567 Если (*cs == '+')
2569   Операция — ++cs
2571 Иначе
2571   Если (*cs == '-')
2573     Операция — ++cs
2574     Записывает в num.frac значение true
2582 Операция — do_exp2: { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::exp2, num); } // digit required BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::syntax, &loc); } char const c = *cs; if(BOOST_JSON_UNLIKELY( c < '0' || c > '9')) { // digit required BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::syntax, &loc); } ++cs; num.exp = c - '0'; }
2620 Операция — do_exp3: for(;;) { if(BOOST_JSON_UNLIKELY(! cs)) { if(BOOST_JSON_UNLIKELY(more_)) { if(BOOST_JSON_UNLIKELY( ! h_.on_number_part( {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); BOOST_IF_CONSTEXPR( precise_parsing ) num_buf_.append( begin, cs.used(begin) ); return suspend(cs.begin(), state::exp3, num); } } else { char const c = *cs; if(BOOST_JSON_LIKELY( c >= '0' && c <= '9' )) { if(BOOST_JSON_UNLIKELY( // 2147483647 INT_MAX num.exp > 214748364 || (num.exp == 214748364 && c > '7') )) num.exp = INT_MAX; else BOOST_IF_CONSTEXPR( !no_parsing ) num.exp = 10 * num.exp + ( c - '0' ); ++cs; continue; } } BOOST_ASSERT(num.exp >= 0); if ( num.frac ) { if(BOOST_JSON_UNLIKELY( num.bias < (INT_MIN + num.exp) )) { // if exponent overflowed, bias is a very large negative // number, and mantissa isn't zero, then we cannot parse the
                // number correctly
                if(BOOST_JSON_UNLIKELY(
                    (num.exp == INT_MAX) &&
                    (num.bias < 0) &&
                    (num.exp + num.bias < 308) &&
                    num.mant ))
                {
                    BOOST_STATIC_CONSTEXPR source_location loc
                        = BOOST_CURRENT_LOCATION;
                    return fail(cs.begin(), error::exponent_overflow, &loc);
                }

                num.bias = 0;
                num.exp = INT_MAX;
            }
        }
        else if (BOOST_JSON_UNLIKELY( num.bias > (INT_MAX - num.exp) ))
        {
            // if exponent overflowed, bias is a very large positive number,
            // and mantissa isn't zero, then we cannot parse the // number correctly if(BOOST_JSON_UNLIKELY( (num.exp == INT_MAX) && (num.bias > 0) && (num.exp - num.bias < 308) && num.mant )) { BOOST_STATIC_CONSTEXPR source_location loc = BOOST_CURRENT_LOCATION; return fail(cs.begin(), error::exponent_overflow, &loc); } num.bias = 0; num.exp = INT_MAX; } goto finish_dub; }
2700 Операция — finish_int: if(negative || (!stack_empty && num.neg)) { if(BOOST_JSON_UNLIKELY( ! h_.on_int64(static_cast< int64_t>(~num.mant + 1), {begin, cs.used(begin)}, ec_))) return fail(cs.begin()); return cs.begin(); }
2709 Если (num.mant <= INT64_MAX)
2711   Операция — finish_signed: if(BOOST_JSON_UNLIKELY( ! h_.on_int64(static_cast< int64_t>(num.mant), {begin, cs.used(begin)}, ec_))) return fail(cs.begin());
2716   Возвращает cs.begin()
2718 Если (BOOST_JSON_UNLIKELY( ! h_.on_uint64(num.mant, {begin, cs.used(begin)}, ec_)))
2720   Возвращает fail(cs.begin())
2721 Возвращает cs.begin()
2722 Операция — finish_dub: double d;
2724 Объявляет — std::size_t const size = cs.used(begin);
2725 Вызывает BOOST_ASSERT( !num_buf_.size() || precise_parsing )
2726 Вложенное определение — BOOST_IF_CONSTEXPR( precise_parsing )
2744 Объявляет — else BOOST_IF_CONSTEXPR( no_parsing )
2745 Записывает в d значение 0
2746 Объявляет — else d = detail::dec_to_float( num.mant, num.bias + (num.frac ? -num.exp : num.exp), num.neg);
2752 Если (BOOST_JSON_UNLIKELY( ! h_.on_double(d, {begin, size}, ec_)))
2754   Возвращает fail(cs.begin())
2755 Возвращает cs.begin()
```

<a id="sym-1678856"></a>

## boost::json::basic_parser::basic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 2763 · function

```
boost::json::basic_parser::basic_parser(parse_options const & opt,Args &&...args)
```

AST · строки 2763–2769

```
2766 Инициализирует — : h_(std::forward<Args>(args)...) , opt_(opt)
2768 Пустое тело функции.
```

<a id="sym-1678857"></a>

## boost::json::basic_parser::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 2776 · function

```
void boost::json::basic_parser::reset()
```

AST · строки 2776–2784

```
2778 Записывает в ec_ значение {}
2779 Вызывает st_.clear()
2780 Записывает в more_ значение true
2781 Записывает в done_ значение false
2782 Записывает в clean_ значение true
2783 Вызывает num_buf_.clear()
```

<a id="sym-1678858"></a>

## boost::json::basic_parser::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 2789 · function

```
void boost::json::basic_parser::fail(system::error_code ec)
```

AST · строки 2789–2802

```
2791 Если (! ec)
2795   Вызывает BOOST_JSON_FAIL(ec_, error::incomplete)
2797 Иначе
2799   Записывает в ec_ значение ec
2801 Записывает в done_ значение false
```

<a id="sym-1678859"></a>

## boost::json::basic_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 2809 · function

```
std::size_t boost::json::basic_parser::write_some(bool more,char const * data,std::size_t size,system::error_code & ec)
```

AST · строки 2809–2889

```
2817 Если (! clean_)
2820   Если (! ec_)
2822     Вызывает BOOST_JSON_FAIL(ec_, error::exception)
2825 Если (ec_)
2828   Записывает в ec значение ec_
2829   Возвращает 0
2831 Записывает в clean_ значение false
2832 Записывает в more_ значение more
2833 Записывает в end_ значение data + size
2834 Объявляет — const char* p;
2835 Если (BOOST_JSON_LIKELY(st_.empty()))
2838   Записывает в depth_ значение opt_.max_depth
2839   Если (BOOST_JSON_UNLIKELY( ! h_.on_document_begin(ec_)))
2842     Записывает в ec значение ec_
2843     Возвращает 0
2845   Записывает в p значение parse_document(data, std::true_type())
2847 Иначе
2849   Записывает в p значение parse_document(data, std::false_type())
2852 Если (BOOST_JSON_LIKELY(p != sentinel()))
2854   Вызывает BOOST_ASSERT(! ec_)
2855   Если (! done_)
2857     Записывает в done_ значение true
2858     Вызывает h_.on_document_end(ec_)
2861 Иначе
2863   Если (! ec_)
2865     Если (! more_)
2867       Вызывает BOOST_JSON_FAIL(ec_, error::incomplete)
2869     Иначе
2869       Если (! st_.empty())
2874         Объявляет — state st;
2875         Вызывает st_.peek(st)
2876         Если ( st == state::doc3 && ! done_)
2879           Записывает в done_ значение true
2880           Вызывает h_.on_document_end(ec_)
2884   Записывает в p значение end_
2886 Записывает в ec значение ec_
2887 Записывает в clean_ значение true
2888 Возвращает p - data
```

<a id="sym-1678860"></a>

## boost::json::basic_parser::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/basic_parser_impl.hpp, строка 2894 · function

```
std::size_t boost::json::basic_parser::write_some(bool more,char const * data,std::size_t size,std::error_code & ec)
```

AST · строки 2894–2904

```
2900 Объявляет — system::error_code jec;
2901 Объявляет — std::size_t const result = write_some(more, data, size, jec);
2902 Записывает в ec значение jec
2903 Возвращает result
```

<a id="sym-1678861"></a>

## boost::json::detail::unchecked_array::~unchecked_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/array.hpp, строка 32 · prototype

```
boost::json::detail::unchecked_array::~unchecked_array()
```

[Разбор связанной реализации](symbols-1680.md#sym-1679126)

<a id="sym-1678862"></a>

## boost::json::detail::unchecked_array::unchecked_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/array.hpp, строка 34 · function

```
boost::json::detail::unchecked_array::unchecked_array(value * data,std::size_t size,storage_ptr const & sp)
```

AST · строки 34–42

```
38 Инициализирует — : data_(data) , size_(size) , sp_(sp)
41 Пустое тело функции.
```

<a id="sym-1678863"></a>

## boost::json::detail::unchecked_array::unchecked_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/array.hpp, строка 44 · function

```
boost::json::detail::unchecked_array::unchecked_array(unchecked_array && other)
```

AST · строки 44–51

```
46 Инициализирует — : data_(other.data_) , size_(other.size_) , sp_(other.sp_)
50 Записывает в other.data_ значение nullptr
```

<a id="sym-1678864"></a>

## boost::json::detail::unchecked_array::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/array.hpp, строка 54 · function

```
storage_ptr const & boost::json::detail::unchecked_array::storage() const
```

AST · строки 54–57

```
56 Возвращает sp_
```

<a id="sym-1678865"></a>

## boost::json::detail::unchecked_array::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/array.hpp, строка 60 · function

```
std::size_t boost::json::detail::unchecked_array::size() const
```

AST · строки 60–63

```
62 Возвращает size_
```

<a id="sym-1678866"></a>

## boost::json::detail::unchecked_array::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/array.hpp, строка 67 · prototype

```
void boost::json::detail::unchecked_array::relocate(value * dest)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679127)

<a id="sym-1678867"></a>

## boost::json::detail::buffer::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 28 · prototype

```
boost::json::detail::buffer::buffer()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678868"></a>

## boost::json::detail::buffer::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 31 · function

```
bool boost::json::detail::buffer::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 31–34

```
33 Возвращает size_ == 0
```

<a id="sym-1678869"></a>

## boost::json::detail::buffer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 37 · function

```
string_view boost::json::detail::buffer::get() const
```

AST · строки 37–40

```
39 Возвращает {buf_, size_}
```

<a id="sym-1678870"></a>

## boost::json::detail::buffer::operator string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 42 · function

```
boost::json::detail::buffer::operator string_view() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает get()
```

<a id="sym-1678871"></a>

## boost::json::detail::buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 48 · function

```
char const * boost::json::detail::buffer::data() const
```

AST · строки 48–51

```
50 Возвращает buf_
```

<a id="sym-1678872"></a>

## boost::json::detail::buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 54 · function

```
size_type boost::json::detail::buffer::size() const
```

AST · строки 54–57

```
56 Возвращает size_
```

<a id="sym-1678873"></a>

## boost::json::detail::buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 60 · function

```
size_type boost::json::detail::buffer::capacity() const
```

AST · строки 60–63

```
62 Возвращает N - size_
```

<a id="sym-1678874"></a>

## boost::json::detail::buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 66 · function

```
size_type boost::json::detail::buffer::max_size() const
```

AST · строки 66–69

```
68 Возвращает N
```

<a id="sym-1678875"></a>

## boost::json::detail::buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 72 · function

```
void boost::json::detail::buffer::clear()
```

Выполняет присваивание size_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в size_ значение 0
```

<a id="sym-1678876"></a>

## boost::json::detail::buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 78 · function

```
void boost::json::detail::buffer::push_back(char ch)
```

AST · строки 78–82

```
80 Вызывает BOOST_ASSERT(capacity() > 0)
81 Записывает в buf_[size_++] значение ch
```

<a id="sym-1678877"></a>

## boost::json::detail::buffer::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 86 · function

```
void boost::json::detail::buffer::append(char const * s,size_type n)
```

AST · строки 86–93

```
90 Вызывает BOOST_ASSERT(n <= N - size_)
91 Вызывает std::memcpy(buf_ + size_, s, n)
92 Обновляет size_ операцией += с n
```

<a id="sym-1678878"></a>

## boost::json::detail::buffer::append_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/buffer.hpp, строка 97 · function

```
void boost::json::detail::buffer::append_utf8(unsigned long cp)
```

AST · строки 97–136

```
100 Объявляет — auto dest = buf_ + size_;
101 Если (cp < 0x80)
103   Вызывает BOOST_ASSERT(size_ <= N - 1)
104   Записывает в dest[0] значение static_cast<char>(cp)
105   Обновляет size_ операцией += с 1
106   Завершает вызов без значения
109 Если (cp < 0x800)
111   Вызывает BOOST_ASSERT(size_ <= N - 2)
112   Записывает в dest[0] значение static_cast<char>( (cp >> 6) | 0xc0)
113   Записывает в dest[1] значение static_cast<char>( (cp & 0x3f) | 0x80)
114   Обновляет size_ операцией += с 2
115   Завершает вызов без значения
118 Если (cp < 0x10000)
120   Вызывает BOOST_ASSERT(size_ <= N - 3)
121   Записывает в dest[0] значение static_cast<char>( (cp >> 12) | 0xe0)
122   Записывает в dest[1] значение static_cast<char>(((cp >> 6) & 0x3f) | 0x80)
123   Записывает в dest[2] значение static_cast<char>( (cp & 0x3f) | 0x80)
124   Обновляет size_ операцией += с 3
125   Завершает вызов без значения
129 Вызывает BOOST_ASSERT(size_ <= N - 4)
130 Записывает в dest[0] значение static_cast<char>( (cp >> 18) | 0xf0)
131 Записывает в dest[1] значение static_cast<char>(((cp >> 12) & 0x3f) | 0x80)
132 Записывает в dest[2] значение static_cast<char>(((cp >> 6) & 0x3f) | 0x80)
133 Записывает в dest[3] значение static_cast<char>( (cp & 0x3f) | 0x80)
134 Обновляет size_ операцией += с 4
```

<a id="sym-1678879"></a>

## boost::json::detail::charconv::detail::compute_float64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/compute_float64.hpp, строка 30 · function

```
double boost::json::detail::charconv::detail::compute_float64(std::int64_t power,std::uint64_t i,bool negative,bool & success)
```

AST с фрагментами · строки 30–197

```
32 Объявляет — static constexpr auto smallest_power = -325;
33 Объявляет — static constexpr auto largest_power = 308;
39 Ветка препроцессора — #if (FLT_EVAL_METHOD != 1) && (FLT_EVAL_METHOD != 0)
40   Если (0 <= power && power <= 22 && i <= UINT64_C(9007199254740991))
42     Если (-22 <= power && power <= 22 && i <= UINT64_C(9007199254740991))
54       Объявляет — auto d = static_cast<double>(i);
56       Если (power < 0)
58         Записывает в d значение d / powers_of_ten[-power]
60       Иначе
62         Записывает в d значение d * powers_of_ten[power]
65       Если (negative)
67         Записывает в d значение -d
70       Записывает в success значение true
71       Возвращает d
92   Если (i == 0 || power < smallest_power)
94     Возвращает negative ? -0.0 : 0.0
96   Иначе
96     Если (power > largest_power)
98       Возвращает negative ? -HUGE_VAL : HUGE_VAL
101   Объявляет — const std::uint64_t factor_significand = significand_64[power - smallest_power];
102   Объявляет — const std::int64_t exponent = (((152170 + 65536) * power) >> 16) + 1024 + 63;
103   Объявляет — int leading_zeros = boost::core::countl_zero(i);
104   Обновляет i операцией <<= с static_cast<std::uint64_t>(leading_zeros)
106   Объявляет — uint128 product = umul128(i, factor_significand);
107   Объявляет — std::uint64_t low = product.low;
108   Объявляет — std::uint64_t high = product.high;
124   Если (BOOST_UNLIKELY((high & 0x1FF) == 0x1FF) && (low + i < low))
126     Объявляет — const std::uint64_t factor_significand_low = significand_128[power - smallest_power];
127     Записывает в product значение umul128(i, factor_significand_low)
129     Объявляет — const std::uint64_t product_middle2 = product.high;
130     Объявляет — const std::uint64_t product_middle1 = low;
131     Объявляет — std::uint64_t product_high = high;
132     Объявляет — const std::uint64_t product_middle = product_middle1 + product_middle2;
134     Если (product_middle < product_middle1)
136       Операция — product_high++
151     Записывает в low значение product_middle
152     Записывает в high значение product_high
157   Объявляет — const std::uint64_t upper_bit = high >> 63;
158   Объявляет — std::uint64_t significand = high >> (upper_bit + 9);
159   Обновляет leading_zeros операцией += с static_cast<int>(1 ^ upper_bit)
162   Если (BOOST_UNLIKELY((low == 0) && ((high & 0x1FF) == 0) && ((significand & 3) == 1)))
165     Записывает в success значение false
166     Возвращает 0
169   Обновляет significand операцией += с significand & 1
170   Обновляет significand операцией >>= с 1
173   Если (significand >= (UINT64_C(1) << 53))
175     Записывает в significand значение (UINT64_C(1) << 52)
176     Операция — leading_zeros--
179   Обновляет significand операцией &= с ~(UINT64_C(1) << 52)
180   Объявляет — const std::uint64_t real_exponent = exponent - leading_zeros;
183   Если (BOOST_UNLIKELY((real_exponent < 1) || (real_exponent > 2046)))
185     Записывает в success значение false
186     Возвращает 0
189   Обновляет significand операцией |= с real_exponent << 52
190   Обновляет significand операцией |= с ((static_cast<std::uint64_t>(negative) << 63))
192   Объявляет — double d;
193   Вызывает std::memcpy(&d, &significand, sizeof(d))
195   Записывает в success значение true
196   Возвращает d
```

<a id="sym-1678880"></a>

## boost::json::detail::charconv::detail::uint128::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/emulated128.hpp, строка 27 · function

```
uint128 & boost::json::detail::charconv::detail::uint128::operator +=(std::uint64_t n)
```

Границы Ctags · строки 27–56

```
29 Ветка препроцессора — #if BOOST_JSON_HAS_BUILTIN(__builtin_addcll)
31   Объявляет — unsigned long long carry;
32   Записывает в low значение __builtin_addcll(low, n, 0, &carry)
33   Записывает в high значение __builtin_addcll(high, 0, carry, &carry)
35   Ветка препроцессора — #elif BOOST_JSON_HAS_BUILTIN(__builtin_ia32_addcarryx_u64)
37     Объявляет — unsigned long long result;
38     Объявляет — auto carry = __builtin_ia32_addcarryx_u64(0, low, n, &result);
39     Записывает в low значение result
40     Вызывает __builtin_ia32_addcarryx_u64(carry, high, 0, &result)
41     Записывает в high значение result
43     Ветка препроцессора — #elif defined(BOOST_MSVC) && defined(_M_X64)
45       Объявляет — auto carry = _addcarry_u64(0, low, n, &low);
46       Вызывает _addcarry_u64(carry, high, 0, &high)
48       Ветка препроцессора — #else
50         Объявляет — auto sum = low + n;
51         Обновляет high операцией += с (sum < low ? 1 : 0)
52         Записывает в low значение sum
55 Возвращает *this
```

<a id="sym-1678881"></a>

## boost::json::detail::charconv::detail::umul64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/emulated128.hpp, строка 59 · function

```
std::uint64_t boost::json::detail::charconv::detail::umul64(std::uint32_t x,std::uint32_t y)
```

AST · строки 59–70

```
61 Ветка препроцессора — #if defined(BOOST_JSON_HAS_MSVC_32BIT_INTRINSICS) && !defined(_M_ARM)
63   Возвращает __emulu(x, y)
65   Ветка препроцессора — #else
67     Возвращает x * static_cast<std::uint64_t>(y)
```

<a id="sym-1678882"></a>

## boost::json::detail::charconv::detail::umul128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/emulated128.hpp, строка 73 · function

```
BOOST_JSON_SAFEBUFFERS uint128 boost::json::detail::charconv::detail::umul128(std::uint64_t x,std::uint64_t y)
```

AST · строки 73–111

```
75 Ветка препроцессора — #if defined(BOOST_HAS_INT128)
77   Объявляет — auto result = static_cast<boost::uint128_type>(x) * static_cast<boost::uint128_type>(y);
78   Возвращает {static_cast<std::uint64_t>(result >> 64), static_cast<std::uint64_t>(result)}
80   Ветка препроцессора — #elif defined(BOOST_JSON_HAS_MSVC_64BIT_INTRINSICS) && !defined(_M_ARM64)
82     Объявляет — std::uint64_t high;
83     Объявляет — std::uint64_t low = _umul128(x, y, &high);
84     Возвращает {high, low}
87     Ветка препроцессора — #elif defined(_M_ARM64) && !defined(__MINGW32__)
89       Объявляет — std::uint64_t high = __umulh(x, y);
90       Объявляет — std::uint64_t low = x * y;
91       Возвращает {high, low}
93       Ветка препроцессора — #else
95         Объявляет — auto a = static_cast<std::uint32_t>(x >> 32);
96         Объявляет — auto b = static_cast<std::uint32_t>(x);
97         Объявляет — auto c = static_cast<std::uint32_t>(y >> 32);
98         Объявляет — auto d = static_cast<std::uint32_t>(y);
100         Объявляет — auto ac = umul64(a, c);
101         Объявляет — auto bc = umul64(b, c);
102         Объявляет — auto ad = umul64(a, d);
103         Объявляет — auto bd = umul64(b, d);
105         Объявляет — auto intermediate = (bd >> 32) + static_cast<std::uint32_t>(ad) + static_cast<std::uint32_t>(bc);
107         Возвращает {ac + (intermediate >> 32) + (ad >> 32) + (bc >> 32), (intermediate << 32) + static_cast<std::uint32_t>(bd)}
```

<a id="sym-1678883"></a>

## boost::json::detail::charconv::detail::umul128_upper64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/emulated128.hpp, строка 113 · function

```
BOOST_JSON_SAFEBUFFERS std::uint64_t boost::json::detail::charconv::detail::umul128_upper64(std::uint64_t x,std::uint64_t y)
```

Границы Ctags · строки 113–141

```
115 Ветка препроцессора — #if defined(BOOST_HAS_INT128)
117   Объявляет — auto result = static_cast<boost::uint128_type>(x) * static_cast<boost::uint128_type>(y);
118   Возвращает static_cast<std::uint64_t>(result >> 64)
120   Ветка препроцессора — #elif defined(BOOST_JSON_HAS_MSVC_64BIT_INTRINSICS)
122     Возвращает __umulh(x, y)
124     Ветка препроцессора — #else
126       Объявляет — auto a = static_cast<std::uint32_t>(x >> 32);
127       Объявляет — auto b = static_cast<std::uint32_t>(x);
128       Объявляет — auto c = static_cast<std::uint32_t>(y >> 32);
129       Объявляет — auto d = static_cast<std::uint32_t>(y);
131       Объявляет — auto ac = umul64(a, c);
132       Объявляет — auto bc = umul64(b, c);
133       Объявляет — auto ad = umul64(a, d);
134       Объявляет — auto bd = umul64(b, d);
136       Объявляет — auto intermediate = (bd >> 32) + static_cast<std::uint32_t>(ad) + static_cast<std::uint32_t>(bc);
138       Возвращает ac + (intermediate >> 32) + (ad >> 32) + (bc >> 32)
```

<a id="sym-1678884"></a>

## boost::json::detail::charconv::detail::umul192_upper128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/emulated128.hpp, строка 145 · function

```
BOOST_JSON_SAFEBUFFERS uint128 boost::json::detail::charconv::detail::umul192_upper128(std::uint64_t x,uint128 y)
```

AST · строки 145–150

```
147 Объявляет — auto r = umul128(x, y.high);
148 Обновляет r операцией += с umul128_upper64(x, y.low)
149 Возвращает r
```

<a id="sym-1678885"></a>

## boost::json::detail::charconv::detail::umul96_upper64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/emulated128.hpp, строка 154 · function

```
std::uint64_t boost::json::detail::charconv::detail::umul96_upper64(std::uint32_t x,std::uint64_t y)
```

AST · строки 154–171

```
156 Ветка препроцессора — #if defined(BOOST_HAS_INT128) || defined(BOOST_JSON_HAS_MSVC_64BIT_INTRINSICS)
158   Возвращает umul128_upper64(static_cast<std::uint64_t>(x) << 32, y)
160   Ветка препроцессора — #else
162     Объявляет — auto yh = static_cast<std::uint32_t>(y >> 32);
163     Объявляет — auto yl = static_cast<std::uint32_t>(y);
165     Объявляет — auto xyh = umul64(x, yh);
166     Объявляет — auto xyl = umul64(x, yl);
168     Возвращает xyh + (xyl >> 32)
```

<a id="sym-1678886"></a>

## boost::json::detail::charconv::detail::umul192_lower128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/emulated128.hpp, строка 175 · function

```
BOOST_JSON_SAFEBUFFERS uint128 boost::json::detail::charconv::detail::umul192_lower128(std::uint64_t x,uint128 y)
```

AST · строки 175–180

```
177 Объявляет — auto high = x * y.high;
178 Объявляет — auto highlow = umul128(x, y.low);
179 Возвращает {high + highlow.high, highlow.low}
```

<a id="sym-1678887"></a>

## boost::json::detail::charconv::detail::umul96_lower64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/emulated128.hpp, строка 184 · function

```
std::uint64_t boost::json::detail::charconv::detail::umul96_lower64(std::uint32_t x,std::uint64_t y)
```

AST · строки 184–187

```
186 Возвращает x * y
```

<a id="sym-1678888"></a>

## boost::json::detail::charconv::detail::fast_float::is_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 23 · function

```
BOOST_FORCEINLINE bool boost::json::detail::charconv::detail::fast_float::is_integer(UC c)
```

AST · строки 23–25

```
24 Возвращает !(c > UC('9') || c < UC('0'))
```

<a id="sym-1678889"></a>

## boost::json::detail::charconv::detail::fast_float::byteswap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 27 · function

```
BOOST_FORCEINLINE uint64_t boost::json::detail::charconv::detail::fast_float::byteswap(uint64_t val)
```

AST · строки 27–36

```
28 Возвращает (val & 0xFF00000000000000) >> 56 | (val & 0x00FF000000000000) >> 40 | (val & 0x0000FF0000000000) >> 24 | (val & 0x000000FF00000000) >> 8 | (val & 0x00000000FF000000) << 8 | (val & 0x0000000000FF0000) << 24 | (val & 0x000000000000FF00) << 40 | (val & 0x00000000000000FF) << 56
```

<a id="sym-1678890"></a>

## boost::json::detail::charconv::detail::fast_float::read_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 39 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 uint64_t boost::json::detail::charconv::detail::fast_float::read_u64(const char * chars)
```

AST · строки 39–52

```
40 Если (cpp20_and_in_constexpr())
41   Объявляет — uint64_t val = 0;
42   Цикл — for(int i = 0; i < 8; ++i)
43     Обновляет val операцией |= с uint64_t(*chars) << (i*8)
44     Операция — ++chars
46   Возвращает val
48 Объявляет — uint64_t val;
49 Вызывает ::memcpy(&val, chars, sizeof(uint64_t))
50 Вызывает endian::little_to_native_inplace(val)
51 Возвращает val
```

<a id="sym-1678891"></a>

## boost::json::detail::charconv::detail::fast_float::write_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 55 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::write_u64(uint8_t * chars,uint64_t val)
```

AST · строки 55–66

```
56 Если (cpp20_and_in_constexpr())
57   Цикл — for(int i = 0; i < 8; ++i)
58     Записывает в *chars значение uint8_t(val)
59     Обновляет val операцией >>= с 8
60     Операция — ++chars
62   Завершает вызов без значения
64 Вызывает endian::native_to_little_inplace(val)
65 Вызывает ::memcpy(chars, &val, sizeof(uint64_t))
```

<a id="sym-1678892"></a>

## boost::json::detail::charconv::detail::fast_float::parse_eight_digits_unrolled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 70 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE uint32_t boost::json::detail::charconv::detail::fast_float::parse_eight_digits_unrolled(uint64_t val)
```

AST · строки 70–78

```
71 Объявляет — constexpr uint64_t mask = 0x000000FF000000FF;
72 Объявляет — constexpr uint64_t mul1 = 0x000F424000000064;
73 Объявляет — constexpr uint64_t mul2 = 0x0000271000000001;
74 Обновляет val операцией -= с 0x3030303030303030
75 Записывает в val значение (val * 10) + (val >> 8)
76 Записывает в val значение (((val & mask) * mul1) + (((val >> 16) & mask) * mul2)) >> 32
77 Возвращает uint32_t(val)
```

<a id="sym-1678893"></a>

## boost::json::detail::charconv::detail::fast_float::parse_eight_digits_unrolled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 81 · function

```
BOOST_FORCEINLINE uint32_t boost::json::detail::charconv::detail::fast_float::parse_eight_digits_unrolled(const char16_t *)
```

AST · строки 81–83

```
82 Возвращает 0
```

<a id="sym-1678894"></a>

## boost::json::detail::charconv::detail::fast_float::parse_eight_digits_unrolled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 86 · function

```
BOOST_FORCEINLINE uint32_t boost::json::detail::charconv::detail::fast_float::parse_eight_digits_unrolled(const char32_t *)
```

AST · строки 86–88

```
87 Возвращает 0
```

<a id="sym-1678895"></a>

## boost::json::detail::charconv::detail::fast_float::parse_eight_digits_unrolled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 91 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 uint32_t boost::json::detail::charconv::detail::fast_float::parse_eight_digits_unrolled(const char * chars)
```

AST · строки 91–93

```
92 Возвращает parse_eight_digits_unrolled(read_u64(chars))
```

<a id="sym-1678896"></a>

## boost::json::detail::charconv::detail::fast_float::is_made_of_eight_digits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 96 · function

```
BOOST_FORCEINLINE bool boost::json::detail::charconv::detail::fast_float::is_made_of_eight_digits_fast(uint64_t val)
```

AST · строки 96–98

```
97 Возвращает !((((val + 0x4646464646464646) | (val - 0x3030303030303030)) & 0x8080808080808080))
```

<a id="sym-1678897"></a>

## boost::json::detail::charconv::detail::fast_float::is_made_of_eight_digits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 101 · function

```
BOOST_FORCEINLINE bool boost::json::detail::charconv::detail::fast_float::is_made_of_eight_digits_fast(const char16_t *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–103

```
102 Возвращает false
```

<a id="sym-1678898"></a>

## boost::json::detail::charconv::detail::fast_float::is_made_of_eight_digits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 106 · function

```
BOOST_FORCEINLINE bool boost::json::detail::charconv::detail::fast_float::is_made_of_eight_digits_fast(const char32_t *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–108

```
107 Возвращает false
```

<a id="sym-1678899"></a>

## boost::json::detail::charconv::detail::fast_float::is_made_of_eight_digits_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 111 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::is_made_of_eight_digits_fast(const char * chars)
```

AST · строки 111–113

```
112 Возвращает is_made_of_eight_digits_fast(read_u64(chars))
```

<a id="sym-1678900"></a>

## boost::json::detail::charconv::detail::fast_float::parse_number_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/ascii_number.hpp, строка 133 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 parsed_number_string_t<UC> boost::json::detail::charconv::detail::fast_float::parse_number_string(UC const * p,UC const * pend,parse_options_t<UC> options)
```

AST · строки 133–274

```
134 Объявляет — chars_format const fmt = options.format;
135 Объявляет — UC const decimal_point = options.decimal_point;
137 Объявляет — parsed_number_string_t<UC> answer;
138 Записывает в answer.valid значение false
139 Записывает в answer.too_many_digits значение false
140 Записывает в answer.negative значение (*p == UC('-'))
141 Если (*p == UC('-'))
143   Операция — ++p
144   Если (p == pend)
145     Возвращает answer
147   Если (!is_integer(*p) && (*p != decimal_point))
148     Возвращает answer
151 Объявляет — UC const * const start_digits = p;
153 Объявляет — uint64_t i = 0;
155 Цикл с условием — while ((p != pend) && is_integer(*p))
158   Записывает в i значение 10 * i + uint64_t(*p - UC('0'))
160   Операция — ++p
162 Объявляет — UC const * const end_of_integer_part = p;
163 Объявляет — int64_t digit_count = int64_t(end_of_integer_part - start_digits);
164 Записывает в answer.integer значение span<const UC>(start_digits, size_t(digit_count))
165 Объявляет — int64_t exponent = 0;
166 Если ((p != pend) && (*p == decimal_point))
167   Операция — ++p
168   Объявляет — UC const * before = p;
171   Если (std::is_same<UC,char>::value)
172     Цикл с условием — while ((std::distance(p, pend) >= 8) && is_made_of_eight_digits_fast(p))
173       Записывает в i значение i * 100000000 + parse_eight_digits_unrolled(p)
174       Обновляет p операцией += с 8
177   Цикл с условием — while ((p != pend) && is_integer(*p))
178     Объявляет — uint8_t digit = uint8_t(*p - UC('0'));
179     Операция — ++p
180     Записывает в i значение i * 10 + digit
182   Записывает в exponent значение before - p
183   Записывает в answer.fraction значение span<const UC>(before, size_t(p - before))
184   Обновляет digit_count операцией -= с exponent
187 Если (digit_count == 0)
188   Возвращает answer
190 Объявляет — int64_t exp_number = 0;
191 Если (((unsigned)fmt & (unsigned)chars_format::scientific) && (p != pend) && ((UC('e') == *p) || (UC('E') == *p)))
192   Объявляет — UC const * location_of_e = p;
193   Операция — ++p
194   Объявляет — bool neg_exp = false;
195   Если ((p != pend) && (UC('-') == *p))
196     Записывает в neg_exp значение true
197     Операция — ++p
198   Иначе
198     Если ((p != pend) && (UC('+') == *p))
199       Операция — ++p
201   Если ((p == pend) || !is_integer(*p))
202     Если (!((unsigned)fmt & (unsigned)chars_format::fixed))
204       Возвращает answer
207     Записывает в p значение location_of_e
208   Иначе
209     Цикл с условием — while ((p != pend) && is_integer(*p))
210       Объявляет — uint8_t digit = uint8_t(*p - UC('0'));
211       Если (exp_number < 0x10000000)
212         Записывает в exp_number значение 10 * exp_number + digit
214       Операция — ++p
216     Если (neg_exp)
216       Записывает в exp_number значение - exp_number
217     Обновляет exponent операцией += с exp_number
219 Иначе
221   Если (((unsigned)fmt & (unsigned)chars_format::scientific) && !((unsigned)fmt & (unsigned)chars_format::fixed))
223     Возвращает answer
226 Записывает в answer.lastmatch значение p
227 Записывает в answer.valid значение true
234 Если (digit_count > 19)
239   Объявляет — UC const * start = start_digits;
240   Цикл с условием — while ((start != pend) && (*start == UC('0') || *start == decimal_point))
241     Если (*start == UC('0'))
241       Операция — digit_count --
242     Операция — start++
244   Если (digit_count > 19)
245     Записывает в answer.too_many_digits значение true
249     Записывает в i значение 0
250     Записывает в p значение answer.integer.ptr
251     Объявляет — UC const * int_end = p + answer.integer.len();
252     Объявляет — constexpr uint64_t minimal_nineteen_digit_integer{1000000000000000000};
253     Цикл с условием — while((i < minimal_nineteen_digit_integer) && (p != int_end))
254       Записывает в i значение i * 10 + uint64_t(*p - UC('0'))
255       Операция — ++p
257     Если (i >= minimal_nineteen_digit_integer)
258       Записывает в exponent значение end_of_integer_part - p + exp_number
259     Иначе
260       Записывает в p значение answer.fraction.ptr
261       Объявляет — UC const * frac_end = p + answer.fraction.len();
262       Цикл с условием — while((i < minimal_nineteen_digit_integer) && (p != frac_end))
263         Записывает в i значение i * 10 + uint64_t(*p - UC('0'))
264         Операция — ++p
266       Записывает в exponent значение answer.fraction.ptr - p + exp_number
271 Записывает в answer.exponent значение exponent
272 Записывает в answer.mantissa значение i
273 Возвращает answer
```

<a id="sym-1678901"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::stackvec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 52 · prototype

```
boost::json::detail::charconv::detail::fast_float::stackvec::stackvec()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1678902"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::stackvec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 53 · prototype

```
boost::json::detail::charconv::detail::fast_float::stackvec::stackvec(const stackvec &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1678903"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 54 · prototype

```
stackvec & boost::json::detail::charconv::detail::fast_float::stackvec::operator =(const stackvec &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1678904"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::stackvec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 55 · prototype

```
boost::json::detail::charconv::detail::fast_float::stackvec::stackvec(stackvec &&)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1678905"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 56 · prototype

```
stackvec & boost::json::detail::charconv::detail::fast_float::stackvec::operator =(stackvec && other)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1678906"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::stackvec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 59 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 boost::json::detail::charconv::detail::fast_float::stackvec::stackvec(limb_span s)
```

Передаёт управление try_extend с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает try_extend(s)
```

<a id="sym-1678907"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 63 · function

```
BOOST_JSON_CXX14_CONSTEXPR limb & boost::json::detail::charconv::detail::fast_float::stackvec::operator [](size_t index)
```

Границы Ctags · строки 63–66

```
64 Вызывает BOOST_ASSERT(index < length)
65 Возвращает data[index]
```

<a id="sym-1678908"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 67 · function

```
BOOST_JSON_CXX14_CONSTEXPR const limb & boost::json::detail::charconv::detail::fast_float::stackvec::operator [](size_t index) const
```

Границы Ctags · строки 67–70

```
68 Вызывает BOOST_ASSERT(index < length)
69 Возвращает data[index]
```

<a id="sym-1678909"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::rindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 72 · function

```
BOOST_JSON_CXX14_CONSTEXPR const limb & boost::json::detail::charconv::detail::fast_float::stackvec::rindex(size_t index) const
```

Границы Ctags · строки 72–76

```
73 Вызывает BOOST_ASSERT(index < length)
74 Объявляет — size_t rindex = length - index - 1;
75 Возвращает data[rindex]
```

<a id="sym-1678910"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::set_len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 79 · function

```
BOOST_JSON_CXX14_CONSTEXPR void boost::json::detail::charconv::detail::fast_float::stackvec::set_len(size_t len)
```

AST · строки 79–81

```
80 Записывает в length значение uint16_t(len)
```

<a id="sym-1678911"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 82 · function

```
size_t boost::json::detail::charconv::detail::fast_float::stackvec::len() const
```

AST · строки 82–84

```
83 Возвращает length
```

<a id="sym-1678912"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 85 · function

```
bool boost::json::detail::charconv::detail::fast_float::stackvec::is_empty() const
```

Результат определяет оператор == для левого операнда length и правого операнда 0.

AST · строки 85–87

```
86 Возвращает length == 0
```

<a id="sym-1678913"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 88 · function

```
size_t boost::json::detail::charconv::detail::fast_float::stackvec::capacity() const
```

AST · строки 88–90

```
89 Возвращает size
```

<a id="sym-1678914"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::push_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 92 · function

```
BOOST_JSON_CXX14_CONSTEXPR void boost::json::detail::charconv::detail::fast_float::stackvec::push_unchecked(limb value)
```

AST · строки 92–95

```
93 Записывает в data[length] значение value
94 Операция — length++
```

<a id="sym-1678915"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::try_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 97 · function

```
BOOST_JSON_CXX14_CONSTEXPR bool boost::json::detail::charconv::detail::fast_float::stackvec::try_push(limb value)
```

AST · строки 97–104

```
98 Если (len() < capacity())
99   Вызывает push_unchecked(value)
100   Возвращает true
101 Иначе
102   Возвращает false
```

<a id="sym-1678916"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::extend_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 106 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::stackvec::extend_unchecked(limb_span s)
```

AST · строки 106–110

```
107 Объявляет — limb* ptr = data + length;
108 Вызывает std::copy_n(s.ptr, s.len(), ptr)
109 Вызывает set_len(len() + s.len())
```

<a id="sym-1678917"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::try_extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 112 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::stackvec::try_extend(limb_span s)
```

AST · строки 112–119

```
113 Если (len() + s.len() <= capacity())
114   Вызывает extend_unchecked(s)
115   Возвращает true
116 Иначе
117   Возвращает false
```

<a id="sym-1678918"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::resize_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 124 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::stackvec::resize_unchecked(size_t new_len,limb value)
```

AST · строки 124–134

```
125 Если (new_len > len())
126   Объявляет — size_t count = new_len - len();
127   Объявляет — limb* first = data + len();
128   Объявляет — limb* last = first + count;
129   Вызывает ::std::fill(first, last, value)
130   Вызывает set_len(new_len)
131 Иначе
132   Вызывает set_len(new_len)
```

<a id="sym-1678919"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::try_resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 136 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::stackvec::try_resize(size_t new_len,limb value)
```

AST · строки 136–143

```
137 Если (new_len > capacity())
138   Возвращает false
139 Иначе
140   Вызывает resize_unchecked(new_len, value)
141   Возвращает true
```

<a id="sym-1678920"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::nonzero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 147 · function

```
BOOST_JSON_CXX14_CONSTEXPR bool boost::json::detail::charconv::detail::fast_float::stackvec::nonzero(size_t index) const
```

AST · строки 147–155

```
148 Цикл с условием — while (index < len())
149   Если (rindex(index) != 0)
150     Возвращает true
152   Операция — index++
154 Возвращает false
```

<a id="sym-1678921"></a>

## boost::json::detail::charconv::detail::fast_float::stackvec::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 157 · function

```
BOOST_JSON_CXX14_CONSTEXPR void boost::json::detail::charconv::detail::fast_float::stackvec::normalize()
```

AST · строки 157–161

```
158 Цикл с условием — while (len() > 0 && rindex(0) == 0)
159   Операция — length--
```

<a id="sym-1678922"></a>

## boost::json::detail::charconv::detail::fast_float::empty_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 165 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE uint64_t boost::json::detail::charconv::detail::fast_float::empty_hi64(bool & truncated)
```

AST · строки 165–168

```
166 Записывает в truncated значение false
167 Возвращает 0
```

<a id="sym-1678923"></a>

## boost::json::detail::charconv::detail::fast_float::uint64_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 171 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 uint64_t boost::json::detail::charconv::detail::fast_float::uint64_hi64(uint64_t r0,bool & truncated)
```

AST · строки 171–175

```
172 Записывает в truncated значение false
173 Объявляет — int shl = leading_zeroes(r0);
174 Возвращает r0 << shl
```

<a id="sym-1678924"></a>

## boost::json::detail::charconv::detail::fast_float::uint64_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 178 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 uint64_t boost::json::detail::charconv::detail::fast_float::uint64_hi64(uint64_t r0,uint64_t r1,bool & truncated)
```

AST · строки 178–188

```
179 Объявляет — int shl = leading_zeroes(r0);
180 Если (shl == 0)
181   Записывает в truncated значение r1 != 0
182   Возвращает r0
183 Иначе
184   Объявляет — int shr = 64 - shl;
185   Записывает в truncated значение (r1 << shl) != 0
186   Возвращает (r0 << shl) | (r1 >> shr)
```

<a id="sym-1678925"></a>

## boost::json::detail::charconv::detail::fast_float::uint32_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 191 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 uint64_t boost::json::detail::charconv::detail::fast_float::uint32_hi64(uint32_t r0,bool & truncated)
```

Возвращает результат uint64_hi64 с аргументами r0, truncated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает uint64_hi64(r0, truncated)
```

<a id="sym-1678926"></a>

## boost::json::detail::charconv::detail::fast_float::uint32_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 196 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 uint64_t boost::json::detail::charconv::detail::fast_float::uint32_hi64(uint32_t r0,uint32_t r1,bool & truncated)
```

AST · строки 196–200

```
197 Объявляет — uint64_t x0 = r0;
198 Объявляет — uint64_t x1 = r1;
199 Возвращает uint64_hi64((x0 << 32) | x1, truncated)
```

<a id="sym-1678927"></a>

## boost::json::detail::charconv::detail::fast_float::uint32_hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 203 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 uint64_t boost::json::detail::charconv::detail::fast_float::uint32_hi64(uint32_t r0,uint32_t r1,uint32_t r2,bool & truncated)
```

AST · строки 203–208

```
204 Объявляет — uint64_t x0 = r0;
205 Объявляет — uint64_t x1 = r1;
206 Объявляет — uint64_t x2 = r2;
207 Возвращает uint64_hi64(x0, (x1 << 32) | x2, truncated)
```

<a id="sym-1678928"></a>

## boost::json::detail::charconv::detail::fast_float::scalar_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 215 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 limb boost::json::detail::charconv::detail::fast_float::scalar_add(limb x,limb y,bool & overflow)
```

AST · строки 215–231

```
216 Объявляет — limb z;
218 Ветка препроцессора — #if defined(__has_builtin)
219   Ветка препроцессора — #if __has_builtin(__builtin_add_overflow)
220     Если (!cpp20_and_in_constexpr())
221       Записывает в overflow значение __builtin_add_overflow(x, y, &z)
222       Возвращает z
228 Записывает в z значение x + y
229 Записывает в overflow значение z < x
230 Возвращает z
```

<a id="sym-1678929"></a>

## boost::json::detail::charconv::detail::fast_float::scalar_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 235 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 limb boost::json::detail::charconv::detail::fast_float::scalar_mul(limb x,limb y,limb & carry)
```

AST · строки 235–257

```
236 Ветка препроцессора — #ifdef BOOST_JSON_FASTFLOAT_64BIT_LIMB
237   Ветка препроцессора — #if defined(__SIZEOF_INT128__)
239     Объявляет — __uint128_t z = __uint128_t(x) * __uint128_t(y) + __uint128_t(carry);
240     Записывает в carry значение limb(z >> limb_bits)
241     Возвращает limb(z)
242     Ветка препроцессора — #else
245       Объявляет — value128 z = full_multiplication(x, y);
246       Объявляет — bool overflow;
247       Записывает в z.low значение scalar_add(z.low, carry, overflow)
248       Обновляет z.high операцией += с uint64_t(overflow)
249       Записывает в carry значение z.high
250       Возвращает z.low
252   Ветка препроцессора — #else
253     Объявляет — uint64_t z = uint64_t(x) * uint64_t(y) + uint64_t(carry);
254     Записывает в carry значение limb(z >> limb_bits)
255     Возвращает limb(z)
```

<a id="sym-1678930"></a>

## boost::json::detail::charconv::detail::fast_float::small_add_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 263 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::small_add_from(stackvec<size> & vec,limb y,size_t start)
```

AST · строки 263–276

```
264 Объявляет — size_t index = start;
265 Объявляет — limb carry = y;
266 Объявляет — bool overflow;
267 Цикл с условием — while (carry != 0 && index < vec.len())
268   Записывает в vec[index] значение scalar_add(vec[index], carry, overflow)
269   Записывает в carry значение limb(overflow)
270   Обновляет index операцией += с 1
272 Если (carry != 0)
273   Вызывает BOOST_JSON_FASTFLOAT_TRY(vec.try_push(carry))
275 Возвращает true
```

<a id="sym-1678931"></a>

## boost::json::detail::charconv::detail::fast_float::small_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 281 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::small_add(stackvec<size> & vec,limb y)
```

Возвращает результат small_add_from с аргументами vec, y, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–283

```
282 Возвращает small_add_from(vec, y, 0)
```

<a id="sym-1678932"></a>

## boost::json::detail::charconv::detail::fast_float::small_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 288 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::small_mul(stackvec<size> & vec,limb y)
```

AST · строки 288–297

```
289 Объявляет — limb carry = 0;
290 Цикл — for (size_t index = 0; index < vec.len(); index++)
291   Записывает в vec[index] значение scalar_mul(vec[index], y, carry)
293 Если (carry != 0)
294   Вызывает BOOST_JSON_FASTFLOAT_TRY(vec.try_push(carry))
296 Возвращает true
```

<a id="sym-1678933"></a>

## boost::json::detail::charconv::detail::fast_float::large_add_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 303 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::large_add_from(stackvec<size> & x,limb_span y,size_t start)
```

AST · строки 303–329

```
306 Если (x.len() < start || y.len() > x.len() - start)
307   Вызывает BOOST_JSON_FASTFLOAT_TRY(x.try_resize(y.len() + start, 0))
310 Объявляет — bool carry = false;
311 Цикл — for (size_t index = 0; index < y.len(); index++)
312   Объявляет — limb xi = x[index + start];
313   Объявляет — limb yi = y[index];
314   Объявляет — bool c1 = false;
315   Объявляет — bool c2 = false;
316   Записывает в xi значение scalar_add(xi, yi, c1)
317   Если (carry)
318     Записывает в xi значение scalar_add(xi, 1, c2)
320   Записывает в x[index + start] значение xi
321   Записывает в carry значение c1 | c2
325 Если (carry)
326   Вызывает BOOST_JSON_FASTFLOAT_TRY(small_add_from(x, 1, y.len() + start))
328 Возвращает true
```

<a id="sym-1678934"></a>

## boost::json::detail::charconv::detail::fast_float::large_add_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 334 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::large_add_from(stackvec<size> & x,limb_span y)
```

Возвращает результат large_add_from с аргументами x, y, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–336

```
335 Возвращает large_add_from(x, y, 0)
```

<a id="sym-1678935"></a>

## boost::json::detail::charconv::detail::fast_float::long_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 341 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::long_mul(stackvec<size> & x,limb_span y)
```

AST · строки 341–365

```
342 Объявляет — limb_span xs = limb_span(x.data, x.len());
343 Объявляет — stackvec<size> z(xs);
344 Объявляет — limb_span zs = limb_span(z.data, z.len());
346 Если (y.len() != 0)
347   Объявляет — limb y0 = y[0];
348   Вызывает BOOST_JSON_FASTFLOAT_TRY(small_mul(x, y0))
349   Цикл — for (size_t index = 1; index < y.len(); index++)
350     Объявляет — limb yi = y[index];
351     Объявляет — stackvec<size> zi;
352     Если (yi != 0)
354       Вызывает zi.set_len(0)
355       Вызывает BOOST_JSON_FASTFLOAT_TRY(zi.try_extend(zs))
356       Вызывает BOOST_JSON_FASTFLOAT_TRY(small_mul(zi, yi))
357       Объявляет — limb_span zis = limb_span(zi.data, zi.len());
358       Вызывает BOOST_JSON_FASTFLOAT_TRY(large_add_from(x, zis, index))
363 Вызывает x.normalize()
364 Возвращает true
```

<a id="sym-1678936"></a>

## boost::json::detail::charconv::detail::fast_float::large_mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 370 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::large_mul(stackvec<size> & x,limb_span y)
```

AST · строки 370–377

```
371 Если (y.len() == 1)
372   Вызывает BOOST_JSON_FASTFLOAT_TRY(small_mul(x, y[0]))
373 Иначе
374   Вызывает BOOST_JSON_FASTFLOAT_TRY(long_mul(x, y))
376 Возвращает true
```

<a id="sym-1678937"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 418 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 boost::json::detail::charconv::detail::fast_float::bigint::bigint()
```

Границы Ctags · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-1678938"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 419 · prototype

```
boost::json::detail::charconv::detail::fast_float::bigint::bigint(const bigint &)
```

Явное объявление · строки 419–419

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1678939"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 420 · prototype

```
bigint & boost::json::detail::charconv::detail::fast_float::bigint::operator =(const bigint &)
```

Явное объявление · строки 420–420

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1678940"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 421 · prototype

```
boost::json::detail::charconv::detail::fast_float::bigint::bigint(bigint &&)
```

Явное объявление · строки 421–421

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1678941"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 422 · prototype

```
bigint & boost::json::detail::charconv::detail::fast_float::bigint::operator =(bigint && other)
```

Явное объявление · строки 422–422

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1678942"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 424 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 boost::json::detail::charconv::detail::fast_float::bigint::bigint(uint64_t value)
```

Границы Ctags · строки 424–432

```
425 Ветка препроцессора — #ifdef BOOST_JSON_FASTFLOAT_64BIT_LIMB
426   Вызывает vec.push_unchecked(value)
427   Ветка препроцессора — #else
428     Вызывает vec.push_unchecked(uint32_t(value))
429     Вызывает vec.push_unchecked(uint32_t(value >> 32))
431 Вызывает vec.normalize()
```

<a id="sym-1678943"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::hi64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 436 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 uint64_t boost::json::detail::charconv::detail::fast_float::bigint::hi64(bool & truncated) const
```

AST · строки 436–460

```
437 Ветка препроцессора — #ifdef BOOST_JSON_FASTFLOAT_64BIT_LIMB
438   Если (vec.len() == 0)
439     Возвращает empty_hi64(truncated)
440   Иначе
440     Если (vec.len() == 1)
441       Возвращает uint64_hi64(vec.rindex(0), truncated)
442     Иначе
443       Объявляет — uint64_t result = uint64_hi64(vec.rindex(0), vec.rindex(1), truncated);
444       Обновляет truncated операцией |= с vec.nonzero(2)
445       Возвращает result
447   Ветка препроцессора — #else
448     Если (vec.len() == 0)
449       Возвращает empty_hi64(truncated)
450     Иначе
450       Если (vec.len() == 1)
451         Возвращает uint32_hi64(vec.rindex(0), truncated)
452       Иначе
452         Если (vec.len() == 2)
453           Возвращает uint32_hi64(vec.rindex(0), vec.rindex(1), truncated)
454         Иначе
455           Объявляет — uint64_t result = uint32_hi64(vec.rindex(0), vec.rindex(1), vec.rindex(2), truncated);
456           Обновляет truncated операцией |= с vec.nonzero(3)
457           Возвращает result
```

<a id="sym-1678944"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 468 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 int boost::json::detail::charconv::detail::fast_float::bigint::compare(const bigint & other) const
```

AST · строки 468–485

```
469 Если (vec.len() > other.vec.len())
470   Возвращает 1
471 Иначе
471   Если (vec.len() < other.vec.len())
472     Возвращает -1
473   Иначе
474     Цикл — for (size_t index = vec.len(); index > 0; index--)
475       Объявляет — limb xi = vec[index - 1];
476       Объявляет — limb yi = other.vec[index - 1];
477       Если (xi > yi)
478         Возвращает 1
479       Иначе
479         Если (xi < yi)
480           Возвращает -1
483     Возвращает 0
```

<a id="sym-1678945"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::shl_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 489 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::bigint::shl_bits(size_t n)
```

AST · строки 489–512

```
495 Вызывает BOOST_ASSERT(n != 0)
496 Вызывает BOOST_ASSERT(n < sizeof(limb) * 8)
498 Объявляет — size_t shl = n;
499 Объявляет — size_t shr = limb_bits - shl;
500 Объявляет — limb prev = 0;
501 Цикл — for (size_t index = 0; index < vec.len(); index++)
502   Объявляет — limb xi = vec[index];
503   Записывает в vec[index] значение (xi << shl) | (prev >> shr)
504   Записывает в prev значение xi
507 Объявляет — limb carry = prev >> shr;
508 Если (carry != 0)
509   Возвращает vec.try_push(carry)
511 Возвращает true
```

<a id="sym-1678946"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::shl_limbs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 515 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::bigint::shl_limbs(size_t n)
```

AST · строки 515–533

```
516 Вызывает BOOST_ASSERT(n != 0)
517 Если (n + vec.len() > vec.capacity())
518   Возвращает false
519 Иначе
519   Если (!vec.is_empty())
521     Объявляет — limb* dst = vec.data + n;
522     Объявляет — const limb* src = vec.data;
523     Вызывает std::copy_backward(src, src + vec.len(), dst + vec.len())
525     Объявляет — limb* first = vec.data;
526     Объявляет — limb* last = first + n;
527     Вызывает ::std::fill(first, last, 0)
528     Вызывает vec.set_len(n + vec.len())
529     Возвращает true
530   Иначе
531     Возвращает true
```

<a id="sym-1678947"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::shl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 536 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::bigint::shl(size_t n)
```

AST · строки 536–546

```
537 Объявляет — size_t rem = n % limb_bits;
538 Объявляет — size_t div = n / limb_bits;
539 Если (rem != 0)
540   Вызывает BOOST_JSON_FASTFLOAT_TRY(shl_bits(rem))
542 Если (div != 0)
543   Вызывает BOOST_JSON_FASTFLOAT_TRY(shl_limbs(div))
545 Возвращает true
```

<a id="sym-1678948"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::ctlz

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 549 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 int boost::json::detail::charconv::detail::fast_float::bigint::ctlz() const
```

AST · строки 549–561

```
550 Если (vec.is_empty())
551   Возвращает 0
552 Иначе
553   Ветка препроцессора — #ifdef BOOST_JSON_FASTFLOAT_64BIT_LIMB
554     Возвращает leading_zeroes(vec.rindex(0))
555     Ветка препроцессора — #else
557       Объявляет — uint64_t r0 = vec.rindex(0);
558       Возвращает leading_zeroes(r0 << 32)
```

<a id="sym-1678949"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::bit_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 564 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 int boost::json::detail::charconv::detail::fast_float::bigint::bit_length() const
```

AST · строки 564–567

```
565 Объявляет — int lz = ctlz();
566 Возвращает int(limb_bits * vec.len()) - lz
```

<a id="sym-1678950"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::mul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 569 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::bigint::mul(limb y)
```

Возвращает результат small_mul с аргументами vec, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–571

```
570 Возвращает small_mul(vec, y)
```

<a id="sym-1678951"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 573 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::bigint::add(limb y)
```

Возвращает результат small_add с аргументами vec, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–575

```
574 Возвращает small_add(vec, y)
```

<a id="sym-1678952"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 578 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::bigint::pow2(uint32_t exp)
```

Возвращает результат shl с аргументами exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–580

```
579 Возвращает shl(exp)
```

<a id="sym-1678953"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::pow5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 583 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::bigint::pow5(uint32_t exp)
```

AST · строки 583–612

```
585 Объявляет — constexpr size_t large_length = sizeof(large_power_of_5) / sizeof(limb);
586 Объявляет — limb_span large = limb_span(large_power_of_5, large_length);
587 Цикл с условием — while (exp >= large_step)
588   Вызывает BOOST_JSON_FASTFLOAT_TRY(large_mul(vec, large))
589   Обновляет exp операцией -= с large_step
591 Ветка препроцессора — #ifdef BOOST_JSON_FASTFLOAT_64BIT_LIMB
592   Объявляет — constexpr uint32_t small_step = 27;
593   Объявляет — constexpr limb max_native = 7450580596923828125UL;
594   Ветка препроцессора — #else
595     Объявляет — constexpr uint32_t small_step = 13;
596     Объявляет — constexpr limb max_native = 1220703125U;
598 Цикл с условием — while (exp >= small_step)
599   Вызывает BOOST_JSON_FASTFLOAT_TRY(small_mul(vec, max_native))
600   Обновляет exp операцией -= с small_step
602 Если (exp != 0)
606   Вызывает BOOST_JSON_FASTFLOAT_TRY( small_mul(vec, limb(((void)small_power_of_5[0], small_power_of_5[exp]))) )
611 Возвращает true
```

<a id="sym-1678954"></a>

## boost::json::detail::charconv::detail::fast_float::bigint::pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/bigint.hpp, строка 615 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::bigint::pow10(uint32_t exp)
```

AST · строки 615–618

```
616 Вызывает BOOST_JSON_FASTFLOAT_TRY(pow5(exp))
617 Возвращает pow2(exp)
```

<a id="sym-1678955"></a>

## boost::json::detail::charconv::detail::fast_float::compute_product_approximation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/decimal_to_binary.hpp, строка 28 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 value128 boost::json::detail::charconv::detail::fast_float::compute_product_approximation(int64_t q,uint64_t w)
```

AST · строки 28–47

```
29 Объявляет — const int index = 2 * int(q - powers::smallest_power_of_five);
33 Объявляет — value128 firstproduct = full_multiplication(w, powers::power_of_five_128[index]);
34 Операция — static_assert((bit_precision >= 0) && (bit_precision <= 64), " precision should  be in (0,64]");
35 Объявляет — constexpr uint64_t precision_mask = (bit_precision < 64) ? (uint64_t(0xFFFFFFFFFFFFFFFF) >> bit_precision) : uint64_t(0xFFFFFFFFFFFFFFFF);
38 Если ((firstproduct.high & precision_mask) == precision_mask)
40   Объявляет — value128 secondproduct = full_multiplication(w, powers::power_of_five_128[index + 1]);
41   Обновляет firstproduct.low операцией += с secondproduct.high
42   Если (secondproduct.high > firstproduct.low)
43     Операция — firstproduct.high++
46 Возвращает firstproduct
```

<a id="sym-1678956"></a>

## boost::json::detail::charconv::detail::fast_float::detail::power

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/decimal_to_binary.hpp, строка 65 · function

```
BOOST_FORCEINLINE int32_t boost::json::detail::charconv::detail::fast_float::detail::power(int32_t q)
```

AST · строки 65–67

```
66 Возвращает (((152170 + 65536) * q) >> 16) + 63
```

<a id="sym-1678957"></a>

## boost::json::detail::charconv::detail::fast_float::compute_error_scaled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/decimal_to_binary.hpp, строка 74 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE adjusted_mantissa boost::json::detail::charconv::detail::fast_float::compute_error_scaled(int64_t q,uint64_t w,int lz)
```

AST · строки 74–81

```
75 Объявляет — int hilz = int(w >> 63) ^ 1;
76 Объявляет — adjusted_mantissa answer;
77 Записывает в answer.mantissa значение w << hilz
78 Объявляет — int bias = binary::mantissa_explicit_bits() - binary::minimum_exponent();
79 Записывает в answer.power2 значение int32_t(detail::power(int32_t(q)) + bias - hilz - lz - 62 + invalid_am_bias)
80 Возвращает answer
```

<a id="sym-1678958"></a>

## boost::json::detail::charconv::detail::fast_float::compute_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/decimal_to_binary.hpp, строка 87 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::json::detail::charconv::detail::fast_float::compute_error(int64_t q,uint64_t w)
```

AST · строки 87–92

```
88 Объявляет — int lz = leading_zeroes(w);
89 Обновляет w операцией <<= с lz
90 Объявляет — value128 product = compute_product_approximation<binary::mantissa_explicit_bits() + 3>(q, w);
91 Возвращает compute_error_scaled<binary>(q, product.high, lz)
```

<a id="sym-1678959"></a>

## boost::json::detail::charconv::detail::fast_float::compute_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/decimal_to_binary.hpp, строка 101 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::json::detail::charconv::detail::fast_float::compute_float(int64_t q,uint64_t w)
```

AST · строки 101–192

```
102 Объявляет — adjusted_mantissa answer;
103 Если ((w == 0) || (q < binary::smallest_power_of_ten()))
104   Записывает в answer.power2 значение 0
105   Записывает в answer.mantissa значение 0
107   Возвращает answer
109 Если (q > binary::largest_power_of_ten())
111   Записывает в answer.power2 значение binary::infinite_power()
112   Записывает в answer.mantissa значение 0
113   Возвращает answer
118 Объявляет — int lz = leading_zeroes(w);
119 Обновляет w операцией <<= с lz
126 Объявляет — value128 product = compute_product_approximation<binary::mantissa_explicit_bits() + 3>(q, w);
136 Объявляет — int upperbit = int(product.high >> 63);
138 Записывает в answer.mantissa значение product.high >> (upperbit + 64 - binary::mantissa_explicit_bits() - 3)
140 Записывает в answer.power2 значение int32_t(detail::power(int32_t(q)) + upperbit - lz - binary::minimum_exponent())
141 Если (answer.power2 <= 0)
143   Если (-answer.power2 + 1 >= 64)
144     Записывает в answer.power2 значение 0
145     Записывает в answer.mantissa значение 0
147     Возвращает answer
150   Обновляет answer.mantissa операцией >>= с -answer.power2 + 1
153   Обновляет answer.mantissa операцией += с (answer.mantissa & 1)
154   Обновляет answer.mantissa операцией >>= с 1
162   Записывает в answer.power2 значение (answer.mantissa < (uint64_t(1) << binary::mantissa_explicit_bits())) ? 0 : 1
163   Возвращает answer
169 Если ((product.low <= 1) && (q >= binary::min_exponent_round_to_even()) && (q <= binary::max_exponent_round_to_even()) && ((answer.mantissa & 3) == 1) )
174   Если ((answer.mantissa << (upperbit + 64 - binary::mantissa_explicit_bits() - 3)) == product.high)
175     Обновляет answer.mantissa операцией &= с ~uint64_t(1)
179 Обновляет answer.mantissa операцией += с (answer.mantissa & 1)
180 Обновляет answer.mantissa операцией >>= с 1
181 Если (answer.mantissa >= (uint64_t(2) << binary::mantissa_explicit_bits()))
182   Записывает в answer.mantissa значение (uint64_t(1) << binary::mantissa_explicit_bits())
183   Операция — answer.power2++
186 Обновляет answer.mantissa операцией &= с ~(uint64_t(1) << binary::mantissa_explicit_bits())
187 Если (answer.power2 >= binary::infinite_power())
188   Записывает в answer.power2 значение binary::infinite_power()
189   Записывает в answer.mantissa значение 0
191 Возвращает answer
```

<a id="sym-1678960"></a>

## boost::json::detail::charconv::detail::fast_float::scientific_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 34 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE int32_t boost::json::detail::charconv::detail::fast_float::scientific_exponent(parsed_number_string_t<UC> & num)
```

AST · строки 34–50

```
35 Объявляет — uint64_t mantissa = num.mantissa;
36 Объявляет — int32_t exponent = int32_t(num.exponent);
37 Цикл с условием — while (mantissa >= 10000)
38   Обновляет mantissa операцией /= с 10000
39   Обновляет exponent операцией += с 4
41 Цикл с условием — while (mantissa >= 100)
42   Обновляет mantissa операцией /= с 100
43   Обновляет exponent операцией += с 2
45 Цикл с условием — while (mantissa >= 10)
46   Обновляет mantissa операцией /= с 10
47   Обновляет exponent операцией += с 1
49 Возвращает exponent
```

<a id="sym-1678961"></a>

## boost::json::detail::charconv::detail::fast_float::to_extended

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 55 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::json::detail::charconv::detail::fast_float::to_extended(T value)
```

AST · строки 55–81

```
56 Операция — using equiv_uint = typename binary_format<T>::equiv_uint;
57 Объявляет — constexpr equiv_uint exponent_mask = binary_format<T>::exponent_mask();
58 Объявляет — constexpr equiv_uint mantissa_mask = binary_format<T>::mantissa_mask();
59 Объявляет — constexpr equiv_uint hidden_bit_mask = binary_format<T>::hidden_bit_mask();
61 Объявляет — adjusted_mantissa am;
62 Объявляет — int32_t bias = binary_format<T>::mantissa_explicit_bits() - binary_format<T>::minimum_exponent();
63 Объявляет — equiv_uint bits;
64 Ветка препроцессора — #ifdef BOOST_JSON_HAS_BIT_CAST
65   Записывает в bits значение std::bit_cast<equiv_uint>(value)
66   Ветка препроцессора — #else
67     Вызывает ::memcpy(&bits, &value, sizeof(T))
69 Если ((bits & exponent_mask) == 0)
71   Записывает в am.power2 значение 1 - bias
72   Записывает в am.mantissa значение bits & mantissa_mask
73 Иначе
75   Записывает в am.power2 значение int32_t((bits & exponent_mask) >> binary_format<T>::mantissa_explicit_bits())
76   Обновляет am.power2 операцией -= с bias
77   Записывает в am.mantissa значение (bits & mantissa_mask) | hidden_bit_mask
80 Возвращает am
```

<a id="sym-1678962"></a>

## boost::json::detail::charconv::detail::fast_float::to_extended_halfway

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 88 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::json::detail::charconv::detail::fast_float::to_extended_halfway(T value)
```

AST · строки 88–94

```
89 Объявляет — adjusted_mantissa am = to_extended(value);
90 Обновляет am.mantissa операцией <<= с 1
91 Обновляет am.mantissa операцией += с 1
92 Обновляет am.power2 операцией -= с 1
93 Возвращает am
```

<a id="sym-1678963"></a>

## boost::json::detail::charconv::detail::fast_float::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 99 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE void boost::json::detail::charconv::detail::fast_float::round(adjusted_mantissa & am,callback cb)
```

AST · строки 99–125

```
100 Объявляет — int32_t mantissa_shift = 64 - binary_format<T>::mantissa_explicit_bits() - 1;
101 Если (-am.power2 >= mantissa_shift)
103   Объявляет — int32_t shift = -am.power2 + 1;
104   Вызывает cb(am, std::min<int32_t>(shift, 64))
106   Записывает в am.power2 значение (am.mantissa < (uint64_t(1) << binary_format<T>::mantissa_explicit_bits())) ? 0 : 1
107   Завершает вызов без значения
111 Вызывает cb(am, mantissa_shift)
114 Если (am.mantissa >= (uint64_t(2) << binary_format<T>::mantissa_explicit_bits()))
115   Записывает в am.mantissa значение (uint64_t(1) << binary_format<T>::mantissa_explicit_bits())
116   Операция — am.power2++
120 Обновляет am.mantissa операцией &= с ~(uint64_t(1) << binary_format<T>::mantissa_explicit_bits())
121 Если (am.power2 >= binary_format<T>::infinite_power())
122   Записывает в am.power2 значение binary_format<T>::infinite_power()
123   Записывает в am.mantissa значение 0
```

<a id="sym-1678964"></a>

## boost::json::detail::charconv::detail::fast_float::round_nearest_tie_even

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 129 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE void boost::json::detail::charconv::detail::fast_float::round_nearest_tie_even(adjusted_mantissa & am,int32_t shift,callback cb)
```

AST · строки 129–152

```
130 Объявляет — const uint64_t mask = (shift == 64) ? UINT64_MAX : (uint64_t(1) << shift) - 1;
134 Объявляет — const uint64_t halfway = (shift == 0) ? 0 : uint64_t(1) << (shift - 1);
138 Объявляет — uint64_t truncated_bits = am.mantissa & mask;
139 Объявляет — bool is_above = truncated_bits > halfway;
140 Объявляет — bool is_halfway = truncated_bits == halfway;
143 Если (shift == 64)
144   Записывает в am.mantissa значение 0
145 Иначе
146   Обновляет am.mantissa операцией >>= с shift
148 Обновляет am.power2 операцией += с shift
150 Объявляет — bool is_odd = (am.mantissa & 1) == 1;
151 Обновляет am.mantissa операцией += с uint64_t(cb(is_odd, is_halfway, is_above))
```

<a id="sym-1678965"></a>

## boost::json::detail::charconv::detail::fast_float::round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 155 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE void boost::json::detail::charconv::detail::fast_float::round_down(adjusted_mantissa & am,int32_t shift)
```

AST · строки 155–162

```
156 Если (shift == 64)
157   Записывает в am.mantissa значение 0
158 Иначе
159   Обновляет am.mantissa операцией >>= с shift
161 Обновляет am.power2 операцией += с shift
```

<a id="sym-1678966"></a>

## boost::json::detail::charconv::detail::fast_float::skip_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 165 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::skip_zeros(UC const * & first,UC const * last)
```

AST · строки 165–180

```
166 Объявляет — uint64_t val;
167 Цикл с условием — while (!cpp20_and_in_constexpr() && std::distance(first, last) >= int_cmp_len<UC>())
168   Вызывает ::memcpy(&val, first, sizeof(uint64_t))
169   Если (val != int_cmp_zeros<UC>())
170     Выходит из ближайшего цикла или switch — break;
172   Обновляет first операцией += с int_cmp_len<UC>()
174 Цикл с условием — while (first != last)
175   Если (*first != UC('0'))
176     Выходит из ближайшего цикла или switch — break;
178   Операция — first++
```

<a id="sym-1678967"></a>

## boost::json::detail::charconv::detail::fast_float::is_truncated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 186 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::is_truncated(UC const * first,UC const * last)
```

AST · строки 186–203

```
188 Объявляет — uint64_t val;
189 Цикл с условием — while (!cpp20_and_in_constexpr() && std::distance(first, last) >= int_cmp_len<UC>())
190   Вызывает ::memcpy(&val, first, sizeof(uint64_t))
191   Если (val != int_cmp_zeros<UC>())
192     Возвращает true
194   Обновляет first операцией += с int_cmp_len<UC>()
196 Цикл с условием — while (first != last)
197   Если (*first != UC('0'))
198     Возвращает true
200   Операция — ++first
202 Возвращает false
```

<a id="sym-1678968"></a>

## boost::json::detail::charconv::detail::fast_float::is_truncated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 206 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 bool boost::json::detail::charconv::detail::fast_float::is_truncated(span<const UC> s)
```

AST · строки 206–208

```
207 Возвращает is_truncated(s.ptr, s.ptr + s.len())
```

<a id="sym-1678969"></a>

## boost::json::detail::charconv::detail::fast_float::parse_eight_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 211 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::parse_eight_digits(const char16_t * &,limb &,size_t &,size_t &)
```

AST · строки 211–213

```
211 Пустое тело функции.
```

<a id="sym-1678970"></a>

## boost::json::detail::charconv::detail::fast_float::parse_eight_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 216 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::parse_eight_digits(const char32_t * &,limb &,size_t &,size_t &)
```

AST · строки 216–218

```
216 Пустое тело функции.
```

<a id="sym-1678971"></a>

## boost::json::detail::charconv::detail::fast_float::parse_eight_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 221 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::parse_eight_digits(const char * & p,limb & value,size_t & counter,size_t & count)
```

AST · строки 221–226

```
222 Записывает в value значение value * 100000000 + parse_eight_digits_unrolled(p)
223 Обновляет p операцией += с 8
224 Обновляет counter операцией += с 8
225 Обновляет count операцией += с 8
```

<a id="sym-1678972"></a>

## boost::json::detail::charconv::detail::fast_float::parse_one_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 230 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE void boost::json::detail::charconv::detail::fast_float::parse_one_digit(UC const * & p,limb & value,size_t & counter,size_t & count)
```

AST · строки 230–235

```
231 Записывает в value значение value * 10 + limb(*p - UC('0'))
232 Операция — p++
233 Операция — counter++
234 Операция — count++
```

<a id="sym-1678973"></a>

## boost::json::detail::charconv::detail::fast_float::add_native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 238 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::add_native(bigint & big,limb power,limb value)
```

AST · строки 238–241

```
239 Вызывает big.mul(power)
240 Вызывает big.add(value)
```

<a id="sym-1678974"></a>

## boost::json::detail::charconv::detail::fast_float::round_up_bigint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 244 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::round_up_bigint(bigint & big,size_t & count)
```

AST · строки 244–249

```
247 Вызывает add_native(big, 10, 1)
248 Операция — count++
```

<a id="sym-1678975"></a>

## boost::json::detail::charconv::detail::fast_float::parse_mantissa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 254 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 void boost::json::detail::charconv::detail::fast_float::parse_mantissa(bigint & result,parsed_number_string_t<UC> & num,size_t max_digits,size_t & digits)
```

AST · строки 254–335

```
258 Объявляет — size_t counter = 0;
259 Записывает в digits значение 0
260 Объявляет — limb value = 0;
261 Ветка препроцессора — #ifdef BOOST_JSON_FASTFLOAT_64BIT_LIMB
262   Объявляет — constexpr size_t step = 19;
263   Ветка препроцессора — #else
264     Объявляет — constexpr size_t step = 9;
268 Объявляет — UC const * p = num.integer.ptr;
269 Объявляет — UC const * pend = p + num.integer.len();
270 Вызывает skip_zeros(p, pend)
272 Цикл с условием — while (p != pend)
273   Если (std::is_same<UC,char>::value)
274     Цикл с условием — while ((std::distance(p, pend) >= 8) && (step - counter >= 8) && (max_digits - digits >= 8))
275       Вызывает parse_eight_digits(p, value, counter, digits)
278   Цикл с условием — while (counter < step && p != pend && digits < max_digits)
279     Вызывает parse_one_digit(p, value, counter, digits)
281   Если (digits == max_digits)
283     Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
284     Объявляет — bool truncated = is_truncated(p, pend);
285     Если (num.fraction.ptr != nullptr)
286       Обновляет truncated операцией |= с is_truncated(num.fraction)
288     Если (truncated)
289       Вызывает round_up_bigint(result, digits)
291     Завершает вызов без значения
292   Иначе
293     Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
294     Записывает в counter значение 0
295     Записывает в value значение 0
300 Если (num.fraction.ptr != nullptr)
301   Записывает в p значение num.fraction.ptr
302   Записывает в pend значение p + num.fraction.len()
303   Если (digits == 0)
304     Вызывает skip_zeros(p, pend)
307   Цикл с условием — while (p != pend)
308     Если (std::is_same<UC,char>::value)
309       Цикл с условием — while ((std::distance(p, pend) >= 8) && (step - counter >= 8) && (max_digits - digits >= 8))
310         Вызывает parse_eight_digits(p, value, counter, digits)
313     Цикл с условием — while (counter < step && p != pend && digits < max_digits)
314       Вызывает parse_one_digit(p, value, counter, digits)
316     Если (digits == max_digits)
318       Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
319       Объявляет — bool truncated = is_truncated(p, pend);
320       Если (truncated)
321         Вызывает round_up_bigint(result, digits)
323       Завершает вызов без значения
324     Иначе
325       Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
326       Записывает в counter значение 0
327       Записывает в value значение 0
332 Если (counter != 0)
333   Вызывает add_native(result, limb(powers_of_ten_uint64[counter]), value)
```

<a id="sym-1678976"></a>

## boost::json::detail::charconv::detail::fast_float::positive_digit_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 339 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::json::detail::charconv::detail::fast_float::positive_digit_comp(bigint & bigmant,int32_t exponent)
```

AST · строки 339–354

```
340 Вызывает bigmant.pow10(uint32_t(exponent))
341 Объявляет — adjusted_mantissa answer;
342 Объявляет — bool truncated;
343 Записывает в answer.mantissa значение bigmant.hi64(truncated)
344 Объявляет — int bias = binary_format<T>::mantissa_explicit_bits() - binary_format<T>::minimum_exponent();
345 Записывает в answer.power2 значение bigmant.bit_length() - 64 + bias
347 Вызывает round<T>(answer, [truncated](adjusted_mantissa& a, int32_t shift) { round_nearest_tie_even(a, shift, [truncated](bool is_odd, bool is_halfway, bool is_above) -> bool { return is_above || (is_halfway && truncated) || (is_odd && is_halfway); }); })
353 Возвращает answer
```

<a id="sym-1678977"></a>

## boost::json::detail::charconv::detail::fast_float::positive_digit_comp::__anonbe4e5e2d0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 347 · function

```
boost::json::detail::charconv::detail::fast_float::positive_digit_comp::__anonbe4e5e2d0102(adjusted_mantissa& a, int32_t shift)
```

Лямбда AST · строки 347–351

```
347 Захват лямбды — [truncated]
348 Вызывает round_nearest_tie_even(a, shift, [truncated](bool is_odd, bool is_halfway, bool is_above) -> bool { return is_above || (is_halfway && truncated) || (is_odd && is_halfway); })
```

<a id="sym-1678978"></a>

## boost::json::detail::charconv::detail::fast_float::positive_digit_comp::__anonbe4e5e2d0102::__anonbe4e5e2d0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 348 · function

```
bool boost::json::detail::charconv::detail::fast_float::positive_digit_comp::__anonbe4e5e2d0102::__anonbe4e5e2d0202(bool is_odd, bool is_halfway, bool is_above)
```

Лямбда AST · строки 348–350

```
348 Захват лямбды — [truncated]
349 Возвращает is_above || (is_halfway && truncated) || (is_odd && is_halfway)
```

<a id="sym-1678979"></a>

## boost::json::detail::charconv::detail::fast_float::negative_digit_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 363 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::json::detail::charconv::detail::fast_float::negative_digit_comp(bigint & bigmant,adjusted_mantissa am,int32_t exponent)
```

AST · строки 363–405

```
364 Объявляет — bigint& real_digits = bigmant;
365 Объявляет — int32_t real_exp = exponent;
368 Объявляет — adjusted_mantissa am_b = am;
370 Вызывает round<T>(am_b, [](adjusted_mantissa&a, int32_t shift) { round_down(a, shift); })
371 Объявляет — T b;
372 Вызывает to_float(false, am_b, b)
373 Объявляет — adjusted_mantissa theor = to_extended_halfway(b);
374 Объявляет — bigint theor_digits(theor.mantissa);
375 Объявляет — int32_t theor_exp = theor.power2;
378 Объявляет — int32_t pow2_exp = theor_exp - real_exp;
379 Объявляет — uint32_t pow5_exp = uint32_t(-real_exp);
380 Если (pow5_exp != 0)
381   Вызывает theor_digits.pow5(pow5_exp)
383 Если (pow2_exp > 0)
384   Вызывает theor_digits.pow2(uint32_t(pow2_exp))
385 Иначе
385   Если (pow2_exp < 0)
386     Вызывает real_digits.pow2(uint32_t(-pow2_exp))
390 Объявляет — int ord = real_digits.compare(theor_digits);
391 Объявляет — adjusted_mantissa answer = am;
392 Вызывает round<T>(answer, [ord](adjusted_mantissa& a, int32_t shift) { round_nearest_tie_even(a, shift, [ord](bool is_odd, bool, bool) -> bool { if (ord > 0) { return true; } else if (ord < 0) { return false; } else { return is_odd; } }); })
404 Возвращает answer
```

<a id="sym-1678980"></a>

## boost::json::detail::charconv::detail::fast_float::negative_digit_comp::__anonbe4e5e2d0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 370 · function

```
boost::json::detail::charconv::detail::fast_float::negative_digit_comp::__anonbe4e5e2d0302(adjusted_mantissa&a, int32_t shift)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — []
370 Вызывает round_down(a, shift)
```

<a id="sym-1678981"></a>

## boost::json::detail::charconv::detail::fast_float::negative_digit_comp::__anonbe4e5e2d0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 392 · function

```
boost::json::detail::charconv::detail::fast_float::negative_digit_comp::__anonbe4e5e2d0402(adjusted_mantissa& a, int32_t shift)
```

Лямбда AST · строки 392–402

```
392 Захват лямбды — [ord]
393 Вызывает round_nearest_tie_even(a, shift, [ord](bool is_odd, bool, bool) -> bool { if (ord > 0) { return true; } else if (ord < 0) { return false; } else { return is_odd; } })
```

<a id="sym-1678982"></a>

## boost::json::detail::charconv::detail::fast_float::negative_digit_comp::__anonbe4e5e2d0402::__anonbe4e5e2d0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 393 · function

```
bool boost::json::detail::charconv::detail::fast_float::negative_digit_comp::__anonbe4e5e2d0402::__anonbe4e5e2d0502(bool is_odd, bool, bool)
```

Лямбда AST · строки 393–401

```
393 Захват лямбды — [ord]
394 Если (ord > 0)
395   Возвращает true
396 Иначе
396   Если (ord < 0)
397     Возвращает false
398   Иначе
399     Возвращает is_odd
```

<a id="sym-1678983"></a>

## boost::json::detail::charconv::detail::fast_float::digit_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/digit_comparison.hpp, строка 422 · function

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 adjusted_mantissa boost::json::detail::charconv::detail::fast_float::digit_comp(parsed_number_string_t<UC> & num,adjusted_mantissa am)
```

AST · строки 422–438

```
424 Обновляет am.power2 операцией -= с invalid_am_bias
426 Объявляет — int32_t sci_exp = scientific_exponent(num);
427 Объявляет — size_t max_digits = binary_format<T>::max_digits();
428 Объявляет — size_t digits = 0;
429 Объявляет — bigint bigmant;
430 Вызывает parse_mantissa(bigmant, num, max_digits, digits)
432 Объявляет — int32_t exponent = sci_exp + 1 - int32_t(digits);
433 Если (exponent >= 0)
434   Возвращает positive_digit_comp<T>(bigmant, exponent)
435 Иначе
436   Возвращает negative_digit_comp<T>(bigmant, am, exponent)
```

<a id="sym-1678984"></a>

## boost::json::detail::charconv::detail::fast_float::from_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/fast_float.hpp, строка 35 · prototype

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 from_chars_result_t<UC> boost::json::detail::charconv::detail::fast_float::from_chars(UC const * first,UC const * last,T & value,chars_format fmt=chars_format::general)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679070)

<a id="sym-1678985"></a>

## boost::json::detail::charconv::detail::fast_float::from_chars_advanced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/fast_float.hpp, строка 43 · prototype

```
BOOST_JSON_FASTFLOAT_CONSTEXPR20 from_chars_result_t<UC> boost::json::detail::charconv::detail::fast_float::from_chars_advanced(UC const * first,UC const * last,T & value,parse_options_t<UC> options)
```

[Разбор связанной реализации](symbols-1680.md#sym-1679071)

<a id="sym-1678986"></a>

## boost::json::detail::charconv::detail::fast_float::parse_options_t::parse_options_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 27 · function

```
boost::json::detail::charconv::detail::fast_float::parse_options_t::parse_options_t(chars_format fmt=chars_format::general,UC dot=UC ('.'))
```

AST · строки 27–29

```
29 Инициализирует — : format(fmt), decimal_point(dot)
29 Пустое тело функции.
```

<a id="sym-1678987"></a>

## boost::json::detail::charconv::detail::fast_float::cpp20_and_in_constexpr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 82 · function

```
BOOST_FORCEINLINE bool boost::json::detail::charconv::detail::fast_float::cpp20_and_in_constexpr()
```

AST · строки 82–88

```
83 Ветка препроцессора — #ifdef BOOST_JSON_HAS_IS_CONSTANT_EVALUATED
84   Возвращает std::is_constant_evaluated()
85   Ветка препроцессора — #else
86     Возвращает false
```

<a id="sym-1678988"></a>

## boost::json::detail::charconv::detail::fast_float::fastfloat_strncasecmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 93 · function

```
BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE bool boost::json::detail::charconv::detail::fast_float::fastfloat_strncasecmp(UC const * input1,UC const * input2,size_t length)
```

AST · строки 93–99

```
94 Объявляет — char running_diff{0};
95 Цикл — for (size_t i = 0; i < length; ++i)
96   Обновляет running_diff операцией |= с (char(input1[i]) ^ char(input2[i]))
98 Возвращает (running_diff == 0) || (running_diff == 32)
```

<a id="sym-1678989"></a>

## boost::json::detail::charconv::detail::fast_float::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 110 · function

```
boost::json::detail::charconv::detail::fast_float::span::span(const T * _ptr,size_t _length)
```

AST · строки 110–110

```
110 Инициализирует — : ptr(_ptr), length(_length)
110 Пустое тело функции.
```

<a id="sym-1678990"></a>

## boost::json::detail::charconv::detail::fast_float::span::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 111 · function

```
boost::json::detail::charconv::detail::fast_float::span::span()
```

AST · строки 111–111

```
111 Инициализирует — : ptr(nullptr), length(0)
111 Пустое тело функции.
```

<a id="sym-1678991"></a>

## boost::json::detail::charconv::detail::fast_float::span::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 113 · function

```
size_t boost::json::detail::charconv::detail::fast_float::span::len() const
```

AST · строки 113–115

```
114 Возвращает length
```

<a id="sym-1678992"></a>

## boost::json::detail::charconv::detail::fast_float::span::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 117 · function

```
BOOST_JSON_CXX14_CONSTEXPR const T & boost::json::detail::charconv::detail::fast_float::span::operator [](size_t index) const
```

Границы Ctags · строки 117–120

```
118 Вызывает BOOST_ASSERT(index < length)
119 Возвращает ptr[index]
```

<a id="sym-1678993"></a>

## boost::json::detail::charconv::detail::fast_float::value128::value128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 126 · function

```
boost::json::detail::charconv::detail::fast_float::value128::value128(uint64_t _low,uint64_t _high)
```

AST · строки 126–126

```
126 Инициализирует — : low(_low), high(_high)
126 Пустое тело функции.
```

<a id="sym-1678994"></a>

## boost::json::detail::charconv::detail::fast_float::value128::value128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 127 · function

```
boost::json::detail::charconv::detail::fast_float::value128::value128()
```

AST · строки 127–127

```
127 Инициализирует — : low(0), high(0)
127 Пустое тело функции.
```

<a id="sym-1678995"></a>

## boost::json::detail::charconv::detail::fast_float::leading_zeroes_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 132 · function

```
BOOST_FORCEINLINE int boost::json::detail::charconv::detail::fast_float::leading_zeroes_generic(uint64_t input_num,int last_bit=0)
```

AST с фрагментами · строки 132–142

```
133 Возвращает ( ((input_num & uint64_t(0xffffffff00000000)) && (input_num >>= 32, last_bit |= 32)), ((input_num & uint64_t( 0xffff0000)) && (input_num >>= 16, last_bit |= 16)), ((input_num & uint64_t( 0xff00)) && (input_num >>= 8, last_bit |= 8)), ((input_num & uint64_t( 0xf0)) && (input_num >>= 4, last_bit |= 4)), ((input_num & uint64_t( 0xc)) && (input_num >>= 2, last_bit |= 2)), ((input_num & uint64_t( 0x2)) && (input_num >>= 1, last_bit |= 1)), 63 - last_bit )
```

<a id="sym-1678996"></a>

## boost::json::detail::charconv::detail::fast_float::leading_zeroes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 146 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 int boost::json::detail::charconv::detail::fast_float::leading_zeroes(uint64_t input_num)
```

AST · строки 146–164

```
147 Вызывает assert(input_num > 0)
148 Если (cpp20_and_in_constexpr())
149   Возвращает leading_zeroes_generic(input_num)
151 Ветка препроцессора — #ifdef BOOST_JSON_FASTFLOAT_VISUAL_STUDIO
152   Ветка препроцессора — #if defined(_M_X64) || defined(_M_ARM64)
153     Объявляет — unsigned long leading_zero = 0;
156     Вызывает _BitScanReverse64(&leading_zero, input_num)
157     Возвращает (int)(63 - leading_zero)
158     Ветка препроцессора — #else
159       Возвращает leading_zeroes_generic(input_num)
161   Ветка препроцессора — #else
162     Возвращает __builtin_clzll(input_num)
```

<a id="sym-1678997"></a>

## boost::json::detail::charconv::detail::fast_float::emulu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 167 · function

```
BOOST_FORCEINLINE uint64_t boost::json::detail::charconv::detail::fast_float::emulu(uint32_t x,uint32_t y)
```

AST · строки 167–169

```
168 Возвращает x * (uint64_t)y
```

<a id="sym-1678998"></a>

## boost::json::detail::charconv::detail::fast_float::umul128_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 172 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE uint64_t boost::json::detail::charconv::detail::fast_float::umul128_generic(uint64_t ab,uint64_t cd,uint64_t * hi)
```

AST · строки 172–181

```
173 Объявляет — uint64_t ad = emulu((uint32_t)(ab >> 32), (uint32_t)cd);
174 Объявляет — uint64_t bd = emulu((uint32_t)ab, (uint32_t)cd);
175 Объявляет — uint64_t adbc = ad + emulu((uint32_t)ab, (uint32_t)(cd >> 32));
176 Объявляет — uint64_t adbc_carry = !!(adbc < ad);
177 Объявляет — uint64_t lo = bd + (adbc << 32);
178 Записывает в *hi значение emulu((uint32_t)(ab >> 32), (uint32_t)(cd >> 32)) + (adbc >> 32) + (adbc_carry << 32) + !!(lo < bd)
180 Возвращает lo
```

<a id="sym-1678999"></a>

## boost::json::detail::charconv::detail::fast_float::_umul128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 188 · function

```
BOOST_FORCEINLINE BOOST_JSON_CXX14_CONSTEXPR_NO_INLINE uint64_t boost::json::detail::charconv::detail::fast_float::_umul128(uint64_t ab,uint64_t cd,uint64_t * hi)
```

Возвращает результат umul128_generic с аргументами ab, cd, hi. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает umul128_generic(ab, cd, hi)
```

<a id="sym-1679000"></a>

## boost::json::detail::charconv::detail::fast_float::full_multiplication

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/json/detail/charconv/detail/fast_float/float_common.hpp, строка 198 · function

```
BOOST_FORCEINLINE BOOST_JSON_FASTFLOAT_CONSTEXPR20 value128 boost::json::detail::charconv::detail::fast_float::full_multiplication(uint64_t a,uint64_t b)
```

AST · строки 198–223

```
199 Если (cpp20_and_in_constexpr())
200   Объявляет — value128 answer;
201   Записывает в answer.low значение umul128_generic(a, b, &answer.high)
202   Возвращает answer
204 Объявляет — value128 answer;
205 Ветка препроцессора — #if defined(_M_ARM64) && !defined(__MINGW32__)
208   Записывает в answer.high значение __umulh(a, b)
209   Записывает в answer.low значение a * b
210   Ветка препроцессора — #elif defined(BOOST_JSON_FASTFLOAT_32BIT) || \
212     Объявляет — unsigned long long high;
213     Записывает в answer.low значение _umul128(a, b, &high)
214     Записывает в answer.high значение static_cast<uint64_t>(high)
215     Ветка препроцессора — #elif defined(BOOST_JSON_FASTFLOAT_64BIT)
216       Объявляет — __uint128_t r = ((__uint128_t)a) * b;
217       Записывает в answer.low значение uint64_t(r)
218       Записывает в answer.high значение uint64_t(r >> 64)
219       Ветка препроцессора — #else
220         Записывает в answer.low значение umul128_generic(a, b, &answer.high)
222 Возвращает answer
```

