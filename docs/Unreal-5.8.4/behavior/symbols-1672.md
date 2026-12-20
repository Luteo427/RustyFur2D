# Записи 1671001–1672000

[По модулям](README.md) · [Предыдущий том](symbols-1671.md) · [Следующий том](symbols-1673.md)

<a id="sym-1671001"></a>

## boost::interprocess::message_queue_t::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 1113 · function

```
bool boost::interprocess::message_queue_t::remove(const wchar_t * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1113–1114

```
1114 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1671002"></a>

## boost::interprocess::basic_managed_external_buffer::basic_managed_external_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_external_buffer.hpp, строка 63 · function

```
boost::interprocess::basic_managed_external_buffer::basic_managed_external_buffer()
```

Границы Ctags · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-1671003"></a>

## boost::interprocess::basic_managed_external_buffer::basic_managed_external_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_external_buffer.hpp, строка 70 · function

```
boost::interprocess::basic_managed_external_buffer::basic_managed_external_buffer(create_only_t,void * addr,size_type size)
```

AST · строки 70–78

```
74 Вызывает BOOST_ASSERT((0 == (((std::size_t)addr) & (AllocationAlgorithm::Alignment - size_type(1u)))))
75 Если (!base_t::create_impl(addr, size))
76   Выбрасывает исключение — throw interprocess_exception("Could not initialize buffer in basic_managed_external_buffer constructor");
```

<a id="sym-1671004"></a>

## boost::interprocess::basic_managed_external_buffer::basic_managed_external_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_external_buffer.hpp, строка 84 · function

```
boost::interprocess::basic_managed_external_buffer::basic_managed_external_buffer(open_only_t,void * addr,size_type size)
```

AST · строки 84–92

```
88 Вызывает BOOST_ASSERT((0 == (((std::size_t)addr) & (AllocationAlgorithm::Alignment - size_type(1u)))))
89 Если (!base_t::open_impl(addr, size))
90   Выбрасывает исключение — throw interprocess_exception("Could not initialize buffer in basic_managed_external_buffer constructor");
```

<a id="sym-1671005"></a>

## boost::interprocess::basic_managed_external_buffer::basic_managed_external_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_external_buffer.hpp, строка 95 · function

```
boost::interprocess::basic_managed_external_buffer::basic_managed_external_buffer(BOOST_RV_REF (basic_managed_external_buffer)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 95–98

```
97 Вызывает this->swap(moved)
```

<a id="sym-1671006"></a>

## boost::interprocess::basic_managed_external_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_external_buffer.hpp, строка 101 · function

```
basic_managed_external_buffer & boost::interprocess::basic_managed_external_buffer::operator =(BOOST_RV_REF (basic_managed_external_buffer)moved)
```

Границы Ctags · строки 101–106

```
103 Объявляет — basic_managed_external_buffer tmp(boost::move(moved));
104 Вызывает this->swap(tmp)
105 Возвращает *this
```

<a id="sym-1671007"></a>

## boost::interprocess::basic_managed_external_buffer::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_external_buffer.hpp, строка 110 · function

```
void boost::interprocess::basic_managed_external_buffer::grow(size_type extra_bytes)
```

Передаёт управление base_t::grow с аргументами extra_bytes. Сам вызов записан как отдельная инструкция.

AST · строки 110–111

```
111 Вызывает base_t::grow(extra_bytes)
```

<a id="sym-1671008"></a>

## boost::interprocess::basic_managed_external_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_external_buffer.hpp, строка 115 · function

```
void boost::interprocess::basic_managed_external_buffer::swap(basic_managed_external_buffer & other)
```

Передаёт управление base_t::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 115–116

```
116 Вызывает base_t::swap(other)
```

<a id="sym-1671009"></a>

## boost::interprocess::basic_managed_heap_memory::basic_managed_heap_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_heap_memory.hpp, строка 65 · function

```
boost::interprocess::basic_managed_heap_memory::basic_managed_heap_memory()
```

Границы Ctags · строки 65–66

```
66 Пустое тело функции.
```

<a id="sym-1671010"></a>

## boost::interprocess::basic_managed_heap_memory::~basic_managed_heap_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_heap_memory.hpp, строка 70 · function

```
boost::interprocess::basic_managed_heap_memory::~basic_managed_heap_memory()
```

Передаёт управление this->priv_close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–71

```
71 Вызывает this->priv_close()
```

<a id="sym-1671011"></a>

## boost::interprocess::basic_managed_heap_memory::basic_managed_heap_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_heap_memory.hpp, строка 75 · function

```
boost::interprocess::basic_managed_heap_memory::basic_managed_heap_memory(size_type size)
```

AST · строки 75–82

```
76 Инициализирует — : m_heapmem(size, char(0))
78 Если (!base_t::create_impl(&m_heapmem[0], size))
79   Вызывает this->priv_close()
80   Выбрасывает исключение — throw interprocess_exception("Could not initialize heap in basic_managed_heap_memory constructor");
```

<a id="sym-1671012"></a>

## boost::interprocess::basic_managed_heap_memory::basic_managed_heap_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_heap_memory.hpp, строка 85 · function

```
boost::interprocess::basic_managed_heap_memory::basic_managed_heap_memory(BOOST_RV_REF (basic_managed_heap_memory)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 85–86

```
86 Вызывает this->swap(moved)
```

<a id="sym-1671013"></a>

## boost::interprocess::basic_managed_heap_memory::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_heap_memory.hpp, строка 89 · function

```
basic_managed_heap_memory & boost::interprocess::basic_managed_heap_memory::operator =(BOOST_RV_REF (basic_managed_heap_memory)moved)
```

Границы Ctags · строки 89–94

```
91 Объявляет — basic_managed_heap_memory tmp(boost::move(moved));
92 Вызывает this->swap(tmp)
93 Возвращает *this
```

<a id="sym-1671014"></a>

## boost::interprocess::basic_managed_heap_memory::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_heap_memory.hpp, строка 105 · function

```
bool boost::interprocess::basic_managed_heap_memory::grow(size_type extra_bytes)
```

AST с фрагментами · строки 105–122

```
109 Операция — BOOST_INTERPROCESS_TRY{ m_heapmem.resize(m_heapmem.size()+extra_bytes)
```

<a id="sym-1671015"></a>

## boost::interprocess::basic_managed_heap_memory::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_heap_memory.hpp, строка 126 · function

```
void boost::interprocess::basic_managed_heap_memory::swap(basic_managed_heap_memory & other)
```

AST · строки 126–130

```
128 Вызывает base_t::swap(other)
129 Вызывает m_heapmem.swap(other.m_heapmem)
```

<a id="sym-1671016"></a>

## boost::interprocess::basic_managed_heap_memory::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_heap_memory.hpp, строка 135 · function

```
void boost::interprocess::basic_managed_heap_memory::priv_close()
```

AST · строки 135–139

```
137 Вызывает base_t::destroy_impl()
138 Вызывает std::vector<char>().swap(m_heapmem)
```

<a id="sym-1671017"></a>

## boost::interprocess::basic_managed_mapped_file::get_this_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 97 · function

```
basic_managed_mapped_file * boost::interprocess::basic_managed_mapped_file::get_this_pointer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 97–98

```
98 Возвращает this
```

<a id="sym-1671018"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 113 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file()
```

Границы Ctags · строки 113–114

```
114 Пустое тело функции.
```

<a id="sym-1671019"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 118 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(create_only_t,const char * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 118–122

```
120 Инициализирует — : m_mfile(create_only, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoCreate), perm)
122 Пустое тело функции.
```

<a id="sym-1671020"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 128 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(open_or_create_t,const char * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 128–134

```
131 Инициализирует — : m_mfile(open_or_create, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpenOrCreate), perm)
134 Пустое тело функции.
```

<a id="sym-1671021"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 138 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(open_only_t,const char * name,const void * addr=0)
```

AST · строки 138–143

```
140 Инициализирует — : m_mfile(open_only, name, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
143 Пустое тело функции.
```

<a id="sym-1671022"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 148 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(open_copy_on_write_t,const char * name,const void * addr=0)
```

AST · строки 148–153

```
150 Инициализирует — : m_mfile(open_only, name, copy_on_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
153 Пустое тело функции.
```

<a id="sym-1671023"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 158 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(open_read_only_t,const char * name,const void * addr=0)
```

AST · строки 158–163

```
160 Инициализирует — : m_mfile(open_only, name, read_only, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
163 Пустое тело функции.
```

<a id="sym-1671024"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 172 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(create_only_t,const wchar_t * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 172–176

```
174 Инициализирует — : m_mfile(create_only, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoCreate), perm)
176 Пустое тело функции.
```

<a id="sym-1671025"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 185 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(open_or_create_t,const wchar_t * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 185–191

```
188 Инициализирует — : m_mfile(open_or_create, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpenOrCreate), perm)
191 Пустое тело функции.
```

<a id="sym-1671026"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 198 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(open_only_t,const wchar_t * name,const void * addr=0)
```

AST · строки 198–203

```
200 Инициализирует — : m_mfile(open_only, name, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
203 Пустое тело функции.
```

<a id="sym-1671027"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 211 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(open_copy_on_write_t,const wchar_t * name,const void * addr=0)
```

AST · строки 211–216

```
213 Инициализирует — : m_mfile(open_only, name, copy_on_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
216 Пустое тело функции.
```

<a id="sym-1671028"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 224 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(open_read_only_t,const wchar_t * name,const void * addr=0)
```

AST · строки 224–229

```
226 Инициализирует — : m_mfile(open_only, name, read_only, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
229 Пустое тело функции.
```

<a id="sym-1671029"></a>

## boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 235 · function

```
boost::interprocess::basic_managed_mapped_file::basic_managed_mapped_file(BOOST_RV_REF (basic_managed_mapped_file)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 235–238

```
237 Вызывает this->swap(moved)
```

<a id="sym-1671030"></a>

## boost::interprocess::basic_managed_mapped_file::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 242 · function

```
basic_managed_mapped_file & boost::interprocess::basic_managed_mapped_file::operator =(BOOST_RV_REF (basic_managed_mapped_file)moved)
```

Границы Ctags · строки 242–247

```
244 Объявляет — basic_managed_mapped_file tmp(boost::move(moved));
245 Вызывает this->swap(tmp)
246 Возвращает *this
```

<a id="sym-1671031"></a>

## boost::interprocess::basic_managed_mapped_file::~basic_managed_mapped_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 255 · function

```
boost::interprocess::basic_managed_mapped_file::~basic_managed_mapped_file()
```

AST · строки 255–256

```
256 Пустое тело функции.
```

<a id="sym-1671032"></a>

## boost::interprocess::basic_managed_mapped_file::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 260 · function

```
void boost::interprocess::basic_managed_mapped_file::swap(basic_managed_mapped_file & other)
```

AST · строки 260–264

```
262 Вызывает base_t::swap(other)
263 Вызывает m_mfile.swap(other.m_mfile)
```

<a id="sym-1671033"></a>

## boost::interprocess::basic_managed_mapped_file::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 268 · function

```
bool boost::interprocess::basic_managed_mapped_file::flush()
```

Возвращает результат m_mfile.flush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–269

```
269 Возвращает m_mfile.flush()
```

<a id="sym-1671034"></a>

## boost::interprocess::basic_managed_mapped_file::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 279 · function

```
bool boost::interprocess::basic_managed_mapped_file::grow(const char * filename,size_type extra_bytes)
```

AST · строки 279–283

```
281 Возвращает base_t::template grow <basic_managed_mapped_file>(filename, extra_bytes)
```

<a id="sym-1671035"></a>

## boost::interprocess::basic_managed_mapped_file::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 289 · function

```
bool boost::interprocess::basic_managed_mapped_file::shrink_to_fit(const char * filename)
```

AST · строки 289–293

```
291 Возвращает base_t::template shrink_to_fit <basic_managed_mapped_file>(filename)
```

<a id="sym-1671036"></a>

## boost::interprocess::basic_managed_mapped_file::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 305 · function

```
bool boost::interprocess::basic_managed_mapped_file::grow(const wchar_t * filename,size_type extra_bytes)
```

AST · строки 305–309

```
307 Возвращает base_t::template grow <basic_managed_mapped_file>(filename, extra_bytes)
```

<a id="sym-1671037"></a>

## boost::interprocess::basic_managed_mapped_file::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 318 · function

```
bool boost::interprocess::basic_managed_mapped_file::shrink_to_fit(const wchar_t * filename)
```

AST · строки 318–322

```
320 Возвращает base_t::template shrink_to_fit <basic_managed_mapped_file>(filename)
```

<a id="sym-1671038"></a>

## boost::interprocess::basic_managed_mapped_file::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_mapped_file.hpp, строка 332 · function

```
std::pair<T *,size_type> boost::interprocess::basic_managed_mapped_file::find(char_ptr_holder_t name)
```

AST · строки 332–340

```
334 Если (m_mfile.get_mapped_region().get_mode() == read_only)
335   Возвращает base_t::template find_no_lock<T>(name)
337 Иначе
338   Возвращает base_t::template find<T>(name)
```

<a id="sym-1671039"></a>

## boost::interprocess::basic_managed_shared_memory::get_this_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 93 · function

```
basic_managed_shared_memory * boost::interprocess::basic_managed_shared_memory::get_this_pointer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 93–94

```
94 Возвращает this
```

<a id="sym-1671040"></a>

## boost::interprocess::basic_managed_shared_memory::~basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 113 · function

```
boost::interprocess::basic_managed_shared_memory::~basic_managed_shared_memory()
```

AST · строки 113–114

```
114 Пустое тело функции.
```

<a id="sym-1671041"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 118 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory()
```

AST · строки 118–119

```
119 Пустое тело функции.
```

<a id="sym-1671042"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 123 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(create_only_t,const char * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 123–128

```
125 Инициализирует — : base_t() , base2_t(create_only, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoCreate), perm)
128 Пустое тело функции.
```

<a id="sym-1671043"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 134 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(open_or_create_t,const char * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 134–141

```
137 Инициализирует — : base_t() , base2_t(open_or_create, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpenOrCreate), perm)
141 Пустое тело функции.
```

<a id="sym-1671044"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 146 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(open_copy_on_write_t,const char * name,const void * addr=0)
```

AST · строки 146–152

```
148 Инициализирует — : base_t() , base2_t(open_only, name, copy_on_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
152 Пустое тело функции.
```

<a id="sym-1671045"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 157 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(open_read_only_t,const char * name,const void * addr=0)
```

AST · строки 157–163

```
159 Инициализирует — : base_t() , base2_t(open_only, name, read_only, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
163 Пустое тело функции.
```

<a id="sym-1671046"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 167 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(open_only_t,const char * name,const void * addr=0)
```

AST · строки 167–173

```
169 Инициализирует — : base_t() , base2_t(open_only, name, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
173 Пустое тело функции.
```

<a id="sym-1671047"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 182 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(create_only_t,const wchar_t * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 182–187

```
184 Инициализирует — : base_t() , base2_t(create_only, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoCreate), perm)
187 Пустое тело функции.
```

<a id="sym-1671048"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 196 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(open_or_create_t,const wchar_t * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 196–203

```
199 Инициализирует — : base_t() , base2_t(open_or_create, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpenOrCreate), perm)
203 Пустое тело функции.
```

<a id="sym-1671049"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 211 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(open_copy_on_write_t,const wchar_t * name,const void * addr=0)
```

AST · строки 211–217

```
213 Инициализирует — : base_t() , base2_t(open_only, name, copy_on_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
217 Пустое тело функции.
```

<a id="sym-1671050"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 225 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(open_read_only_t,const wchar_t * name,const void * addr=0)
```

AST · строки 225–231

```
227 Инициализирует — : base_t() , base2_t(open_only, name, read_only, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
231 Пустое тело функции.
```

<a id="sym-1671051"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 238 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(open_only_t,const wchar_t * name,const void * addr=0)
```

AST · строки 238–244

```
240 Инициализирует — : base_t() , base2_t(open_only, name, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
244 Пустое тело функции.
```

<a id="sym-1671052"></a>

## boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 250 · function

```
boost::interprocess::basic_managed_shared_memory::basic_managed_shared_memory(BOOST_RV_REF (basic_managed_shared_memory)moved)
```

Границы Ctags · строки 250–255

```
252 Объявляет — basic_managed_shared_memory tmp;
253 Вызывает this->swap(moved)
254 Вызывает tmp.swap(moved)
```

<a id="sym-1671053"></a>

## boost::interprocess::basic_managed_shared_memory::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 259 · function

```
basic_managed_shared_memory & boost::interprocess::basic_managed_shared_memory::operator =(BOOST_RV_REF (basic_managed_shared_memory)moved)
```

Границы Ctags · строки 259–264

```
261 Объявляет — basic_managed_shared_memory tmp(boost::move(moved));
262 Вызывает this->swap(tmp)
263 Возвращает *this
```

<a id="sym-1671054"></a>

## boost::interprocess::basic_managed_shared_memory::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 268 · function

```
void boost::interprocess::basic_managed_shared_memory::swap(basic_managed_shared_memory & other)
```

AST · строки 268–272

```
270 Вызывает base_t::swap(other)
271 Вызывает base2_t::swap(other)
```

<a id="sym-1671055"></a>

## boost::interprocess::basic_managed_shared_memory::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 282 · function

```
bool boost::interprocess::basic_managed_shared_memory::grow(const char * shmname,size_type extra_bytes)
```

AST · строки 282–286

```
284 Возвращает base_t::template grow <basic_managed_shared_memory>(shmname, extra_bytes)
```

<a id="sym-1671056"></a>

## boost::interprocess::basic_managed_shared_memory::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 292 · function

```
bool boost::interprocess::basic_managed_shared_memory::shrink_to_fit(const char * shmname)
```

AST · строки 292–296

```
294 Возвращает base_t::template shrink_to_fit <basic_managed_shared_memory>(shmname)
```

<a id="sym-1671057"></a>

## boost::interprocess::basic_managed_shared_memory::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 308 · function

```
bool boost::interprocess::basic_managed_shared_memory::grow(const wchar_t * shmname,size_type extra_bytes)
```

AST · строки 308–312

```
310 Возвращает base_t::template grow <basic_managed_shared_memory>(shmname, extra_bytes)
```

<a id="sym-1671058"></a>

## boost::interprocess::basic_managed_shared_memory::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 321 · function

```
bool boost::interprocess::basic_managed_shared_memory::shrink_to_fit(const wchar_t * shmname)
```

AST · строки 321–325

```
323 Возвращает base_t::template shrink_to_fit <basic_managed_shared_memory>(shmname)
```

<a id="sym-1671059"></a>

## boost::interprocess::basic_managed_shared_memory::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_shared_memory.hpp, строка 335 · function

```
std::pair<T *,size_type> boost::interprocess::basic_managed_shared_memory::find(char_ptr_holder_t name)
```

AST · строки 335–343

```
337 Если (base2_t::get_mapped_region().get_mode() == read_only)
338   Возвращает base_t::template find_no_lock<T>(name)
340 Иначе
341   Возвращает base_t::template find<T>(name)
```

<a id="sym-1671060"></a>

## boost::interprocess::basic_managed_windows_shared_memory::get_this_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 100 · function

```
basic_managed_windows_shared_memory * boost::interprocess::basic_managed_windows_shared_memory::get_this_pointer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 100–101

```
101 Возвращает this
```

<a id="sym-1671061"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 113 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory()
```

Границы Ctags · строки 113–114

```
114 Пустое тело функции.
```

<a id="sym-1671062"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 118 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(create_only_t,const char * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 118–123

```
121 Инициализирует — : m_wshm(create_only, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoCreate), perm)
123 Пустое тело функции.
```

<a id="sym-1671063"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 129 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(open_or_create_t,const char * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 129–137

```
134 Инициализирует — : m_wshm(open_or_create, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpenOrCreate), perm)
137 Пустое тело функции.
```

<a id="sym-1671064"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 141 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(open_only_t,const char * name,const void * addr=0)
```

AST · строки 141–146

```
143 Инициализирует — : m_wshm(open_only, name, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
146 Пустое тело функции.
```

<a id="sym-1671065"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 151 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(open_copy_on_write_t,const char * name,const void * addr=0)
```

AST · строки 151–155

```
153 Инициализирует — : m_wshm(open_only, name, copy_on_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
155 Пустое тело функции.
```

<a id="sym-1671066"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 160 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(open_read_only_t,const char * name,const void * addr=0)
```

AST · строки 160–165

```
162 Инициализирует — : base_t() , m_wshm(open_only, name, read_only, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
165 Пустое тело функции.
```

<a id="sym-1671067"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 171 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(open_or_create_t,const wchar_t * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 171–179

```
176 Инициализирует — : m_wshm(open_or_create, name, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpenOrCreate), perm)
179 Пустое тело функции.
```

<a id="sym-1671068"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 183 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(open_only_t,const wchar_t * name,const void * addr=0)
```

AST · строки 183–188

```
185 Инициализирует — : m_wshm(open_only, name, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
188 Пустое тело функции.
```

<a id="sym-1671069"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 193 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(open_copy_on_write_t,const wchar_t * name,const void * addr=0)
```

AST · строки 193–197

```
195 Инициализирует — : m_wshm(open_only, name, copy_on_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
197 Пустое тело функции.
```

<a id="sym-1671070"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 202 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(open_read_only_t,const wchar_t * name,const void * addr=0)
```

AST · строки 202–207

```
204 Инициализирует — : base_t() , m_wshm(open_only, name, read_only, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
207 Пустое тело функции.
```

<a id="sym-1671071"></a>

## boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 211 · function

```
boost::interprocess::basic_managed_windows_shared_memory::basic_managed_windows_shared_memory(BOOST_RV_REF (basic_managed_windows_shared_memory)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 211–213

```
213 Вызывает this->swap(moved)
```

<a id="sym-1671072"></a>

## boost::interprocess::basic_managed_windows_shared_memory::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 217 · function

```
basic_managed_windows_shared_memory & boost::interprocess::basic_managed_windows_shared_memory::operator =(BOOST_RV_REF (basic_managed_windows_shared_memory)moved)
```

Границы Ctags · строки 217–222

```
219 Объявляет — basic_managed_windows_shared_memory tmp(boost::move(moved));
220 Вызывает this->swap(tmp)
221 Возвращает *this
```

<a id="sym-1671073"></a>

## boost::interprocess::basic_managed_windows_shared_memory::~basic_managed_windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 229 · function

```
boost::interprocess::basic_managed_windows_shared_memory::~basic_managed_windows_shared_memory()
```

AST · строки 229–230

```
230 Пустое тело функции.
```

<a id="sym-1671074"></a>

## boost::interprocess::basic_managed_windows_shared_memory::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 234 · function

```
void boost::interprocess::basic_managed_windows_shared_memory::swap(basic_managed_windows_shared_memory & other)
```

AST · строки 234–238

```
236 Вызывает base_t::swap(other)
237 Вызывает m_wshm.swap(other.m_wshm)
```

<a id="sym-1671075"></a>

## boost::interprocess::basic_managed_windows_shared_memory::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_windows_shared_memory.hpp, строка 246 · function

```
std::pair<T *,size_type> boost::interprocess::basic_managed_windows_shared_memory::find(char_ptr_holder_t name)
```

AST · строки 246–254

```
248 Если (m_wshm.get_mapped_region().get_mode() == read_only)
249   Возвращает base_t::template find_no_lock<T>(name)
251 Иначе
252   Возвращает base_t::template find<T>(name)
```

<a id="sym-1671076"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::get_this_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 103 · function

```
basic_managed_xsi_shared_memory * boost::interprocess::basic_managed_xsi_shared_memory::get_this_pointer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 103–104

```
104 Возвращает this
```

<a id="sym-1671077"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::~basic_managed_xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 120 · function

```
boost::interprocess::basic_managed_xsi_shared_memory::~basic_managed_xsi_shared_memory()
```

AST · строки 120–121

```
121 Пустое тело функции.
```

<a id="sym-1671078"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 125 · function

```
boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory()
```

Границы Ctags · строки 125–126

```
126 Пустое тело функции.
```

<a id="sym-1671079"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 130 · function

```
boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory(create_only_t,const xsi_key & key,std::size_t size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 130–135

```
132 Инициализирует — : base_t() , base2_t(create_only, key, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoCreate), perm)
135 Пустое тело функции.
```

<a id="sym-1671080"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 141 · function

```
boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory(open_or_create_t,const xsi_key & key,std::size_t size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 141–148

```
144 Инициализирует — : base_t() , base2_t(open_or_create, key, size, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpenOrCreate), perm)
148 Пустое тело функции.
```

<a id="sym-1671081"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 153 · function

```
boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory(open_read_only_t,const xsi_key & key,const void * addr=0)
```

AST · строки 153–159

```
155 Инициализирует — : base_t() , base2_t(open_only, key, read_only, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
159 Пустое тело функции.
```

<a id="sym-1671082"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 163 · function

```
boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory(open_only_t,const xsi_key & key,const void * addr=0)
```

AST · строки 163–169

```
165 Инициализирует — : base_t() , base2_t(open_only, key, read_write, addr, create_open_func_t(get_this_pointer(), ipcdetail::DoOpen))
169 Пустое тело функции.
```

<a id="sym-1671083"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 173 · function

```
boost::interprocess::basic_managed_xsi_shared_memory::basic_managed_xsi_shared_memory(BOOST_RV_REF (basic_managed_xsi_shared_memory)moved)
```

Границы Ctags · строки 173–178

```
175 Объявляет — basic_managed_xsi_shared_memory tmp;
176 Вызывает this->swap(moved)
177 Вызывает tmp.swap(moved)
```

<a id="sym-1671084"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 182 · function

```
basic_managed_xsi_shared_memory & boost::interprocess::basic_managed_xsi_shared_memory::operator =(BOOST_RV_REF (basic_managed_xsi_shared_memory)moved)
```

Границы Ctags · строки 182–187

```
184 Объявляет — basic_managed_xsi_shared_memory tmp(boost::move(moved));
185 Вызывает this->swap(tmp)
186 Возвращает *this
```

<a id="sym-1671085"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 191 · function

```
void boost::interprocess::basic_managed_xsi_shared_memory::swap(basic_managed_xsi_shared_memory & other)
```

AST · строки 191–195

```
193 Вызывает base_t::swap(other)
194 Вызывает base2_t::swap(other)
```

<a id="sym-1671086"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 200 · function

```
bool boost::interprocess::basic_managed_xsi_shared_memory::remove(int shmid)
```

Возвращает результат device_type::remove с аргументами shmid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–201

```
201 Возвращает device_type::remove(shmid)
```

<a id="sym-1671087"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::get_shmid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 203 · function

```
int boost::interprocess::basic_managed_xsi_shared_memory::get_shmid() const
```

AST · строки 203–204

```
204 Возвращает base2_t::get_device().get_shmid()
```

<a id="sym-1671088"></a>

## boost::interprocess::basic_managed_xsi_shared_memory::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/managed_xsi_shared_memory.hpp, строка 212 · function

```
std::pair<T *,std::size_t> boost::interprocess::basic_managed_xsi_shared_memory::find(char_ptr_holder_t name)
```

AST · строки 212–220

```
214 Если (base2_t::get_mapped_region().get_mode() == read_only)
215   Возвращает base_t::template find_no_lock<T>(name)
217 Иначе
218   Возвращает base_t::template find<T>(name)
```

<a id="sym-1671089"></a>

## boost::interprocess::madvise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 78 · prototype

```
int boost::interprocess::madvise(caddr_t,size_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671090"></a>

## boost::interprocess::mapped_region::mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 128 · prototype

```
boost::interprocess::mapped_region::mapped_region(const MemoryMappable & mapping,mode_t mode,offset_t offset=0,std::size_t size=0,const void * address=0,map_options_t map_options=default_map_options)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671125) · [вариант 2](symbols-1672.md#sym-1671133)

Комментарий исходника

```
!Creates a mapping region of the mapped memory "mapping", starting in
!offset "offset", and the mapping's size will be "size". The mapping
!can be opened for read only, read-write or copy-on-write.
!
!If an address is specified, both the offset and the address must be
!multiples of the page size.
!
!The map is created using "default_map_options". This flag is OS
!dependant and it should not be changed unless the user needs to
!specify special options.
!
!In Windows systems "map_options" is a DWORD value passed as
!"dwDesiredAccess" to "MapViewOfFileEx". If "default_map_options" is passed
!it's initialized to zero. "map_options" is XORed with FILE_MAP_[COPY|READ|WRITE].
!
!In UNIX systems and POSIX mappings "map_options" is an int value passed as "flags"
!to "mmap". If "default_map_options" is specified it's initialized to MAP_NOSYNC
!if that option exists and to zero otherwise. "map_options" XORed with MAP_PRIVATE or MAP_SHARED.
!
!In UNIX systems and XSI mappings "map_options" is an int value passed as "shmflg"
!to "shmat". If "default_map_options" is specified it's initialized to zero.
!"map_options" is XORed with SHM_RDONLY if needed.
!
!The OS could allocate more pages than size/page_size(), but get_address()
!will always return the address passed in this function (if not null) and
!get_size() will return the specified size.
```

<a id="sym-1671091"></a>

## boost::interprocess::mapped_region::mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 142 · function

```
boost::interprocess::mapped_region::mapped_region(BOOST_RV_REF (mapped_region)other)
```

Передаёт управление this->swap с аргументами other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 142–151

```
151 Вызывает this->swap(other)
```

<a id="sym-1671092"></a>

## boost::interprocess::mapped_region::~mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 155 · prototype

```
boost::interprocess::mapped_region::~mapped_region()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671113)

Комментарий исходника

```
!Destroys the mapped region.
!Does not throw
```

<a id="sym-1671093"></a>

## boost::interprocess::mapped_region::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 159 · function

```
mapped_region & boost::interprocess::mapped_region::operator =(BOOST_RV_REF (mapped_region)other)
```

Границы Ctags · строки 159–164

```
161 Объявляет — mapped_region tmp(boost::move(other));
162 Вызывает this->swap(tmp)
163 Возвращает *this
```

<a id="sym-1671094"></a>

## boost::interprocess::mapped_region::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 168 · prototype

```
void boost::interprocess::mapped_region::swap(mapped_region & other)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671140)

Комментарий исходника

```
!Swaps the mapped_region with another
!mapped region
```

<a id="sym-1671095"></a>

## boost::interprocess::mapped_region::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 171 · prototype

```
std::size_t boost::interprocess::mapped_region::get_size() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671114)

Комментарий исходника

```
!Returns the size of the mapping. Never throws.
```

<a id="sym-1671096"></a>

## boost::interprocess::mapped_region::get_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 175 · prototype

```
void * boost::interprocess::mapped_region::get_address() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671116)

Комментарий исходника

```
!Returns the base address of the mapping.
!Never throws.
```

<a id="sym-1671097"></a>

## boost::interprocess::mapped_region::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 179 · prototype

```
mode_t boost::interprocess::mapped_region::get_mode() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671115)

Комментарий исходника

```
!Returns the mode of the mapping used to construct the mapped region.
!Never throws.
```

<a id="sym-1671098"></a>

## boost::interprocess::mapped_region::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 186 · prototype

```
bool boost::interprocess::mapped_region::flush(std::size_t mapping_offset=0,std::size_t numbytes=0,bool async=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671126) · [вариант 2](symbols-1672.md#sym-1671135)

Комментарий исходника

```
!Flushes to the disk a byte range within the mapped memory.
!If 'async' is true, the function will return before flushing operation is completed
!If 'async' is false, function will return once data has been written into the underlying
!device (i.e., in mapped files OS cached information is written to disk).
!Never throws. Returns false if operation could not be performed.
```

<a id="sym-1671099"></a>

## boost::interprocess::mapped_region::shrink_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 194 · prototype

```
bool boost::interprocess::mapped_region::shrink_by(std::size_t bytes,bool from_back=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671127) · [вариант 2](symbols-1672.md#sym-1671134)

Комментарий исходника

```
!Shrinks current mapped region. If after shrinking there is no longer need for a previously
!mapped memory page, accessing that page can trigger a segmentation fault.
!Depending on the OS, this operation might fail (XSI shared memory), it can decommit storage
!and free a portion of the virtual address space (e.g.POSIX) or this
!function can release some physical memory without freeing any virtual address space(Windows).
!Returns true on success. Never throws.
```

<a id="sym-1671100"></a>

## boost::interprocess::mapped_region::advise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 222 · prototype

```
bool boost::interprocess::mapped_region::advise(advice_types advise)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671128) · [вариант 2](symbols-1672.md#sym-1671136)

Комментарий исходника

```
!Advises the implementation on the expected behavior of the application with respect to the data
!in the region. The implementation may use this information to optimize handling of the region data.
!This function has no effect on the semantics of access to memory in the region, although it may affect
!the performance of access.
!If the advise type is not known to the implementation, the function returns false. True otherwise.
```

<a id="sym-1671101"></a>

## boost::interprocess::mapped_region::get_page_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 227 · prototype

```
std::size_t boost::interprocess::mapped_region::get_page_size()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671139)

Комментарий исходника

```
!Returns the size of the page. This size is the minimum memory that
!will be used by the system when mapping a memory mappable source and
!will restrict the address and the offset to map.
```

<a id="sym-1671102"></a>

## boost::interprocess::mapped_region::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 232 · prototype

```
void boost::interprocess::mapped_region::priv_close()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671129) · [вариант 2](symbols-1672.md#sym-1671137)

Комментарий исходника

```
!Closes a previously opened memory mapping. Never throws
```

<a id="sym-1671103"></a>

## boost::interprocess::mapped_region::priv_map_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 234 · prototype

```
void * boost::interprocess::mapped_region::priv_map_address() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671117)

<a id="sym-1671104"></a>

## boost::interprocess::mapped_region::priv_map_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 235 · prototype

```
std::size_t boost::interprocess::mapped_region::priv_map_size() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671118)

<a id="sym-1671105"></a>

## boost::interprocess::mapped_region::priv_flush_param_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 236 · prototype

```
bool boost::interprocess::mapped_region::priv_flush_param_check(std::size_t mapping_offset,void * & addr,std::size_t & numbytes) const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671119)

<a id="sym-1671106"></a>

## boost::interprocess::mapped_region::priv_shrink_param_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 237 · prototype

```
bool boost::interprocess::mapped_region::priv_shrink_param_check(std::size_t bytes,bool from_back,void * & shrink_page_start,std::size_t & shrink_page_bytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671120)

<a id="sym-1671107"></a>

## boost::interprocess::mapped_region::priv_size_from_mapping_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 238 · prototype

```
void boost::interprocess::mapped_region::priv_size_from_mapping_size(offset_t mapping_size,offset_t offset,offset_t page_offset,std::size_t & size)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671121)

<a id="sym-1671108"></a>

## boost::interprocess::mapped_region::priv_page_offset_addr_fixup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 240 · prototype

```
offset_t boost::interprocess::mapped_region::priv_page_offset_addr_fixup(offset_t page_offset,const void * & addr)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671122)

<a id="sym-1671109"></a>

## boost::interprocess::mapped_region::page_size_holder::get_page_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 246 · prototype

```
std::size_t boost::interprocess::mapped_region::page_size_holder::get_page_size()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671124) · [вариант 2](symbols-1672.md#sym-1671132)

<a id="sym-1671110"></a>

## boost::interprocess::mapped_region::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 261 · prototype

```
void boost::interprocess::mapped_region::dont_close_on_destruction()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671130) · [вариант 2](symbols-1672.md#sym-1671138)

<a id="sym-1671111"></a>

## boost::interprocess::mapped_region::destroy_syncs_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 264 · prototype

```
void boost::interprocess::mapped_region::destroy_syncs_in_range(const void * addr,std::size_t size)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671143)

<a id="sym-1671112"></a>

## boost::interprocess::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 271 · function

```
void boost::interprocess::swap(mapped_region & x,mapped_region & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 271–272

```
272 Вызывает x.swap(y)
```

<a id="sym-1671113"></a>

## boost::interprocess::mapped_region::~mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 274 · function

```
boost::interprocess::mapped_region::~mapped_region()
```

Передаёт управление this->priv_close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 274–275

```
275 Вызывает this->priv_close()
```

<a id="sym-1671114"></a>

## boost::interprocess::mapped_region::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 277 · function

```
std::size_t boost::interprocess::mapped_region::get_size() const
```

AST · строки 277–278

```
278 Возвращает m_size
```

<a id="sym-1671115"></a>

## boost::interprocess::mapped_region::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 280 · function

```
mode_t boost::interprocess::mapped_region::get_mode() const
```

AST · строки 280–281

```
281 Возвращает m_mode
```

<a id="sym-1671116"></a>

## boost::interprocess::mapped_region::get_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 283 · function

```
void * boost::interprocess::mapped_region::get_address() const
```

AST · строки 283–284

```
284 Возвращает m_base
```

<a id="sym-1671117"></a>

## boost::interprocess::mapped_region::priv_map_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 286 · function

```
void * boost::interprocess::mapped_region::priv_map_address() const
```

AST · строки 286–287

```
287 Возвращает static_cast<char*>(m_base) - m_page_offset
```

<a id="sym-1671118"></a>

## boost::interprocess::mapped_region::priv_map_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 289 · function

```
std::size_t boost::interprocess::mapped_region::priv_map_size() const
```

AST · строки 289–290

```
290 Возвращает m_size + m_page_offset
```

<a id="sym-1671119"></a>

## boost::interprocess::mapped_region::priv_flush_param_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 292 · function

```
bool boost::interprocess::mapped_region::priv_flush_param_check(std::size_t mapping_offset,void * & addr,std::size_t & numbytes) const
```

AST · строки 292–310

```
296 Если (m_base == 0)
297   Возвращает false
299 Если (mapping_offset >= m_size || numbytes > (m_size - size_t(mapping_offset)))
300   Возвращает false
304 Если (numbytes == 0)
305   Записывает в numbytes значение m_size - mapping_offset
307 Записывает в addr значение (char*)this->priv_map_address() + mapping_offset
308 Обновляет numbytes операцией += с m_page_offset
309 Возвращает true
```

<a id="sym-1671120"></a>

## boost::interprocess::mapped_region::priv_shrink_param_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 312 · function

```
bool boost::interprocess::mapped_region::priv_shrink_param_check(std::size_t bytes,bool from_back,void * & shrink_page_start,std::size_t & shrink_page_bytes)
```

AST · строки 312–342

```
316 Если (m_base == 0 || bytes > m_size)
317   Возвращает false
319 Иначе
319   Если (bytes == m_size)
320     Вызывает this->priv_close()
321     Возвращает true
323   Иначе
324     Объявляет — const std::size_t page_size = mapped_region::get_page_size();
325     Если (from_back)
326       Объявляет — const std::size_t new_pages = (m_size + m_page_offset - bytes - 1)/page_size + 1;
327       Записывает в shrink_page_start значение static_cast<char*>(this->priv_map_address()) + new_pages*page_size
328       Записывает в shrink_page_bytes значение m_page_offset + m_size - new_pages*page_size
329       Обновляет m_size операцией -= с bytes
331     Иначе
332       Записывает в shrink_page_start значение this->priv_map_address()
333       Обновляет m_page_offset операцией += с bytes
334       Записывает в shrink_page_bytes значение (m_page_offset/page_size)*page_size
335       Записывает в m_page_offset значение m_page_offset % page_size
336       Обновляет m_size операцией -= с bytes
337       Записывает в m_base значение static_cast<char *>(m_base) + bytes
338       Вызывает BOOST_ASSERT(shrink_page_bytes%page_size == 0)
340     Возвращает true
```

<a id="sym-1671121"></a>

## boost::interprocess::mapped_region::priv_size_from_mapping_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 344 · function

```
void boost::interprocess::mapped_region::priv_size_from_mapping_size(offset_t mapping_size,offset_t offset,offset_t page_offset,std::size_t & size)
```

AST · строки 344–356

```
349 Если (mapping_size < offset || boost::uintmax_t(mapping_size - (offset - page_offset)) > boost::uintmax_t(std::size_t(-1)))
352   Объявляет — error_info err(size_error);
353   Выбрасывает исключение — throw interprocess_exception(err);
355 Записывает в size значение static_cast<std::size_t>(mapping_size - offset)
```

<a id="sym-1671122"></a>

## boost::interprocess::mapped_region::priv_page_offset_addr_fixup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 358 · function

```
offset_t boost::interprocess::mapped_region::priv_page_offset_addr_fixup(offset_t offset,const void * & address)
```

AST · строки 358–373

```
362 Объявляет — const std::size_t page_size = mapped_region::get_page_size();
366 Объявляет — const std::size_t page_offset = static_cast<std::size_t>(offset - (offset / offset_t(page_size)) * offset_t(page_size));
369 Если (address)
370   Записывает в address значение static_cast<const char*>(address) - page_offset
372 Возвращает offset_t(page_offset)
```

<a id="sym-1671123"></a>

## boost::interprocess::mapped_region::mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 377 · function

```
boost::interprocess::mapped_region::mapped_region()
```

AST · строки 377–380

```
378 Инициализирует — : m_base(0), m_size(0), m_page_offset(0), m_mode(read_only) , m_file_or_mapping_hnd(ipcdetail::invalid_file())
380 Пустое тело функции.
```

<a id="sym-1671124"></a>

## boost::interprocess::mapped_region::page_size_holder::get_page_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 383 · function

```
std::size_t boost::interprocess::mapped_region::page_size_holder::get_page_size()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

Границы Ctags · строки 383–388

```
385 Объявляет — winapi::interprocess_system_info info;
386 Вызывает winapi::get_system_info(&info)
387 Возвращает std::size_t(info.dwAllocationGranularity)
```

<a id="sym-1671125"></a>

## boost::interprocess::mapped_region::mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 391 · function

```
boost::interprocess::mapped_region::mapped_region(const MemoryMappable & mapping,mode_t mode,offset_t offset,std::size_t size,const void * address,map_options_t map_options)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 391–502

```
398 Инициализирует — : m_base(0), m_size(0), m_page_offset(0), m_mode(mode) , m_file_or_mapping_hnd(ipcdetail::invalid_file())
401 Объявляет — mapping_handle_t mhandle = mapping.get_mapping_handle();
403 Объявляет — file_handle_t native_mapping_handle = 0;
407 Объявляет — unsigned long protection = 0;
409 Объявляет — unsigned long map_access = map_options == default_map_options ? 0 : map_options;
411 Выбор ветви — switch(mode)
413   Ветка read_only
414   Ветка read_private
415     Обновляет protection операцией |= с winapi::page_readonly
416     Обновляет map_access операцией |= с winapi::file_map_read
417     Выходит из ближайшего цикла или switch — break;
418   Ветка read_write
419     Обновляет protection операцией |= с winapi::page_readwrite
420     Обновляет map_access операцией |= с winapi::file_map_write
421     Выходит из ближайшего цикла или switch — break;
422   Ветка copy_on_write
423     Обновляет protection операцией |= с winapi::page_writecopy
424     Обновляет map_access операцией |= с winapi::file_map_copy
425     Выходит из ближайшего цикла или switch — break;
426   Ветка default
428     Объявляет — error_info err(mode_error);
429     Выбрасывает исключение — throw interprocess_exception(err);
431     Выходит из ближайшего цикла или switch — break;
439 Объявляет — void * handle_to_close = winapi::invalid_handle_value;
440 Если (!mhandle.is_shm)
442   Записывает в native_mapping_handle значение winapi::create_file_mapping ( ipcdetail::file_handle_from_mapping_handle(mapping.get_mapping_handle()) , protection, 0, (char*)0, 0)
447   Если (!native_mapping_handle)
448     Объявляет — error_info err ((int)winapi::get_last_error());
449     Выбрасывает исключение — throw interprocess_exception(err);
451   Записывает в handle_to_close значение native_mapping_handle
453 Иначе
456   Записывает в native_mapping_handle значение mhandle.handle
459 Объявляет — const winapi::handle_closer close_handle(handle_to_close);
460 Операция — (void)close_handle
462 Объявляет — const offset_t page_offset = priv_page_offset_addr_fixup(offset, address);
465 Если (size == 0)
466   Объявляет — offset_t mapping_size;
467   Если (!winapi::get_file_mapping_size(native_mapping_handle, mapping_size))
468     Объявляет — error_info err((int)winapi::get_last_error());
469     Выбрасывает исключение — throw interprocess_exception(err);
472   Вызывает priv_size_from_mapping_size(mapping_size, offset, page_offset, size)
476 Объявляет — void *base = winapi::map_view_of_file_ex (native_mapping_handle, map_access, ::boost::ulong_long_type(offset - page_offset), static_cast<std::size_t>(page_offset) + size, const_cast<void*>(address));
483 Если (!base)
484   Объявляет — error_info err((int)winapi::get_last_error());
485   Выбрасывает исключение — throw interprocess_exception(err);
489 Записывает в m_base значение static_cast<char*>(base) + page_offset
490 Записывает в m_page_offset значение static_cast<std::size_t>(page_offset)
491 Записывает в m_size значение size
497 Если (!winapi::duplicate_current_process_handle(mhandle.handle, &m_file_or_mapping_hnd))
498   Объявляет — error_info err((int)winapi::get_last_error());
499   Вызывает this->priv_close()
500   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671126"></a>

## boost::interprocess::mapped_region::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 504 · function

```
bool boost::interprocess::mapped_region::flush(std::size_t mapping_offset,std::size_t numbytes,bool async)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 504–521

```
506 Объявляет — void *addr;
507 Если (!this->priv_flush_param_check(mapping_offset, addr, numbytes))
508   Возвращает false
511 Если (!winapi::flush_view_of_file(addr, numbytes))
512   Возвращает false
516 Иначе
516   Если (!async && m_file_or_mapping_hnd != winapi::invalid_handle_value && winapi::get_file_type(m_file_or_mapping_hnd) == winapi::file_type_disk)
518     Возвращает winapi::flush_file_buffers(m_file_or_mapping_hnd)
520 Возвращает true
```

<a id="sym-1671127"></a>

## boost::interprocess::mapped_region::shrink_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 523 · function

```
bool boost::interprocess::mapped_region::shrink_by(std::size_t bytes,bool from_back)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 523–546

```
525 Объявляет — void *shrink_page_start = 0;
526 Объявляет — std::size_t shrink_page_bytes = 0;
527 Если (!this->priv_shrink_param_check(bytes, from_back, shrink_page_start, shrink_page_bytes))
528   Возвращает false
530 Иначе
530   Если (shrink_page_bytes)
534     Объявляет — unsigned long old_protect_ignored;
535     Объявляет — bool b_ret = winapi::virtual_unlock(shrink_page_start, shrink_page_bytes) || (winapi::get_last_error() == winapi::error_not_locked);
537     Операция — (void)old_protect_ignored
539     Записывает в b_ret значение b_ret && winapi::virtual_protect (shrink_page_start, shrink_page_bytes, winapi::page_noaccess, old_protect_ignored)
541     Возвращает b_ret
543   Иначе
544     Возвращает true
```

<a id="sym-1671128"></a>

## boost::interprocess::mapped_region::advise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 548 · function

```
bool boost::interprocess::mapped_region::advise(advice_types)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 548–552

```
551 Возвращает false
```

<a id="sym-1671129"></a>

## boost::interprocess::mapped_region::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 554 · function

```
void boost::interprocess::mapped_region::priv_close()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 554–568

```
556 Если (m_base)
557   Объявляет — void *addr = this->priv_map_address();
558   Ветка препроцессора — #if !defined(BOOST_INTERPROCESS_FORCE_GENERIC_EMULATION)
559     Вызывает mapped_region::destroy_syncs_in_range<0>(addr, m_size)
561   Вызывает winapi::unmap_view_of_file(addr)
562   Записывает в m_base значение 0
564 Если (m_file_or_mapping_hnd != ipcdetail::invalid_file())
565   Вызывает winapi::close_handle(m_file_or_mapping_hnd)
566   Записывает в m_file_or_mapping_hnd значение ipcdetail::invalid_file()
```

<a id="sym-1671130"></a>

## boost::interprocess::mapped_region::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 570 · function

```
void boost::interprocess::mapped_region::dont_close_on_destruction()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 570–571

```
571 Пустое тело функции.
```

<a id="sym-1671131"></a>

## boost::interprocess::mapped_region::mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 575 · function

```
boost::interprocess::mapped_region::mapped_region()
```

AST · строки 575–577

```
576 Инициализирует — : m_base(0), m_size(0), m_page_offset(0), m_mode(read_only), m_is_xsi(false)
577 Пустое тело функции.
```

<a id="sym-1671132"></a>

## boost::interprocess::mapped_region::page_size_holder::get_page_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 580 · function

```
std::size_t boost::interprocess::mapped_region::page_size_holder::get_page_size()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS) → #else //#if defined (BOOST_INTERPROCESS_WINDOWS)
```

Границы Ctags · строки 580–581

```
581 Возвращает std::size_t(sysconf(_SC_PAGESIZE))
```

<a id="sym-1671133"></a>

## boost::interprocess::mapped_region::mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 584 · function

```
boost::interprocess::mapped_region::mapped_region(const MemoryMappable & mapping,mode_t mode,offset_t offset,std::size_t size,const void * address,map_options_t map_options)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS) → #else //#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 584–721

```
591 Инициализирует — : m_base(0), m_size(0), m_page_offset(0), m_mode(mode), m_is_xsi(false)
593 Объявляет — mapping_handle_t map_hnd = mapping.get_mapping_handle();
596 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_XSI_SHARED_MEMORY_OBJECTS
597   Если (map_hnd.is_xsi)
599     Объявляет — ::shmid_ds xsi_ds;
600     Объявляет — int ret = ::shmctl(map_hnd.handle, IPC_STAT, &xsi_ds);
601     Если (ret == -1)
602       Объявляет — error_info err(system_error_code());
603       Выбрасывает исключение — throw interprocess_exception(err);
606     Если (size == 0)
607       Записывает в size значение (std::size_t)xsi_ds.shm_segsz
609     Иначе
609       Если (size != (std::size_t)xsi_ds.shm_segsz)
610         Объявляет — error_info err(size_error);
611         Выбрасывает исключение — throw interprocess_exception(err);
614     Объявляет — int flag = map_options == default_map_options ? 0 : map_options;
615     Если (m_mode == read_only)
616       Обновляет flag операцией |= с SHM_RDONLY
618     Иначе
618       Если (m_mode != read_write)
619         Объявляет — error_info err(mode_error);
620         Выбрасывает исключение — throw interprocess_exception(err);
625     Объявляет — void *const final_address = const_cast<void *>(address);
626     Объявляет — void *base = ::shmat(map_hnd.handle, final_address, flag);
627     Если (base == (void*)-1)
628       Объявляет — error_info err(system_error_code());
629       Выбрасывает исключение — throw interprocess_exception(err);
632     Записывает в m_base значение base
633     Записывает в m_size значение size
634     Записывает в m_mode значение mode
635     Записывает в m_page_offset значение 0
636     Записывает в m_is_xsi значение true
637     Завершает вызов без значения
642 Объявляет — const offset_t page_offset = priv_page_offset_addr_fixup(offset, address);
644 Если (size == 0)
645   Объявляет — struct ::stat buf;
646   Если (0 != fstat(map_hnd.handle, &buf))
647     Объявляет — error_info err(system_error_code());
648     Выбрасывает исключение — throw interprocess_exception(err);
651   Вызывает priv_size_from_mapping_size(buf.st_size, offset, page_offset, size)
654 Ветка препроцессора — #ifdef MAP_NOSYNC
655   Операция — #define BOOST_INTERPROCESS_MAP_NOSYNC MAP_NOSYNC
656   Ветка препроцессора — #else
657     Операция — #define BOOST_INTERPROCESS_MAP_NOSYNC 0
661 Объявляет — int prot = 0;
662 Объявляет — int flags = map_options == default_map_options ? BOOST_INTERPROCESS_MAP_NOSYNC : map_options;
664 Операция — #undef BOOST_INTERPROCESS_MAP_NOSYNC
666 Выбор ветви — switch(mode)
668   Ветка read_only
669     Обновляет prot операцией |= с PROT_READ
670     Обновляет flags операцией |= с MAP_SHARED
671     Выходит из ближайшего цикла или switch — break;
673   Ветка read_private
674     Обновляет prot операцией |= с (PROT_READ)
675     Обновляет flags операцией |= с MAP_PRIVATE
676     Выходит из ближайшего цикла или switch — break;
678   Ветка read_write
679     Обновляет prot операцией |= с (PROT_WRITE | PROT_READ)
680     Обновляет flags операцией |= с MAP_SHARED
681     Выходит из ближайшего цикла или switch — break;
683   Ветка copy_on_write
684     Обновляет prot операцией |= с (PROT_WRITE | PROT_READ)
685     Обновляет flags операцией |= с MAP_PRIVATE
686     Выходит из ближайшего цикла или switch — break;
688   Ветка default
690     Объявляет — error_info err(mode_error);
691     Выбрасывает исключение — throw interprocess_exception(err);
693     Выходит из ближайшего цикла или switch — break;
697 Объявляет — void* base = mmap ( const_cast<void*>(address) , static_cast<std::size_t>(page_offset) + size , prot , flags , mapping.get_mapping_handle().handle , offset - page_offset);
705 Если (base == MAP_FAILED)
706   Объявляет — error_info err = system_error_code();
707   Выбрасывает исключение — throw interprocess_exception(err);
711 Записывает в m_base значение static_cast<char*>(base) + page_offset
712 Записывает в m_page_offset значение static_cast<std::size_t>(page_offset)
713 Записывает в m_size значение size
716 Если (address && (base != address))
717   Объявляет — error_info err(busy_error);
718   Вызывает this->priv_close()
719   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671134"></a>

## boost::interprocess::mapped_region::shrink_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 723 · function

```
bool boost::interprocess::mapped_region::shrink_by(std::size_t bytes,bool from_back)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS) → #else //#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 723–737

```
725 Объявляет — void *shrink_page_start = 0;
726 Объявляет — std::size_t shrink_page_bytes = 0;
727 Если (m_is_xsi || !this->priv_shrink_param_check(bytes, from_back, shrink_page_start, shrink_page_bytes))
728   Возвращает false
730 Иначе
730   Если (shrink_page_bytes)
732     Возвращает 0 == munmap(shrink_page_start, shrink_page_bytes)
734   Иначе
735     Возвращает true
```

<a id="sym-1671135"></a>

## boost::interprocess::mapped_region::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 739 · function

```
bool boost::interprocess::mapped_region::flush(std::size_t mapping_offset,std::size_t numbytes,bool async)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS) → #else //#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 739–747

```
741 Объявляет — void *addr;
742 Если (m_is_xsi || !this->priv_flush_param_check(mapping_offset, addr, numbytes))
743   Возвращает false
746 Возвращает msync(addr, numbytes, async ? MS_ASYNC : MS_SYNC) == 0
```

<a id="sym-1671136"></a>

## boost::interprocess::mapped_region::advise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 749 · function

```
bool boost::interprocess::mapped_region::advise(advice_types advice)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS) → #else //#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST с фрагментами · строки 749–835

```
751 Объявляет — int unix_advice = 0;
753 Объявляет — const unsigned int mode_none = 0;
754 Объявляет — const unsigned int mode_padv = 1;
755 Объявляет — const unsigned int mode_madv = 2;
757 Операция — (void)mode_padv
758 Операция — (void)mode_madv
759 Объявляет — unsigned int mode = mode_none;
761 Выбор ветви — switch(advice)
762   Ветка advice_normal
763   Ветка препроцессора — #if defined(POSIX_MADV_NORMAL)
764     Записывает в unix_advice значение POSIX_MADV_NORMAL
765     Записывает в mode значение mode_padv
766     Ветка препроцессора — #elif defined(MADV_NORMAL)
767       Записывает в unix_advice значение MADV_NORMAL
768       Записывает в mode значение mode_madv
770   Выходит из ближайшего цикла или switch — break;
771   Ветка advice_sequential
772   Ветка препроцессора — #if defined(POSIX_MADV_SEQUENTIAL)
773     Записывает в unix_advice значение POSIX_MADV_SEQUENTIAL
774     Записывает в mode значение mode_padv
775     Ветка препроцессора — #elif defined(MADV_SEQUENTIAL)
776       Записывает в unix_advice значение MADV_SEQUENTIAL
777       Записывает в mode значение mode_madv
779   Выходит из ближайшего цикла или switch — break;
780   Ветка advice_random
781   Ветка препроцессора — #if defined(POSIX_MADV_RANDOM)
782     Записывает в unix_advice значение POSIX_MADV_RANDOM
783     Записывает в mode значение mode_padv
784     Ветка препроцессора — #elif defined(MADV_RANDOM)
785       Записывает в unix_advice значение MADV_RANDOM
786       Записывает в mode значение mode_madv
788   Выходит из ближайшего цикла или switch — break;
789   Ветка advice_willneed
790   Ветка препроцессора — #if defined(POSIX_MADV_WILLNEED)
791     Записывает в unix_advice значение POSIX_MADV_WILLNEED
792     Записывает в mode значение mode_padv
793     Ветка препроцессора — #elif defined(MADV_WILLNEED)
794       Записывает в unix_advice значение MADV_WILLNEED
795       Записывает в mode значение mode_madv
797   Выходит из ближайшего цикла или switch — break;
798   Ветка advice_dontneed
799   Ветка препроцессора — #if defined(POSIX_MADV_DONTNEED)
800     Записывает в unix_advice значение POSIX_MADV_DONTNEED
801     Записывает в mode значение mode_padv
802     Ветка препроцессора — #elif defined(MADV_DONTNEED) && defined(BOOST_INTERPROCESS_MADV_DONTNEED_HAS_NONDESTRUCTIVE_SEMANTICS)
803       Записывает в unix_advice значение MADV_DONTNEED
804       Записывает в mode значение mode_madv
806   Выходит из ближайшего цикла или switch — break;
807   Ветка default
808     Возвращает false
810 Объявляет — int ret = -1;
811 Выбор ветви — switch(mode)
812   Ветка препроцессора — #if defined(POSIX_MADV_NORMAL)
813     Ветка mode_padv
815       Записывает в ret значение posix_madvise(this->priv_map_address(), this->priv_map_size(), unix_advice)
816       Ветка препроцессора — #ifdef __CYGWIN__
818         Если (ret == EINVAL)
819           Записывает в ret значение 0
821       Возвращает 0 == ret
824   Ветка препроцессора — #if defined(MADV_NORMAL)
825     Ветка mode_madv
826       Возвращает 0 == madvise( #if defined(BOOST_INTERPROCESS_MADVISE_USES_CADDR_T) (caddr_t)
830   Операция — this->priv_map_address(), this->priv_map_size(), unix_advice
831   Операция — #endif
832   Ветка default
833     Возвращает false
```

<a id="sym-1671137"></a>

## boost::interprocess::mapped_region::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 837 · function

```
void boost::interprocess::mapped_region::priv_close()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS) → #else //#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 837–851

```
839 Если (m_base != 0)
840   Ветка препроцессора — #ifdef BOOST_INTERPROCESS_XSI_SHARED_MEMORY_OBJECTS
841     Если (m_is_xsi)
842       Объявляет — int ret = ::shmdt(m_base);
843       Вызывает BOOST_ASSERT(ret == 0)
844       Операция — (void)ret
845       Завершает вызов без значения
848   Вызывает munmap(this->priv_map_address(), this->priv_map_size())
849   Записывает в m_base значение 0
```

<a id="sym-1671138"></a>

## boost::interprocess::mapped_region::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 853 · function

```
void boost::interprocess::mapped_region::dont_close_on_destruction()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_MAPPED_REGION_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if defined (BOOST_INTERPROCESS_WINDOWS) → #else //#if defined (BOOST_INTERPROCESS_WINDOWS)
```

Выполняет присваивание m_base из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 853–854

```
854 Записывает в m_base значение 0
```

<a id="sym-1671139"></a>

## boost::interprocess::mapped_region::get_page_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 862 · function

```
std::size_t boost::interprocess::mapped_region::get_page_size()
```

AST · строки 862–868

```
864 Если (!page_size_holder<0>::PageSize)
865   Возвращает page_size_holder<0>::get_page_size()
866 Иначе
867   Возвращает page_size_holder<0>::PageSize
```

<a id="sym-1671140"></a>

## boost::interprocess::mapped_region::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 870 · function

```
void boost::interprocess::mapped_region::swap(mapped_region & other)
```

AST · строки 870–881

```
872 Вызывает ::boost::adl_move_swap(this->m_base, other.m_base)
873 Вызывает ::boost::adl_move_swap(this->m_size, other.m_size)
874 Вызывает ::boost::adl_move_swap(this->m_page_offset, other.m_page_offset)
875 Вызывает ::boost::adl_move_swap(this->m_mode, other.m_mode)
876 Ветка препроцессора — #if defined (BOOST_INTERPROCESS_WINDOWS)
877   Вызывает ::boost::adl_move_swap(this->m_file_or_mapping_hnd, other.m_file_or_mapping_hnd)
878   Ветка препроцессора — #else
879     Вызывает ::boost::adl_move_swap(this->m_is_xsi, other.m_is_xsi)
```

<a id="sym-1671141"></a>

## boost::interprocess::null_mapped_region_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 886 · function

```
bool boost::interprocess::null_mapped_region_function::operator ()(void *,std::size_t,bool) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 886–887

```
887 Возвращает true
```

<a id="sym-1671142"></a>

## boost::interprocess::null_mapped_region_function::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 889 · function

```
std::size_t boost::interprocess::null_mapped_region_function::get_min_size()
```

AST · строки 889–890

```
890 Возвращает 0
```

<a id="sym-1671143"></a>

## boost::interprocess::mapped_region::destroy_syncs_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mapped_region.hpp, строка 915 · function

```
void boost::interprocess::mapped_region::destroy_syncs_in_range(const void * addr,std::size_t size)
```

AST · строки 915–920

```
917 Объявляет — ipcdetail::sync_handles &handles = ipcdetail::windows_intermodule_singleton<ipcdetail::sync_handles>::get();
919 Вызывает handles.destroy_syncs_in_range(addr, size)
```

<a id="sym-1671144"></a>

## boost::interprocess::ipcdetail::basic_multiallocation_chain::basic_multiallocation_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 60 · function

```
boost::interprocess::ipcdetail::basic_multiallocation_chain::basic_multiallocation_chain()
```

AST · строки 60–62

```
61 Инициализирует — : base_t()
62 Пустое тело функции.
```

<a id="sym-1671145"></a>

## boost::interprocess::ipcdetail::basic_multiallocation_chain::basic_multiallocation_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 64 · function

```
boost::interprocess::ipcdetail::basic_multiallocation_chain::basic_multiallocation_chain(BOOST_RV_REF (basic_multiallocation_chain)other)
```

Границы Ctags · строки 64–66

```
66 Пустое тело функции.
```

<a id="sym-1671146"></a>

## boost::interprocess::ipcdetail::basic_multiallocation_chain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 68 · function

```
basic_multiallocation_chain & boost::interprocess::ipcdetail::basic_multiallocation_chain::operator =(BOOST_RV_REF (basic_multiallocation_chain)other)
```

Границы Ctags с фрагментами · строки 68–72

```
70 Вызывает this->base_t::operator=(::boost::move(static_cast<base_t&>(other))
71 Возвращает *this
```

<a id="sym-1671147"></a>

## boost::interprocess::ipcdetail::basic_multiallocation_chain::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 74 · function

```
void * boost::interprocess::ipcdetail::basic_multiallocation_chain::pop_front()
```

AST · строки 74–77

```
76 Возвращает boost::interprocess::ipcdetail::to_raw_pointer(this->base_t::pop_front())
```

<a id="sym-1671148"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::assert_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 99 · function

```
void boost::interprocess::ipcdetail::memory_algorithm_common::assert_alignment(const void * ptr)
```

AST · строки 99–100

```
100 Вызывает assert_alignment((std::size_t)ptr)
```

<a id="sym-1671149"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::assert_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 102 · function

```
void boost::interprocess::ipcdetail::memory_algorithm_common::assert_alignment(size_type uint_ptr)
```

AST · строки 102–106

```
104 Операция — (void)uint_ptr
105 Вызывает BOOST_ASSERT(uint_ptr % Alignment == 0)
```

<a id="sym-1671150"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::check_alignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 108 · function

```
bool boost::interprocess::ipcdetail::memory_algorithm_common::check_alignment(const void * ptr)
```

AST · строки 108–109

```
109 Возвращает (((std::size_t)ptr) % Alignment == 0)
```

<a id="sym-1671151"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::ceil_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 111 · function

```
size_type boost::interprocess::ipcdetail::memory_algorithm_common::ceil_units(size_type size)
```

AST · строки 111–112

```
112 Возвращает get_rounded_size(size, Alignment)/Alignment
```

<a id="sym-1671152"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::floor_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 114 · function

```
size_type boost::interprocess::ipcdetail::memory_algorithm_common::floor_units(size_type size)
```

AST · строки 114–115

```
115 Возвращает size/Alignment
```

<a id="sym-1671153"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::user_buffer_ceil_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 117 · function

```
size_type boost::interprocess::ipcdetail::memory_algorithm_common::user_buffer_ceil_units(size_type size)
```

AST · строки 117–122

```
119 Если (size <= UsableByPreviousChunk)
120   Возвращает 0
121 Возвращает ceil_units(size - UsableByPreviousChunk)
```

<a id="sym-1671154"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::multiple_of_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 124 · function

```
size_type boost::interprocess::ipcdetail::memory_algorithm_common::multiple_of_units(size_type size)
```

Возвращает результат get_rounded_size с аргументами size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–125

```
125 Возвращает get_rounded_size(size, Alignment)
```

<a id="sym-1671155"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 127 · function

```
void boost::interprocess::ipcdetail::memory_algorithm_common::allocate_many(MemoryAlgorithm * memory_algo,size_type elem_bytes,size_type n_elements,multiallocation_chain & chain)
```

Возвращает результат this_type::priv_allocate_many с аргументами memory_algo, &elem_bytes, n_elements, 0, chain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–131

```
130 Возвращает this_type::priv_allocate_many(memory_algo, &elem_bytes, n_elements, 0, chain)
```

<a id="sym-1671156"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 133 · function

```
void boost::interprocess::ipcdetail::memory_algorithm_common::deallocate_many(MemoryAlgorithm * memory_algo,multiallocation_chain & chain)
```

Возвращает результат this_type::priv_deallocate_many с аргументами memory_algo, chain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает this_type::priv_deallocate_many(memory_algo, chain)
```

<a id="sym-1671157"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::calculate_lcm_and_needs_backwards_lcmed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 138 · function

```
bool boost::interprocess::ipcdetail::memory_algorithm_common::calculate_lcm_and_needs_backwards_lcmed(size_type backwards_multiple,size_type received_size,size_type size_to_achieve,size_type & lcm_out,size_type & needs_backwards_lcmed_out)
```

AST · строки 138–231

```
143 Объявляет — size_type max = backwards_multiple;
144 Объявляет — size_type min = Alignment;
145 Объявляет — size_type needs_backwards;
146 Объявляет — size_type needs_backwards_lcmed;
147 Объявляет — size_type lcm_val;
148 Объявляет — size_type current_forward;
150 Если (max < min)
151   Объявляет — size_type tmp = min;
152   Записывает в min значение max
153   Записывает в max значение tmp
156 Если ((backwards_multiple & (backwards_multiple-1)) == 0)
157   Если (0 != (size_to_achieve & ((backwards_multiple-1))))
158     Возвращает false
161   Записывает в lcm_val значение max
165   Записывает в current_forward значение get_truncated_size_po2(received_size, backwards_multiple)
166   Записывает в needs_backwards значение size_to_achieve - current_forward
167   Вызывает BOOST_ASSERT((needs_backwards % backwards_multiple) == 0)
168   Записывает в needs_backwards_lcmed значение get_rounded_size_po2(needs_backwards, lcm_val)
169   Записывает в lcm_out значение lcm_val
170   Записывает в needs_backwards_lcmed_out значение needs_backwards_lcmed
171   Возвращает true
174 Иначе
174   Если ((backwards_multiple & (Alignment - 1u)) == 0)
175     Записывает в lcm_val значение backwards_multiple
176     Записывает в current_forward значение get_truncated_size(received_size, backwards_multiple)
178     Записывает в needs_backwards_lcmed значение needs_backwards = size_to_achieve - current_forward
179     Вызывает BOOST_ASSERT((needs_backwards_lcmed & (Alignment - 1u)) == 0)
180     Записывает в lcm_out значение lcm_val
181     Записывает в needs_backwards_lcmed_out значение needs_backwards_lcmed
182     Возвращает true
185   Иначе
185     Если ((backwards_multiple & ((Alignment/2u) - 1u)) == 0)
186       Записывает в lcm_val значение backwards_multiple*2u
187       Записывает в current_forward значение get_truncated_size(received_size, backwards_multiple)
188       Записывает в needs_backwards_lcmed значение needs_backwards = size_to_achieve - current_forward
189       Если (0 != (needs_backwards_lcmed & (Alignment-1)))
191         Обновляет needs_backwards_lcmed операцией += с backwards_multiple
192       Вызывает BOOST_ASSERT((needs_backwards_lcmed % lcm_val) == 0)
193       Записывает в lcm_out значение lcm_val
194       Записывает в needs_backwards_lcmed_out значение needs_backwards_lcmed
195       Возвращает true
198     Иначе
198       Если ((backwards_multiple & ((Alignment/4u) - 1u)) == 0)
199         Объявляет — size_type remainder;
200         Записывает в lcm_val значение backwards_multiple*4u
201         Записывает в current_forward значение get_truncated_size(received_size, backwards_multiple)
202         Записывает в needs_backwards_lcmed значение needs_backwards = size_to_achieve - current_forward
205         Если (0 != (remainder = ((needs_backwards_lcmed & (Alignment-1))>>(Alignment/8u))))
206           Если (backwards_multiple & Alignment/2u)
207             Обновляет needs_backwards_lcmed операцией += с (remainder)*backwards_multiple
209           Иначе
210             Обновляет needs_backwards_lcmed операцией += с (4-remainder)*backwards_multiple
213         Вызывает BOOST_ASSERT((needs_backwards_lcmed % lcm_val) == 0)
214         Записывает в lcm_out значение lcm_val
215         Записывает в needs_backwards_lcmed_out значение needs_backwards_lcmed
216         Возвращает true
218       Иначе
219         Записывает в lcm_val значение lcm(max, min)
224 Записывает в current_forward значение get_truncated_size(received_size, backwards_multiple)
225 Записывает в needs_backwards значение size_to_achieve - current_forward
226 Вызывает BOOST_ASSERT((needs_backwards % backwards_multiple) == 0)
227 Записывает в needs_backwards_lcmed значение get_rounded_size(needs_backwards, lcm_val)
228 Записывает в lcm_out значение lcm_val
229 Записывает в needs_backwards_lcmed_out значение needs_backwards_lcmed
230 Возвращает true
```

<a id="sym-1671158"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 233 · function

```
void boost::interprocess::ipcdetail::memory_algorithm_common::allocate_many(MemoryAlgorithm * memory_algo,const size_type * elem_sizes,size_type n_elements,size_type sizeof_element,multiallocation_chain & chain)
```

Передаёт управление this_type::priv_allocate_many с аргументами memory_algo, elem_sizes, n_elements, sizeof_element, chain. Сам вызов записан как отдельная инструкция.

AST · строки 233–241

```
240 Вызывает this_type::priv_allocate_many(memory_algo, elem_sizes, n_elements, sizeof_element, chain)
```

<a id="sym-1671159"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 243 · function

```
void * boost::interprocess::ipcdetail::memory_algorithm_common::allocate_aligned(MemoryAlgorithm * const memory_algo,const size_type nbytes,const size_type alignment)
```

AST · строки 243–391

```
248 Объявляет — const bool alignment_ok = (alignment & (alignment - 1u)) == 0;
249 Если (!alignment_ok)
251   Вызывает BOOST_ASSERT(alignment_ok)
252   Возвращает 0
255 Если (alignment <= Alignment)
256   Объявляет — size_type real_size = nbytes;
257   Объявляет — void *ignore_reuse = 0;
258   Возвращает memory_algo->priv_allocate (boost::interprocess::allocate_new, nbytes, real_size, ignore_reuse)
263 Объявляет — size_type needed_units = user_buffer_ceil_units(nbytes);
267 Обновляет needed_units операцией += с max_value(needed_units, BlockCtrlUnits - AllocatedCtrlUnits)
270 Обновляет needed_units операцией += с BlockCtrlUnits
272 Обновляет needed_units операцией += с (alignment - Alignment)/Alignment
275 Объявляет — const size_type request = needed_units*Alignment + UsableByPreviousChunk;
278 Объявляет — size_type real_size = request;
279 Объявляет — void *ignore_reuse = 0;
280 Объявляет — void *const buffer = memory_algo->priv_allocate(boost::interprocess::allocate_new, request, real_size, ignore_reuse);
281 Если (!buffer)
282   Возвращает 0
284 Иначе
284   Если ((((std::size_t)(buffer)) & (alignment-1)) == 0)
287     Объявляет — block_ctrl *const first = memory_algo->priv_get_block(buffer);
288     Объявляет — const size_type orig_first_units = first->m_size;
289     Объявляет — const size_type first_min_units = max_value(user_buffer_ceil_units(nbytes) + AllocatedCtrlUnits, size_type(BlockCtrlUnits));
292     Если (orig_first_units >= (first_min_units + BlockCtrlUnits))
293       Объявляет — block_ctrl *second = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(first) + Alignment*first_min_units);
296       Записывает в first->m_size значение first_min_units & block_ctrl::size_mask
297       Вызывает memory_algo->priv_mark_new_allocated_block(first)
300       Записывает в second->m_size значение (orig_first_units - first_min_units) & block_ctrl::size_mask
301       Вызывает memory_algo->priv_mark_new_allocated_block(second)
302       Вызывает memory_algo->priv_deallocate(memory_algo->priv_get_user_buffer(second))
304     Возвращает buffer
308 Объявляет — block_ctrl* const first = memory_algo->priv_get_block(buffer);
310 Вызывает BOOST_ASSERT(memory_algo->priv_is_allocated_block(first))
312 Вызывает BOOST_ASSERT(first->m_size >= (needed_units + AllocatedCtrlUnits))
314 Вызывает BOOST_ASSERT(first->m_size >= 2 * BlockCtrlUnits)
328 Объявляет — char *const usr_buf = reinterpret_cast<char*> (reinterpret_cast<std::size_t>(static_cast<char*>(buffer) + BlockCtrlBytes //Minimum to create a free block at the beginning + alignment - 1) & -alignment);
334 Вызывает BOOST_ASSERT(usr_buf <= (reinterpret_cast<char*>(first) + first->m_size*Alignment))
336 Вызывает BOOST_ASSERT((usr_buf + nbytes) <= (reinterpret_cast<char*>(first) + first->m_size*Alignment + UsableByPreviousChunk))
339 Объявляет — const size_type orig_first_units = first->m_size;
341 Объявляет — block_ctrl* const second = memory_algo->priv_get_block(usr_buf);
344 Объявляет — const size_type final_first_units = size_type(reinterpret_cast<char*>(second) - reinterpret_cast<char*>(first))/Alignment & block_ctrl::size_mask;
358 Объявляет — const size_type orig_second_units = orig_first_units - final_first_units;
359 Объявляет — const size_type second_min_units = max_value( size_type(BlockCtrlUnits) , user_buffer_ceil_units(nbytes) + AllocatedCtrlUnits );
363 Если (orig_second_units >= (second_min_units + BlockCtrlUnits))
365   Объявляет — block_ctrl *const third = ::new (reinterpret_cast<char*>(second) + Alignment*second_min_units, boost_container_new_t()) block_ctrl;
366   Записывает в second->m_size значение second_min_units & block_ctrl::size_mask
367   Записывает в third->m_size значение (orig_second_units - second->m_size) & block_ctrl::size_mask
368   Вызывает BOOST_ASSERT(third->m_size >= BlockCtrlUnits)
369   Вызывает memory_algo->priv_mark_new_allocated_block(second)
370   Вызывает memory_algo->priv_mark_new_allocated_block(third)
372   Вызывает memory_algo->priv_deallocate(memory_algo->priv_get_user_buffer(third))
374 Иначе
375   Записывает в second->m_size значение orig_second_units & block_ctrl::size_mask
376   Вызывает BOOST_ASSERT(second->m_size >= BlockCtrlUnits)
377   Вызывает memory_algo->priv_mark_new_allocated_block(second)
381 Записывает в first->m_size значение final_first_units & block_ctrl::size_mask
383 Вызывает memory_algo->priv_mark_new_allocated_block(first)
384 Вызывает memory_algo->priv_deallocate(memory_algo->priv_get_user_buffer(first))
387 Вызывает BOOST_ASSERT((reinterpret_cast<char*>(usr_buf) + nbytes) <= (reinterpret_cast<char*>(second) + second->m_size*Alignment + UsableByPreviousChunk))
389 Вызывает BOOST_ASSERT(0 == ((std::size_t)usr_buf & (alignment-1u)))
390 Возвращает usr_buf
```

<a id="sym-1671160"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::try_shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 393 · function

```
bool boost::interprocess::ipcdetail::memory_algorithm_common::try_shrink(MemoryAlgorithm * memory_algo,void * ptr,const size_type max_size,size_type & received_size)
```

AST · строки 393–447

```
397 Объявляет — size_type const preferred_size = received_size;
398 Операция — (void)memory_algo
400 Объявляет — block_ctrl *block = memory_algo->priv_get_block(ptr);
401 Объявляет — size_type old_block_units = (size_type)block->m_size;
404 Вызывает BOOST_ASSERT(memory_algo->priv_is_allocated_block(block))
407 Вызывает assert_alignment(ptr)
410 Записывает в received_size значение (old_block_units - AllocatedCtrlUnits)*Alignment + UsableByPreviousChunk
413 Объявляет — const size_type max_user_units = floor_units(max_size - UsableByPreviousChunk);
414 Объявляет — const size_type preferred_user_units = ceil_units(preferred_size - UsableByPreviousChunk);
417 Если (max_user_units < preferred_user_units)
418   Возвращает false
421 Объявляет — size_type old_user_units = old_block_units - AllocatedCtrlUnits;
423 Если (old_user_units < preferred_user_units)
424   Возвращает false
427 Если (old_user_units == preferred_user_units)
428   Возвращает true
430 Объявляет — size_type shrunk_user_units = ((BlockCtrlUnits - AllocatedCtrlUnits) >= preferred_user_units) ? (BlockCtrlUnits - AllocatedCtrlUnits) : preferred_user_units;
436 Если (max_user_units < shrunk_user_units)
437   Возвращает false
440 Если ((old_user_units - shrunk_user_units) < BlockCtrlUnits )
441   Возвращает false
445 Записывает в received_size значение shrunk_user_units*Alignment + UsableByPreviousChunk
446 Возвращает true
```

<a id="sym-1671161"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 449 · function

```
bool boost::interprocess::ipcdetail::memory_algorithm_common::shrink(MemoryAlgorithm * memory_algo,void * ptr,const size_type max_size,size_type & received_size)
```

AST · строки 449–481

```
453 Объявляет — size_type const preferred_size = received_size;
455 Объявляет — block_ctrl *block = memory_algo->priv_get_block(ptr);
456 Объявляет — size_type old_block_units = (size_type)block->m_size;
458 Если (!try_shrink(memory_algo, ptr, max_size, received_size))
459   Возвращает false
463 Если ((old_block_units - AllocatedCtrlUnits) == ceil_units(preferred_size - UsableByPreviousChunk))
464   Возвращает true
467 Записывает в block->m_size значение ((received_size-UsableByPreviousChunk)/Alignment + AllocatedCtrlUnits) & block_ctrl::size_mask
468 Вызывает BOOST_ASSERT(block->m_size >= BlockCtrlUnits)
471 Объявляет — block_ctrl *new_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(block) + block->m_size*Alignment);
475 Записывает в new_block->m_size значение (old_block_units - block->m_size) & block_ctrl::size_mask
476 Вызывает BOOST_ASSERT(new_block->m_size >= BlockCtrlUnits)
477 Вызывает memory_algo->priv_mark_new_allocated_block(block)
478 Вызывает memory_algo->priv_mark_new_allocated_block(new_block)
479 Вызывает memory_algo->priv_deallocate(memory_algo->priv_get_user_buffer(new_block))
480 Возвращает true
```

<a id="sym-1671162"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::priv_allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 484 · function

```
void boost::interprocess::ipcdetail::memory_algorithm_common::priv_allocate_many(MemoryAlgorithm * memory_algo,const size_type * elem_sizes,size_type n_elements,size_type sizeof_element,multiallocation_chain & chain)
```

AST · строки 484–607

```
495 Объявляет — size_type total_request_units = 0;
496 Объявляет — size_type elem_units = 0;
497 Объявляет — const size_type ptr_size_units = memory_algo->priv_get_total_units(sizeof(void_pointer));
498 Если (!sizeof_element)
499   Записывает в elem_units значение memory_algo->priv_get_total_units(*elem_sizes)
500   Записывает в elem_units значение ptr_size_units > elem_units ? ptr_size_units : elem_units
501   Записывает в total_request_units значение n_elements*elem_units
503 Иначе
504   Цикл — for(size_type i = 0; i < n_elements; ++i)
505     Если (multiplication_overflows(elem_sizes[i], sizeof_element))
506       Записывает в total_request_units значение 0
507       Выходит из ближайшего цикла или switch — break;
509     Записывает в elem_units значение memory_algo->priv_get_total_units(elem_sizes[i]*sizeof_element)
510     Записывает в elem_units значение ptr_size_units > elem_units ? ptr_size_units : elem_units
511     Если (sum_overflows(total_request_units, elem_units))
512       Записывает в total_request_units значение 0
513       Выходит из ближайшего цикла или switch — break;
515     Обновляет total_request_units операцией += с elem_units
519 Если (total_request_units && !multiplication_overflows(total_request_units, Alignment))
520   Объявляет — size_type low_idx = 0;
521   Цикл с условием — while(low_idx < n_elements)
522     Объявляет — size_type total_bytes = total_request_units*Alignment - AllocatedCtrlBytes + UsableByPreviousChunk;
523     Объявляет — size_type min_allocation = (!sizeof_element) ? elem_units : memory_algo->priv_get_total_units(elem_sizes[low_idx]*sizeof_element);
526     Записывает в min_allocation значение min_allocation*Alignment - AllocatedCtrlBytes + UsableByPreviousChunk
528     Объявляет — size_type received_size = total_bytes;
529     Объявляет — void *ignore_reuse = 0;
530     Объявляет — void *ret = memory_algo->priv_allocate (boost::interprocess::allocate_new, min_allocation, received_size, ignore_reuse);
532     Если (!ret)
533       Выходит из ближайшего цикла или switch — break;
536     Объявляет — block_ctrl *block = memory_algo->priv_get_block(ret);
537     Объявляет — size_type received_units = (size_type)block->m_size;
538     Объявляет — char *block_address = reinterpret_cast<char*>(block);
540     Объявляет — size_type total_used_units = 0;
541     Цикл с условием — while(total_used_units < received_units)
542       Если (sizeof_element)
543         Записывает в elem_units значение memory_algo->priv_get_total_units(elem_sizes[low_idx]*sizeof_element)
544         Записывает в elem_units значение ptr_size_units > elem_units ? ptr_size_units : elem_units
546       Если (total_used_units + elem_units > received_units)
547         Выходит из ближайшего цикла или switch — break;
548       Обновляет total_request_units операцией -= с elem_units
550       Объявляет — block_ctrl *new_block = move_detail::force_ptr<block_ctrl*>(block_address);
551       Вызывает assert_alignment(new_block)
554       Если ((low_idx + 1) == n_elements || (total_used_units + elem_units + ((!sizeof_element) ? elem_units : max_value(memory_algo->priv_get_total_units(elem_sizes[low_idx+1]*sizeof_element), ptr_size_units)) > received_units))
561         Записывает в new_block->m_size значение (received_units - total_used_units) & block_ctrl::size_mask
562         Вызывает memory_algo->priv_mark_new_allocated_block(new_block)
566         Если ((received_units - total_used_units) >= (elem_units + MemoryAlgorithm::BlockCtrlUnits))
567           Объявляет — size_type shrunk_request = elem_units*Alignment - AllocatedCtrlBytes + UsableByPreviousChunk;
568           Объявляет — size_type shrunk_received = shrunk_request;
569           Объявляет — bool shrink_ok = shrink (memory_algo ,memory_algo->priv_get_user_buffer(new_block) ,shrunk_request ,shrunk_received);
574           Операция — (void)shrink_ok
576           Вызывает BOOST_ASSERT(shrink_ok)
578           Вызывает BOOST_ASSERT(shrunk_request == shrunk_received)
579           Вызывает BOOST_ASSERT(elem_units == ((shrunk_request-UsableByPreviousChunk)/Alignment + AllocatedCtrlUnits))
581           Вызывает BOOST_ASSERT(new_block->m_size == elem_units)
583           Записывает в received_units значение elem_units + total_used_units
586       Иначе
587         Записывает в new_block->m_size значение elem_units & block_ctrl::size_mask
588         Вызывает memory_algo->priv_mark_new_allocated_block(new_block)
591       Обновляет block_address операцией += с new_block->m_size*Alignment
592       Обновляет total_used_units операцией += с (size_type)new_block->m_size
594       Вызывает BOOST_ASSERT((new_block->m_size*Alignment - AllocatedCtrlUnits) >= sizeof(void_pointer))
595       Объявляет — void_pointer p = ::new(memory_algo->priv_get_user_buffer(new_block), boost_container_new_t())void_pointer(0);
596       Вызывает chain.push_back(p)
597       Операция — ++low_idx
600     Вызывает BOOST_ASSERT(total_used_units == received_units)
603   Если (low_idx != n_elements)
604     Вызывает priv_deallocate_many(memory_algo, chain)
```

<a id="sym-1671163"></a>

## boost::interprocess::ipcdetail::memory_algorithm_common::priv_deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/mem_algo_common.hpp, строка 609 · function

```
void boost::interprocess::ipcdetail::memory_algorithm_common::priv_deallocate_many(MemoryAlgorithm * memory_algo,multiallocation_chain & chain)
```

AST · строки 609–614

```
611 Цикл с условием — while(!chain.empty())
612   Вызывает memory_algo->priv_deallocate(to_raw_pointer(chain.pop_front()))
```

<a id="sym-1671164"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::simple_seq_fit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 62 · prototype

```
boost::interprocess::ipcdetail::simple_seq_fit_impl::simple_seq_fit_impl()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671165"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::simple_seq_fit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 63 · prototype

```
boost::interprocess::ipcdetail::simple_seq_fit_impl::simple_seq_fit_impl(const simple_seq_fit_impl &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671166"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 64 · prototype

```
simple_seq_fit_impl & boost::interprocess::ipcdetail::simple_seq_fit_impl::operator =(const simple_seq_fit_impl &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671167"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::block_ctrl::get_user_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 102 · function

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::block_ctrl::get_user_bytes() const
```

AST · строки 102–103

```
103 Возвращает this->m_size*Alignment - BlockCtrlBytes
```

<a id="sym-1671168"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::block_ctrl::get_total_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 105 · function

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::block_ctrl::get_total_bytes() const
```

AST · строки 105–106

```
106 Возвращает this->m_size*Alignment
```

<a id="sym-1671169"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::simple_seq_fit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 134 · prototype

```
boost::interprocess::ipcdetail::simple_seq_fit_impl::simple_seq_fit_impl(size_type size,size_type extra_hdr_bytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671206)

Комментарий исходника

```
!Constructor. "size" is the total size of the managed memory segment,
!"extra_hdr_bytes" indicates the extra bytes beginning in the sizeof(simple_seq_fit_impl)
!offset that the allocator should not use at all.
```

<a id="sym-1671170"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::~simple_seq_fit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 137 · prototype

```
boost::interprocess::ipcdetail::simple_seq_fit_impl::~simple_seq_fit_impl()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671207)

Комментарий исходника

```
!Destructor
```

<a id="sym-1671171"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 140 · prototype

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::get_min_size(size_type extra_hdr_bytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671216)

Комментарий исходника

```
!Obtains the minimum size needed by the algorithm
```

<a id="sym-1671172"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 145 · prototype

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate(size_type nbytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671220)

Комментарий исходника

```
!Allocates bytes, returns 0 if there is not more memory
```

<a id="sym-1671173"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 150 · prototype

```
T * boost::interprocess::ipcdetail::simple_seq_fit_impl::allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,T * & reuse)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671222)

<a id="sym-1671174"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::raw_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 153 · prototype

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::raw_allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type sizeof_object=1)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671223)

<a id="sym-1671175"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 158 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate_many(size_type elem_bytes,size_type num_elements,multiallocation_chain & chain)
```

AST · строки 158–164

```
161 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
163 Вызывает algo_impl_t::allocate_many(this, elem_bytes, num_elements, chain)
```

<a id="sym-1671176"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 168 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate_many(const size_type * elem_sizes,size_type n_elements,size_type sizeof_element,multiallocation_chain & chain)
```

AST · строки 168–174

```
171 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
173 Вызывает algo_impl_t::allocate_many(this, elem_sizes, n_elements, sizeof_element, chain)
```

<a id="sym-1671177"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 178 · prototype

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::deallocate_many(multiallocation_chain & chain)
```

Комментарий исходника

```
!Multiple element deallocation
!Experimental. Dont' use
```

<a id="sym-1671178"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 183 · prototype

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::deallocate(void * addr)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671235)

Комментарий исходника

```
!Deallocates previously allocated bytes
```

<a id="sym-1671179"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 186 · prototype

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::get_size() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671214)

Комментарий исходника

```
!Returns the size of the memory segment
```

<a id="sym-1671180"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::get_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 189 · prototype

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::get_free_memory() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671215)

Комментарий исходника

```
!Returns the number of free bytes of the memory segment
```

<a id="sym-1671181"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 192 · prototype

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::grow(size_type extra_size)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671208)

Комментарий исходника

```
!Increases managed memory in extra_size bytes more
```

<a id="sym-1671182"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 195 · prototype

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::shrink_to_fit()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671209)

Комментарий исходника

```
!Decreases managed memory as much as possible
```

<a id="sym-1671183"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::all_memory_deallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 198 · prototype

```
bool boost::interprocess::ipcdetail::simple_seq_fit_impl::all_memory_deallocated()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671217)

Комментарий исходника

```
!Returns true if all allocated memory has been deallocated
```

<a id="sym-1671184"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::check_sanity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 201 · prototype

```
bool boost::interprocess::ipcdetail::simple_seq_fit_impl::check_sanity()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671219)

Комментарий исходника

```
!Makes an internal sanity check and returns true if success
```

<a id="sym-1671185"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::zero_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 205 · prototype

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::zero_free_memory()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671218)

Комментарий исходника

```
!Initializes to zero all the memory that's not in use.
!This function is normally used for security reasons.
```

<a id="sym-1671186"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 208 · prototype

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::size(const void * ptr) const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671225)

Комментарий исходника

```
!Returns the size of the buffer previously allocated pointed by ptr
```

<a id="sym-1671187"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 212 · prototype

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate_aligned(size_type nbytes,size_type alignment)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671221)

Комментарий исходника

```
!Allocates aligned bytes, returns 0 if there is not more memory.
!Alignment must be power of 2
```

<a id="sym-1671188"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_user_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 217 · prototype

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_user_buffer(const block_ctrl * block)
```

Комментарий исходника

```
!Obtains the pointer returned to the user from the block control
```

<a id="sym-1671189"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 220 · prototype

```
block_ctrl * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_block(const void * ptr)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671211)

Комментарий исходника

```
!Obtains the block control structure of the user buffer
```

<a id="sym-1671190"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 223 · prototype

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_allocate(boost::interprocess::allocation_type command,size_type min_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671229)

Комментарий исходника

```
!Real allocation algorithm with min allocation option
```

<a id="sym-1671191"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 227 · prototype

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_allocation_command(boost::interprocess::allocation_type command,size_type min_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type sizeof_object)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671224)

<a id="sym-1671192"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_total_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 235 · prototype

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_total_units(size_type userbytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671228)

Комментарий исходника

```
!Returns the number of total units that a user buffer
!of "userbytes" bytes really occupies (including header)
```

<a id="sym-1671193"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_first_block_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 237 · prototype

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_first_block_offset(const void * this_ptr,size_type extra_hdr_bytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671204)

<a id="sym-1671194"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_block_end_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 238 · prototype

```
size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_block_end_offset() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671205)

<a id="sym-1671195"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_next_block_if_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 242 · prototype

```
block_ctrl * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_next_block_if_free(block_ctrl * ptr)
```

Комментарий исходника

```
!Returns next block if it's free.
!Returns 0 if next block is not free.
```

<a id="sym-1671196"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_is_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 245 · prototype

```
bool boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_is_allocated_block(block_ctrl * ptr)
```

Комментарий исходника

```
!Check if this block is free (not allocated)
```

<a id="sym-1671197"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_prev_block_if_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 249 · prototype

```
std::pair<block_ctrl *,block_ctrl * > boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_prev_block_if_free(block_ctrl * ptr)
```

Комментарий исходника

```
!Returns previous block's if it's free.
!Returns 0 if previous block is not free.
```

<a id="sym-1671198"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 252 · prototype

```
bool boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_expand(void * ptr,size_type min_size,size_type & prefer_in_recvd_out_size)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671233)

Комментарий исходника

```
!Real expand function implementation
```

<a id="sym-1671199"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_expand_both_sides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 255 · prototype

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_expand_both_sides(boost::interprocess::allocation_type command,size_type min_size,size_type & prefer_in_recvd_out_size,void * reuse_ptr,bool only_preferred_backwards)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671226)

Комментарий исходника

```
!Real expand to both sides implementation
```

<a id="sym-1671200"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_check_and_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 265 · prototype

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_check_and_allocate(size_type units,block_ctrl * prev,block_ctrl * block,size_type & received_size)
```

Комментарий исходника

```
!Checks if block has enough memory and splits/unlinks the block
!returning the address to the users
```

<a id="sym-1671201"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 270 · prototype

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_deallocate(void * addr)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671236)

Комментарий исходника

```
!Real deallocation algorithm
```

<a id="sym-1671202"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 273 · prototype

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_add_segment(void * addr,size_type size)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671213)

Комментарий исходника

```
!Makes a new memory portion available for allocation
```

<a id="sym-1671203"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_mark_new_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 275 · prototype

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_mark_new_allocated_block(block_ctrl * block)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671210)

<a id="sym-1671204"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_first_block_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 294 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_first_block_offset(const void * this_ptr,size_type extra_hdr_bytes)
```

AST · строки 294–305

```
297 Объявляет — size_type uint_this = (std::size_t)this_ptr;
298 Объявляет — size_type uint_aligned_this = uint_this/Alignment*Alignment;
299 Объявляет — size_type this_disalignment = (uint_this - uint_aligned_this);
300 Объявляет — size_type block1_off = ipcdetail::get_rounded_size(sizeof(simple_seq_fit_impl) + extra_hdr_bytes + this_disalignment, Alignment) - this_disalignment;
303 Вызывает algo_impl_t::assert_alignment(this_disalignment + block1_off)
304 Возвращает block1_off
```

<a id="sym-1671205"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_block_end_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 310 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_block_end_offset() const
```

AST · строки 310–321

```
313 Объявляет — size_type uint_this = (std::size_t)this;
314 Объявляет — size_type uint_aligned_this = uint_this/Alignment*Alignment;
315 Объявляет — size_type this_disalignment = (uint_this - uint_aligned_this);
316 Объявляет — size_type old_end = ipcdetail::get_truncated_size(m_header.m_size + this_disalignment, Alignment) - this_disalignment;
319 Вызывает algo_impl_t::assert_alignment(old_end + this_disalignment)
320 Возвращает old_end
```

<a id="sym-1671206"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::simple_seq_fit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 325 · function

```
boost::interprocess::ipcdetail::simple_seq_fit_impl::simple_seq_fit_impl(size_type segment_size,size_type extra_hdr_bytes)
```

AST · строки 325–340

```
328 Записывает в m_header.m_allocated значение 0
329 Записывает в m_header.m_size значение segment_size
330 Записывает в m_header.m_extra_hdr_bytes значение extra_hdr_bytes
333 Объявляет — size_type block1_off = priv_first_block_offset(this, extra_hdr_bytes);
335 Записывает в m_header.m_root.m_next значение move_detail::force_ptr<block_ctrl*> ((reinterpret_cast<char*>(this) + block1_off))
337 Вызывает algo_impl_t::assert_alignment(ipcdetail::to_raw_pointer(m_header.m_root.m_next))
338 Записывает в m_header.m_root.m_next->m_size значение (segment_size - block1_off)/Alignment
339 Записывает в m_header.m_root.m_next->m_next значение &m_header.m_root
```

<a id="sym-1671207"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::~simple_seq_fit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 343 · function

```
boost::interprocess::ipcdetail::simple_seq_fit_impl::~simple_seq_fit_impl()
```

AST · строки 343–348

```
344 Пустое тело функции.
```

<a id="sym-1671208"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 351 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::grow(size_type extra_size)
```

AST · строки 351–374

```
354 Объявляет — size_type old_end = this->priv_block_end_offset();
357 Обновляет m_header.m_size операцией += с extra_size
360 Если ((m_header.m_size - old_end) < BlockCtrlBytes)
361   Завершает вызов без значения
366 Объявляет — block_ctrl *new_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(this) + old_end);
369 Вызывает algo_impl_t::assert_alignment(new_block)
370 Записывает в new_block->m_next значение 0
371 Записывает в new_block->m_size значение (m_header.m_size - old_end)/Alignment
372 Обновляет m_header.m_allocated операцией += с new_block->m_size*Alignment
373 Вызывает this->priv_deallocate(priv_get_user_buffer(new_block))
```

<a id="sym-1671209"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 377 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::shrink_to_fit()
```

AST · строки 377–430

```
380 Объявляет — block_ctrl *prev = &m_header.m_root;
381 Объявляет — block_ctrl *last = &m_header.m_root;
382 Объявляет — block_ctrl *block = ipcdetail::to_raw_pointer(last->m_next);
383 Объявляет — block_ctrl *root = &m_header.m_root;
386 Если (block == root)
386   Завершает вызов без значения
389 Цикл с условием — while(block != root)
390   Записывает в prev значение last
391   Записывает в last значение block
392   Записывает в block значение ipcdetail::to_raw_pointer(block->m_next)
395 Объявляет — char *last_free_end_address = reinterpret_cast<char*>(last) + last->m_size*Alignment;
396 Если (last_free_end_address != (reinterpret_cast<char*>(this) + priv_block_end_offset()))
399   Завершает вызов без значения
403 Объявляет — void *unique_block = 0;
404 Если (!m_header.m_allocated)
405   Вызывает BOOST_ASSERT(prev == root)
406   Объявляет — size_type ignore_recvd = 0;
407   Объявляет — void *ignore_reuse = 0;
408   Записывает в unique_block значение priv_allocate(boost::interprocess::allocate_new, 0, ignore_recvd, ignore_reuse)
409   Если (!unique_block)
410     Завершает вызов без значения
411   Записывает в last значение ipcdetail::to_raw_pointer(m_header.m_root.m_next)
412   Вызывает BOOST_ASSERT(last_free_end_address == (reinterpret_cast<char*>(last) + last->m_size*Alignment))
414 Объявляет — size_type last_units = last->m_size;
416 Объявляет — size_type received_size;
417 Объявляет — void *addr = priv_check_and_allocate(last_units, prev, last, received_size);
418 Операция — (void)addr
419 Вызывает BOOST_ASSERT(addr)
420 Вызывает BOOST_ASSERT(received_size == last_units*Alignment - AllocatedCtrlBytes)
423 Обновляет m_header.m_size операцией /= с Alignment
424 Обновляет m_header.m_size операцией -= с last->m_size
425 Обновляет m_header.m_size операцией *= с Alignment
426 Обновляет m_header.m_allocated операцией -= с last->m_size*Alignment
428 Если (unique_block)
429   Вызывает priv_deallocate(unique_block)
```

<a id="sym-1671210"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_mark_new_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 434 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_mark_new_allocated_block(block_ctrl * new_block)
```

Выполняет присваивание new_block->m_next из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–437

```
436 Записывает в new_block->m_next значение 0
```

<a id="sym-1671211"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 442 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_block(const void * ptr)
```

AST · строки 442–446

```
444 Возвращает const_cast<block_ctrl*>(move_detail::force_ptr<const block_ctrl*> (reinterpret_cast<const char*>(ptr) - AllocatedCtrlBytes))
```

<a id="sym-1671212"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_user_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 451 · function

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_user_buffer(const typename simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * block)
```

AST · строки 451–454

```
453 Возвращает const_cast<char*>(reinterpret_cast<const char*>(block) + AllocatedCtrlBytes)
```

<a id="sym-1671213"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 457 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_add_segment(void * addr,size_type segment_size)
```

AST · строки 457–472

```
459 Вызывает algo_impl_t::assert_alignment(addr)
461 Вызывает BOOST_ASSERT(!(segment_size < BlockCtrlBytes))
462 Если (segment_size < BlockCtrlBytes)
463   Завершает вызов без значения
465 Объявляет — block_ctrl *new_block = static_cast<block_ctrl *>(addr);
466 Записывает в new_block->m_size значение segment_size/Alignment
467 Записывает в new_block->m_next значение 0
469 Обновляет m_header.m_allocated операцией += с new_block->m_size*Alignment
471 Вызывает this->priv_deallocate(priv_get_user_buffer(new_block))
```

<a id="sym-1671214"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 476 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::get_size() const
```

AST · строки 476–477

```
477 Возвращает m_header.m_size
```

<a id="sym-1671215"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::get_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 481 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::get_free_memory() const
```

AST · строки 481–485

```
483 Возвращает m_header.m_size - m_header.m_allocated - algo_impl_t::multiple_of_units(sizeof(*this) + m_header.m_extra_hdr_bytes)
```

<a id="sym-1671216"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 490 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::get_min_size(size_type extra_hdr_bytes)
```

AST · строки 490–495

```
492 Возвращает ipcdetail::get_rounded_size((size_type)sizeof(simple_seq_fit_impl),Alignment) + ipcdetail::get_rounded_size(extra_hdr_bytes,Alignment) + BlockCtrlBytes
```

<a id="sym-1671217"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::all_memory_deallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 499 · function

```
bool boost::interprocess::ipcdetail::simple_seq_fit_impl::all_memory_deallocated()
```

AST · строки 499–506

```
502 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
504 Возвращает m_header.m_allocated == 0 && ipcdetail::to_raw_pointer(m_header.m_root.m_next->m_next) == &m_header.m_root
```

<a id="sym-1671218"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::zero_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 509 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::zero_free_memory()
```

AST · строки 509–525

```
512 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
514 Объявляет — block_ctrl *block = ipcdetail::to_raw_pointer(m_header.m_root.m_next);
517 Тело цикла — do
519   Вызывает std::memset( priv_get_user_buffer(block) , 0 , block->get_user_bytes())
522   Записывает в block значение ipcdetail::to_raw_pointer(block->m_next)
517 Условие продолжения — (block != &m_header.m_root)
```

<a id="sym-1671219"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::check_sanity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 529 · function

```
bool boost::interprocess::ipcdetail::simple_seq_fit_impl::check_sanity()
```

AST · строки 529–562

```
532 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
534 Объявляет — block_ctrl *block = ipcdetail::to_raw_pointer(m_header.m_root.m_next);
536 Объявляет — size_type free_memory = 0;
539 Цикл с условием — while(block != &m_header.m_root)
540   Вызывает algo_impl_t::assert_alignment(block)
541   Если (!algo_impl_t::check_alignment(block))
542     Возвращает false
544   Объявляет — block_ctrl *next = ipcdetail::to_raw_pointer(block->m_next);
545   Если (!next)
546     Возвращает false
548   Обновляет free_memory операцией += с block->m_size*Alignment
549   Записывает в block значение next
553 Если (m_header.m_allocated > m_header.m_size)
554   Возвращает false
558 Если (free_memory > m_header.m_size)
559   Возвращает false
561 Возвращает true
```

<a id="sym-1671220"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 566 · function

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate(size_type nbytes)
```

AST · строки 566–574

```
569 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
571 Объявляет — size_type ignore_recvd = nbytes;
572 Объявляет — void *ignore_reuse = 0;
573 Возвращает priv_allocate(boost::interprocess::allocate_new, nbytes, ignore_recvd, ignore_reuse)
```

<a id="sym-1671221"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 578 · function

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::allocate_aligned(size_type nbytes,size_type alignment)
```

AST · строки 578–585

```
581 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
583 Возвращает algo_impl_t:: allocate_aligned(this, nbytes, alignment)
```

<a id="sym-1671222"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 590 · function

```
T * boost::interprocess::ipcdetail::simple_seq_fit_impl::allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,T * & reuse_ptr)
```

AST · строки 590–599

```
593 Объявляет — void *raw_reuse = reuse_ptr;
594 Объявляет — void * const ret = priv_allocation_command (command, limit_size, prefer_in_recvd_out_size, raw_reuse, sizeof(T));
596 Вызывает BOOST_ASSERT(0 == ((std::size_t)ret % ::boost::container::dtl::alignment_of<T>::value))
597 Записывает в reuse_ptr значение static_cast<T*>(raw_reuse)
598 Возвращает static_cast<T*>(ret)
```

<a id="sym-1671223"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::raw_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 603 · function

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::raw_allocation_command(boost::interprocess::allocation_type command,size_type limit_objects,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type sizeof_object)
```

AST · строки 603–622

```
606 Объявляет — size_type const preferred_objects = prefer_in_recvd_out_size;
607 Если (!sizeof_object)
608   Возвращает reuse_ptr = 0, static_cast<void*>(0)
610 Если (command & boost::interprocess::try_shrink_in_place)
611   Если (!reuse_ptr)
611     Возвращает static_cast<void*>(0)
612   Записывает в prefer_in_recvd_out_size значение preferred_objects*sizeof_object
613   Объявляет — bool success = algo_impl_t::try_shrink ( this, reuse_ptr, limit_objects*sizeof_object, prefer_in_recvd_out_size);
615   Обновляет prefer_in_recvd_out_size операцией /= с sizeof_object
616   Возвращает success ? reuse_ptr : 0
618 Иначе
619   Возвращает priv_allocation_command (command, limit_objects, prefer_in_recvd_out_size, reuse_ptr, sizeof_object)
```

<a id="sym-1671224"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 626 · function

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type sizeof_object)
```

AST · строки 626–650

```
629 Объявляет — size_type const preferred_size = prefer_in_recvd_out_size;
630 Обновляет command операцией &= с ~boost::interprocess::expand_bwd
631 Если (!command)
632   Возвращает reuse_ptr = 0, static_cast<void*>(0)
635 Объявляет — size_type max_count = m_header.m_size/sizeof_object;
636 Если (limit_size > max_count || preferred_size > max_count)
637   Возвращает reuse_ptr = 0, static_cast<void*>(0)
639 Объявляет — size_type l_size = limit_size*sizeof_object;
640 Объявляет — size_type r_size = preferred_size*sizeof_object;
641 Объявляет — void *ret = 0;
644 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
646 Записывает в ret значение priv_allocate(command, l_size, r_size, reuse_ptr)
648 Записывает в prefer_in_recvd_out_size значение r_size/sizeof_object
649 Возвращает ret
```

<a id="sym-1671225"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 654 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::size(const void * ptr) const
```

AST · строки 654–661

```
659 Объявляет — const block_ctrl *block = static_cast<const block_ctrl*>(priv_get_block(ptr));
660 Возвращает block->get_user_bytes()
```

<a id="sym-1671226"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_expand_both_sides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 665 · function

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_expand_both_sides(boost::interprocess::allocation_type command,size_type min_size,size_type & prefer_in_recvd_out_size,void * reuse_ptr,bool only_preferred_backwards)
```

AST · строки 665–740

```
671 Объявляет — size_type const preferred_size = prefer_in_recvd_out_size;
672 Операция — typedef std::pair<block_ctrl *, block_ctrl *> prev_block_t;
673 Объявляет — block_ctrl *reuse = priv_get_block(reuse_ptr);
674 Записывает в prefer_in_recvd_out_size значение 0
676 Если (this->size(reuse_ptr) > min_size)
677   Записывает в prefer_in_recvd_out_size значение this->size(reuse_ptr)
678   Возвращает reuse_ptr
681 Если (command & boost::interprocess::expand_fwd)
682   Если (priv_expand(reuse_ptr, min_size, prefer_in_recvd_out_size = preferred_size))
683     Возвращает reuse_ptr
685 Иначе
686   Записывает в prefer_in_recvd_out_size значение this->size(reuse_ptr)
688 Если (command & boost::interprocess::expand_bwd)
689   Объявляет — size_type extra_forward = !prefer_in_recvd_out_size ? 0 : prefer_in_recvd_out_size + BlockCtrlBytes;
690   Объявляет — prev_block_t prev_pair = priv_prev_block_if_free(reuse);
691   Объявляет — block_ctrl *prev = prev_pair.second;
692   Если (!prev)
693     Возвращает 0
696   Объявляет — size_type needs_backwards = ipcdetail::get_rounded_size(preferred_size - extra_forward, Alignment);
699   Если (!only_preferred_backwards)
700     Вызывает max_value(ipcdetail::get_rounded_size(min_size - extra_forward, Alignment) ,min_value(prev->get_user_bytes(), needs_backwards))
705   Если ((prev->get_user_bytes()) >= needs_backwards)
707     Если (!priv_expand(reuse_ptr, prefer_in_recvd_out_size, prefer_in_recvd_out_size))
708       Вызывает BOOST_ASSERT(0)
712     Если ((prev->get_user_bytes() - needs_backwards) > 2*BlockCtrlBytes)
713       Объявляет — block_ctrl *new_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(reuse) - needs_backwards - BlockCtrlBytes);
716       Записывает в new_block->m_next значение 0
717       Записывает в new_block->m_size значение BlockCtrlUnits + (needs_backwards + extra_forward)/Alignment
719       Записывает в prev->m_size значение (prev->get_total_bytes() - needs_backwards)/Alignment - BlockCtrlUnits
721       Записывает в prefer_in_recvd_out_size значение needs_backwards + extra_forward
722       Обновляет m_header.m_allocated операцией += с needs_backwards + BlockCtrlBytes
723       Возвращает priv_get_user_buffer(new_block)
725     Иначе
727       Объявляет — block_ctrl *prev_2_block = prev_pair.first;
729       Записывает в prefer_in_recvd_out_size значение extra_forward + prev->get_user_bytes()
730       Обновляет m_header.m_allocated операцией += с prev->get_total_bytes()
732       Записывает в prev_2_block->m_next значение prev->m_next
733       Записывает в prev->m_size значение reuse->m_size + prev->m_size
734       Записывает в prev->m_next значение 0
735       Вызывает priv_get_user_buffer(prev)
739 Возвращает 0
```

<a id="sym-1671227"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 744 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::deallocate_many(typename simple_seq_fit_impl<MutexFamily,VoidPointer>::multiallocation_chain & chain)
```

AST · строки 744–752

```
747 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
749 Цикл с условием — while(!chain.empty())
750   Вызывает this->priv_deallocate(to_raw_pointer(chain.pop_front()))
```

<a id="sym-1671228"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_total_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 757 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::size_type boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_get_total_units(size_type userbytes)
```

AST · строки 757–762

```
759 Объявляет — size_type s = ipcdetail::get_rounded_size(userbytes, Alignment)/Alignment;
760 Если (!s)
760   Операция — ++s
761 Возвращает BlockCtrlUnits + s
```

<a id="sym-1671229"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 766 · function

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_allocate(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr)
```

AST · строки 766–842

```
769 Объявляет — size_type const preferred_size = prefer_in_recvd_out_size;
770 Если (command & boost::interprocess::shrink_in_place)
771   Если (!reuse_ptr)
771     Возвращает static_cast<void*>(0)
772   Объявляет — bool success = algo_impl_t::shrink(this, reuse_ptr, limit_size, prefer_in_recvd_out_size);
773   Возвращает success ? reuse_ptr : 0
775 Записывает в prefer_in_recvd_out_size значение 0
777 Если (limit_size > preferred_size)
778   Возвращает reuse_ptr = 0, static_cast<void*>(0)
782 Объявляет — size_type nunits = ipcdetail::get_rounded_size(preferred_size, Alignment)/Alignment + BlockCtrlUnits;
785 Объявляет — block_ctrl *prev = &m_header.m_root;
786 Объявляет — block_ctrl *block = ipcdetail::to_raw_pointer(prev->m_next);
787 Объявляет — block_ctrl *root = &m_header.m_root;
788 Объявляет — block_ctrl *biggest_block = 0;
789 Объявляет — block_ctrl *prev_biggest_block = 0;
790 Объявляет — size_type biggest_size = 0;
793 Если (reuse_ptr && (command & (boost::interprocess::expand_fwd | boost::interprocess::expand_bwd)))
794   Объявляет — void *ret = priv_expand_both_sides(command, limit_size, prefer_in_recvd_out_size = preferred_size, reuse_ptr, true);
795   Если (ret)
796     Вызывает algo_impl_t::assert_alignment(ret)
797     Возвращает ret
801 Если (command & boost::interprocess::allocate_new)
802   Записывает в prefer_in_recvd_out_size значение 0
803   Цикл с условием — while(block != root)
805     Если (block->m_size > biggest_size)
806       Записывает в prev_biggest_block значение prev
807       Записывает в biggest_size значение block->m_size
808       Записывает в biggest_block значение block
810     Вызывает algo_impl_t::assert_alignment(block)
811     Объявляет — void *addr = this->priv_check_and_allocate(nunits, prev, block, prefer_in_recvd_out_size);
812     Если (addr)
813       Вызывает algo_impl_t::assert_alignment(addr)
814       Возвращает reuse_ptr = 0, addr
817     Записывает в prev значение block
818     Записывает в block значение ipcdetail::to_raw_pointer(block->m_next)
823   Если (biggest_block)
824     Объявляет — size_type limit_units = ipcdetail::get_rounded_size(limit_size, Alignment)/Alignment + BlockCtrlUnits;
825     Если (biggest_block->m_size < limit_units)
826       Возвращает reuse_ptr = 0, static_cast<void*>(0)
828     Объявляет — void *ret = this->priv_check_and_allocate (biggest_block->m_size, prev_biggest_block, biggest_block, prefer_in_recvd_out_size = biggest_block->m_size*Alignment - BlockCtrlUnits);
830     Вызывает BOOST_ASSERT(ret != 0)
831     Вызывает algo_impl_t::assert_alignment(ret)
832     Возвращает reuse_ptr = 0, ret
836 Если (reuse_ptr && (command & (boost::interprocess::expand_fwd | boost::interprocess::expand_bwd)))
837   Объявляет — void *ret = priv_expand_both_sides (command, limit_size, prefer_in_recvd_out_size = preferred_size, reuse_ptr, false);
838   Вызывает algo_impl_t::assert_alignment(ret)
839   Возвращает ret
841 Возвращает reuse_ptr = 0, static_cast<void*>(0)
```

<a id="sym-1671230"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_is_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 845 · function

```
bool boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_is_allocated_block(typename simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * block)
```

Результат определяет оператор == для левого операнда block->m_next и правого операнда 0.

AST · строки 845–847

```
847 Возвращает block->m_next == 0
```

<a id="sym-1671231"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_next_block_if_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 852 · function

```
simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_next_block_if_free(typename simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * ptr)
```

AST · строки 852–873

```
856 Объявляет — block_ctrl *next_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(ptr) + ptr->m_size*Alignment);
860 Объявляет — char *this_char_ptr = reinterpret_cast<char*>(this);
861 Объявляет — char *next_char_ptr = reinterpret_cast<char*>(next_block);
862 Объявляет — size_type distance = (size_type)(next_char_ptr - this_char_ptr)/Alignment;
864 Если (distance >= (m_header.m_size/Alignment))
866   Возвращает 0
869 Если (!next_block->m_next)
870   Возвращает 0
872 Возвращает next_block
```

<a id="sym-1671232"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_prev_block_if_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 880 · function

```
std::pair<typename simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl *,typename simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * > boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_prev_block_if_free(typename simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * ptr)
```

AST · строки 880–909

```
883 Операция — typedef std::pair<block_ctrl *, block_ctrl *> prev_pair_t;
885 Объявляет — block_ctrl *root = &m_header.m_root;
886 Объявляет — block_ctrl *prev_2_block = root;
887 Объявляет — block_ctrl *prev_block = ipcdetail::to_raw_pointer(root->m_next);
889 Цикл с условием — while((reinterpret_cast<char*>(prev_block) + prev_block->m_size*Alignment) != reinterpret_cast<char*>(ptr) && prev_block != root)
892   Записывает в prev_2_block значение prev_block
893   Записывает в prev_block значение ipcdetail::to_raw_pointer(prev_block->m_next)
896 Если (prev_block == root || !prev_block->m_next)
897   Возвращает prev_pair_t(static_cast<block_ctrl*>(0), static_cast<block_ctrl*>(0))
900 Объявляет — char *this_char_ptr = reinterpret_cast<char*>(this);
901 Объявляет — char *prev_char_ptr = reinterpret_cast<char*>(prev_block);
902 Объявляет — size_type distance = (size_type)(prev_char_ptr - this_char_ptr)/Alignment;
904 Если (distance >= (m_header.m_size/Alignment))
906   Возвращает prev_pair_t(static_cast<block_ctrl*>(0), static_cast<block_ctrl*>(0))
908 Возвращает prev_pair_t(prev_2_block, prev_block)
```

<a id="sym-1671233"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 914 · function

```
bool boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_expand(void * ptr,size_type min_size,size_type & received_size)
```

AST · строки 914–982

```
916 Объявляет — size_type preferred_size = received_size;
918 Объявляет — block_ctrl *block = move_detail::force_ptr<block_ctrl*>(priv_get_block(ptr));
919 Объявляет — size_type old_block_size = block->m_size;
922 Вызывает BOOST_ASSERT(block->m_next == 0)
925 Записывает в received_size значение old_block_size*Alignment - BlockCtrlBytes
928 Записывает в min_size значение ipcdetail::get_rounded_size(min_size, Alignment)/Alignment
929 Записывает в preferred_size значение ipcdetail::get_rounded_size(preferred_size, Alignment)/Alignment
932 Если (min_size > preferred_size)
933   Возвращает false
935 Объявляет — size_type data_size = old_block_size - BlockCtrlUnits;
937 Если (data_size >= min_size)
938   Возвращает true
940 Объявляет — block_ctrl *next_block = priv_next_block_if_free(block);
941 Если (!next_block)
942   Возвращает false
946 Объявляет — size_type merged_size = old_block_size + next_block->m_size;
949 Записывает в received_size значение merged_size*Alignment - BlockCtrlBytes
951 Если (merged_size < (min_size + BlockCtrlUnits))
952   Возвращает false
956 Записывает в block->m_next значение next_block->m_next
957 Записывает в block->m_size значение merged_size
960 Объявляет — block_ctrl *prev = &m_header.m_root;
961 Цикл с условием — while(ipcdetail::to_raw_pointer(prev->m_next) != next_block)
962   Записывает в prev значение ipcdetail::to_raw_pointer(prev->m_next)
967 Обновляет m_header.m_allocated операцией -= с old_block_size*Alignment
968 Записывает в prev->m_next значение block
971 Обновляет preferred_size операцией += с BlockCtrlUnits
972 Объявляет — size_type nunits = preferred_size < merged_size ? preferred_size : merged_size;
975 Если (!this->priv_check_and_allocate (nunits, prev, block, received_size))
978   Вызывает BOOST_ASSERT(0)
979   Возвращает false
981 Возвращает true
```

<a id="sym-1671234"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_check_and_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 985 · function

```
void * boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_check_and_allocate(size_type nunits,typename simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * prev,typename simple_seq_fit_impl<MutexFamily,VoidPointer>::block_ctrl * block,size_type & received_size)
```

AST · строки 985–1027

```
991 Объявляет — size_type upper_nunits = nunits + BlockCtrlUnits;
992 Объявляет — bool found = false;
994 Если (block->m_size > upper_nunits)
998   Объявляет — size_type total_size = block->m_size;
999   Записывает в block->m_size значение nunits
1001   Объявляет — block_ctrl *new_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(block) + Alignment*nunits);
1003   Записывает в new_block->m_size значение total_size - nunits
1004   Записывает в new_block->m_next значение block->m_next
1005   Записывает в prev->m_next значение new_block
1006   Записывает в found значение true
1008 Иначе
1008   Если (block->m_size >= nunits)
1011     Записывает в prev->m_next значение block->m_next
1012     Записывает в found значение true
1015 Если (found)
1018   Обновляет m_header.m_allocated операцией += с block->m_size*Alignment
1019   Записывает в received_size значение block->get_user_bytes()
1021   Записывает в block->m_next значение 0
1023   Вызывает algo_impl_t::assert_alignment(block)
1024   Возвращает priv_get_user_buffer(block)
1026 Возвращает 0
```

<a id="sym-1671235"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 1030 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::deallocate(void * addr)
```

AST · строки 1030–1037

```
1032 Если (!addr)
1032   Завершает вызов без значения
1034 Объявляет — boost::interprocess::scoped_lock<interprocess_mutex> guard(m_header);
1036 Возвращает this->priv_deallocate(addr)
```

<a id="sym-1671236"></a>

## boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/detail/simple_seq_fit_impl.hpp, строка 1040 · function

```
void boost::interprocess::ipcdetail::simple_seq_fit_impl::priv_deallocate(void * addr)
```

AST · строки 1040–1097

```
1042 Если (!addr)
1042   Завершает вызов без значения
1048 Объявляет — block_ctrl * prev = &m_header.m_root;
1049 Объявляет — block_ctrl * pos = ipcdetail::to_raw_pointer(m_header.m_root.m_next);
1050 Объявляет — block_ctrl * block = move_detail::force_ptr<block_ctrl*>(priv_get_block(addr));
1053 Вызывает BOOST_ASSERT(block->m_next == 0)
1056 Вызывает algo_impl_t::assert_alignment(addr)
1058 Объявляет — size_type total_size = Alignment*block->m_size;
1059 Вызывает BOOST_ASSERT(m_header.m_allocated >= total_size)
1062 Обновляет m_header.m_allocated операцией -= с total_size
1068 Цикл с условием — while((ipcdetail::to_raw_pointer(pos) != &m_header.m_root) && (block > pos))
1069   Записывает в prev значение pos
1070   Записывает в pos значение ipcdetail::to_raw_pointer(pos->m_next)
1074 Объявляет — char *block_char_ptr = reinterpret_cast<char*>(ipcdetail::to_raw_pointer(block));
1076 Если ((block_char_ptr + Alignment*block->m_size) == reinterpret_cast<char*>(ipcdetail::to_raw_pointer(pos)))
1078   Обновляет block->m_size операцией += с pos->m_size
1079   Записывает в block->m_next значение pos->m_next
1081 Иначе
1082   Записывает в block->m_next значение pos
1086 Если ((reinterpret_cast<char*>(ipcdetail::to_raw_pointer(prev)) + Alignment*prev->m_size) == block_char_ptr)
1091   Обновляет prev->m_size операцией += с block->m_size
1092   Записывает в prev->m_next значение block->m_next
1094 Иначе
1095   Записывает в prev->m_next значение block
```

<a id="sym-1671237"></a>

## boost::interprocess::rbtree_best_fit::rbtree_best_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 73 · prototype

```
boost::interprocess::rbtree_best_fit::rbtree_best_fit()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671238"></a>

## boost::interprocess::rbtree_best_fit::rbtree_best_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 74 · prototype

```
boost::interprocess::rbtree_best_fit::rbtree_best_fit(const rbtree_best_fit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671239"></a>

## boost::interprocess::rbtree_best_fit::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 75 · prototype

```
rbtree_best_fit & boost::interprocess::rbtree_best_fit::operator =(const rbtree_best_fit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671240"></a>

## boost::interprocess::rbtree_best_fit::block_ctrl::block_ctrl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 128 · function

```
boost::interprocess::rbtree_best_fit::block_ctrl::block_ctrl()
```

AST · строки 128–133

```
130 Записывает в this->SizeHolder::m_size значение 0
131 Записывает в this->SizeHolder::m_allocated значение 0
132 Записывает в this->SizeHolder::m_prev_allocated значение 0
```

<a id="sym-1671241"></a>

## boost::interprocess::rbtree_best_fit::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 135 · function

```
bool boost::interprocess::rbtree_best_fit::operator <(const block_ctrl & a,const block_ctrl & b)
```

Результат определяет оператор < для левого операнда a.SizeHolder::m_size и правого операнда b.SizeHolder::m_size.

AST · строки 135–136

```
136 Возвращает a.SizeHolder::m_size < b.SizeHolder::m_size
```

<a id="sym-1671242"></a>

## boost::interprocess::rbtree_best_fit::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 138 · function

```
bool boost::interprocess::rbtree_best_fit::operator ==(const block_ctrl & a,const block_ctrl & b)
```

Результат определяет оператор == для левого операнда a.SizeHolder::m_size и правого операнда b.SizeHolder::m_size.

AST · строки 138–139

```
139 Возвращает a.SizeHolder::m_size == b.SizeHolder::m_size
```

<a id="sym-1671243"></a>

## boost::interprocess::rbtree_best_fit::size_block_ctrl_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 144 · function

```
bool boost::interprocess::rbtree_best_fit::size_block_ctrl_compare::operator ()(size_type size,const block_ctrl & block) const
```

Результат определяет оператор < для левого операнда size и правого операнда block.m_size.

AST · строки 144–145

```
145 Возвращает size < block.m_size
```

<a id="sym-1671244"></a>

## boost::interprocess::rbtree_best_fit::size_block_ctrl_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 147 · function

```
bool boost::interprocess::rbtree_best_fit::size_block_ctrl_compare::operator ()(const block_ctrl & block,size_type size) const
```

Результат определяет оператор < для левого операнда block.m_size и правого операнда size.

AST · строки 147–148

```
148 Возвращает block.m_size < size
```

<a id="sym-1671245"></a>

## boost::interprocess::rbtree_best_fit::rbtree_best_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 183 · prototype

```
boost::interprocess::rbtree_best_fit::rbtree_best_fit(size_type size,size_type extra_hdr_bytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671290)

Комментарий исходника

```
!Constructor. "size" is the total size of the managed memory segment,
!"extra_hdr_bytes" indicates the extra bytes beginning in the sizeof(rbtree_best_fit)
!offset that the allocator should not use at all.
```

<a id="sym-1671246"></a>

## boost::interprocess::rbtree_best_fit::~rbtree_best_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 186 · prototype

```
boost::interprocess::rbtree_best_fit::~rbtree_best_fit()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671291)

Комментарий исходника

```
!Destructor.
```

<a id="sym-1671247"></a>

## boost::interprocess::rbtree_best_fit::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 189 · prototype

```
size_type boost::interprocess::rbtree_best_fit::get_min_size(size_type extra_hdr_bytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671296)

Комментарий исходника

```
!Obtains the minimum size needed by the algorithm
```

<a id="sym-1671248"></a>

## boost::interprocess::rbtree_best_fit::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 195 · prototype

```
void * boost::interprocess::rbtree_best_fit::allocate(size_type nbytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671299)

Комментарий исходника

```
!Allocates bytes, returns 0 if there is not more memory.
!Returned memory is aligned to Alignment bytes.
```

<a id="sym-1671249"></a>

## boost::interprocess::rbtree_best_fit::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 198 · prototype

```
void boost::interprocess::rbtree_best_fit::deallocate(void * addr)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671322)

Комментарий исходника

```
!Deallocates previously allocated bytes
```

<a id="sym-1671250"></a>

## boost::interprocess::rbtree_best_fit::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 206 · function

```
void boost::interprocess::rbtree_best_fit::allocate_many(size_type elem_bytes,size_type num_elements,multiallocation_chain & chain)
```

AST · строки 206–212

```
209 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
211 Вызывает algo_impl_t::allocate_many(this, elem_bytes, num_elements, chain)
```

<a id="sym-1671251"></a>

## boost::interprocess::rbtree_best_fit::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 216 · function

```
void boost::interprocess::rbtree_best_fit::allocate_many(const size_type * elem_sizes,size_type n_elements,size_type sizeof_element,multiallocation_chain & chain)
```

AST · строки 216–222

```
219 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
221 Вызывает algo_impl_t::allocate_many(this, elem_sizes, n_elements, sizeof_element, chain)
```

<a id="sym-1671252"></a>

## boost::interprocess::rbtree_best_fit::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 226 · prototype

```
void boost::interprocess::rbtree_best_fit::deallocate_many(multiallocation_chain & chain)
```

Комментарий исходника

```
!Multiple element allocation, different size
!Experimental. Dont' use
```

<a id="sym-1671253"></a>

## boost::interprocess::rbtree_best_fit::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 229 · prototype

```
T * boost::interprocess::rbtree_best_fit::allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,T * & reuse)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671301)

<a id="sym-1671254"></a>

## boost::interprocess::rbtree_best_fit::raw_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 232 · prototype

```
void * boost::interprocess::rbtree_best_fit::raw_allocation_command(boost::interprocess::allocation_type command,size_type limit_object,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type sizeof_object=1)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671302)

<a id="sym-1671255"></a>

## boost::interprocess::rbtree_best_fit::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 239 · prototype

```
size_type boost::interprocess::rbtree_best_fit::get_size() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671294)

Комментарий исходника

```
!Returns the size of the memory segment
```

<a id="sym-1671256"></a>

## boost::interprocess::rbtree_best_fit::get_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 242 · prototype

```
size_type boost::interprocess::rbtree_best_fit::get_free_memory() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671295)

Комментарий исходника

```
!Returns the number of free bytes of the segment
```

<a id="sym-1671257"></a>

## boost::interprocess::rbtree_best_fit::zero_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 246 · prototype

```
void boost::interprocess::rbtree_best_fit::zero_free_memory()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671305)

Комментарий исходника

```
!Initializes to zero all the memory that's not in use.
!This function is normally used for security reasons.
```

<a id="sym-1671258"></a>

## boost::interprocess::rbtree_best_fit::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 250 · prototype

```
void boost::interprocess::rbtree_best_fit::grow(size_type extra_size)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671292)

Комментарий исходника

```
!Increases managed memory in
!extra_size bytes more
```

<a id="sym-1671259"></a>

## boost::interprocess::rbtree_best_fit::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 253 · prototype

```
void boost::interprocess::rbtree_best_fit::shrink_to_fit()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671293)

Комментарий исходника

```
!Decreases managed memory as much as possible
```

<a id="sym-1671260"></a>

## boost::interprocess::rbtree_best_fit::all_memory_deallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 256 · prototype

```
bool boost::interprocess::rbtree_best_fit::all_memory_deallocated()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671297)

Комментарий исходника

```
!Returns true if all allocated memory has been deallocated
```

<a id="sym-1671261"></a>

## boost::interprocess::rbtree_best_fit::check_sanity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 260 · prototype

```
bool boost::interprocess::rbtree_best_fit::check_sanity()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671298)

Комментарий исходника

```
!Makes an internal sanity check
!and returns true if success
```

<a id="sym-1671262"></a>

## boost::interprocess::rbtree_best_fit::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 263 · prototype

```
size_type boost::interprocess::rbtree_best_fit::size(const void * ptr) const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671304)

Комментарий исходника

```
!Returns the size of the buffer previously allocated pointed by ptr
```

<a id="sym-1671263"></a>

## boost::interprocess::rbtree_best_fit::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 267 · prototype

```
void * boost::interprocess::rbtree_best_fit::allocate_aligned(size_type nbytes,size_type alignment)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671300)

Комментарий исходника

```
!Allocates aligned bytes, returns 0 if there is not more memory.
!Alignment must be power of 2
```

<a id="sym-1671264"></a>

## boost::interprocess::rbtree_best_fit::priv_first_block_offset_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 271 · prototype

```
size_type boost::interprocess::rbtree_best_fit::priv_first_block_offset_from_this(const void * this_ptr,size_type extra_hdr_bytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671286)

<a id="sym-1671265"></a>

## boost::interprocess::rbtree_best_fit::priv_first_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 273 · prototype

```
block_ctrl * boost::interprocess::rbtree_best_fit::priv_first_block()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671288)

<a id="sym-1671266"></a>

## boost::interprocess::rbtree_best_fit::priv_end_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 275 · prototype

```
block_ctrl * boost::interprocess::rbtree_best_fit::priv_end_block()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671289)

<a id="sym-1671267"></a>

## boost::interprocess::rbtree_best_fit::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 277 · prototype

```
void * boost::interprocess::rbtree_best_fit::priv_allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type sizeof_object)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671303)

<a id="sym-1671268"></a>

## boost::interprocess::rbtree_best_fit::priv_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 282 · prototype

```
void * boost::interprocess::rbtree_best_fit::priv_allocate(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type backwards_multiple=1)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671308)

Комментарий исходника

```
!Real allocation algorithm with min allocation option
```

<a id="sym-1671269"></a>

## boost::interprocess::rbtree_best_fit::priv_get_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 287 · prototype

```
block_ctrl * boost::interprocess::rbtree_best_fit::priv_get_block(const void * ptr)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671309)

Комментарий исходника

```
!Obtains the block control structure of the user buffer
```

<a id="sym-1671270"></a>

## boost::interprocess::rbtree_best_fit::priv_get_user_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 290 · prototype

```
void * boost::interprocess::rbtree_best_fit::priv_get_user_buffer(const block_ctrl * block)
```

Комментарий исходника

```
!Obtains the pointer returned to the user from the block control
```

<a id="sym-1671271"></a>

## boost::interprocess::rbtree_best_fit::priv_get_total_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 294 · prototype

```
size_type boost::interprocess::rbtree_best_fit::priv_get_total_units(size_type userbytes)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671311)

Комментарий исходника

```
!Returns the number of total units that a user buffer
!of "userbytes" bytes really occupies (including header)
```

<a id="sym-1671272"></a>

## boost::interprocess::rbtree_best_fit::priv_expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 297 · prototype

```
bool boost::interprocess::rbtree_best_fit::priv_expand(void * ptr,const size_type min_size,size_type & prefer_in_recvd_out_size)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671312)

Комментарий исходника

```
!Real expand function implementation
```

<a id="sym-1671273"></a>

## boost::interprocess::rbtree_best_fit::priv_expand_both_sides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 300 · prototype

```
void * boost::interprocess::rbtree_best_fit::priv_expand_both_sides(boost::interprocess::allocation_type command,size_type min_size,size_type & prefer_in_recvd_out_size,void * reuse_ptr,bool only_preferred_backwards,size_type backwards_multiple)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671306)

Комментарий исходника

```
!Real expand to both sides implementation
```

<a id="sym-1671274"></a>

## boost::interprocess::rbtree_best_fit::priv_is_prev_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 308 · prototype

```
bool boost::interprocess::rbtree_best_fit::priv_is_prev_allocated(block_ctrl * ptr)
```

Комментарий исходника

```
!Returns true if the previous block is allocated
```

<a id="sym-1671275"></a>

## boost::interprocess::rbtree_best_fit::priv_end_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 311 · prototype

```
block_ctrl * boost::interprocess::rbtree_best_fit::priv_end_block(block_ctrl * first_segment_block)
```

Комментарий исходника

```
!Get a pointer of the "end" block from the first block of the segment
```

<a id="sym-1671276"></a>

## boost::interprocess::rbtree_best_fit::priv_first_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 314 · prototype

```
block_ctrl * boost::interprocess::rbtree_best_fit::priv_first_block(block_ctrl * end_segment_block)
```

Комментарий исходника

```
!Get a pointer of the "first" block from the end block of the segment
```

<a id="sym-1671277"></a>

## boost::interprocess::rbtree_best_fit::priv_prev_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 317 · prototype

```
block_ctrl * boost::interprocess::rbtree_best_fit::priv_prev_block(block_ctrl * ptr)
```

Комментарий исходника

```
!Get poitner of the previous block (previous block must be free)
```

<a id="sym-1671278"></a>

## boost::interprocess::rbtree_best_fit::priv_next_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 320 · prototype

```
block_ctrl * boost::interprocess::rbtree_best_fit::priv_next_block(block_ctrl * ptr)
```

Комментарий исходника

```
!Get the size in the tail of the previous block
```

<a id="sym-1671279"></a>

## boost::interprocess::rbtree_best_fit::priv_is_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 323 · prototype

```
bool boost::interprocess::rbtree_best_fit::priv_is_allocated_block(block_ctrl * ptr)
```

Комментарий исходника

```
!Check if this block is free (not allocated)
```

<a id="sym-1671280"></a>

## boost::interprocess::rbtree_best_fit::priv_mark_as_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 326 · prototype

```
void boost::interprocess::rbtree_best_fit::priv_mark_as_allocated_block(block_ctrl * ptr)
```

Комментарий исходника

```
!Marks the block as allocated
```

<a id="sym-1671281"></a>

## boost::interprocess::rbtree_best_fit::priv_mark_new_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 329 · function

```
void boost::interprocess::rbtree_best_fit::priv_mark_new_allocated_block(block_ctrl * ptr)
```

Возвращает результат priv_mark_as_allocated_block с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–330

```
330 Возвращает priv_mark_as_allocated_block(ptr)
```

<a id="sym-1671282"></a>

## boost::interprocess::rbtree_best_fit::priv_mark_as_free_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 333 · prototype

```
void boost::interprocess::rbtree_best_fit::priv_mark_as_free_block(block_ctrl * ptr)
```

Комментарий исходника

```
!Marks the block as allocated
```

<a id="sym-1671283"></a>

## boost::interprocess::rbtree_best_fit::priv_check_and_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 337 · prototype

```
void * boost::interprocess::rbtree_best_fit::priv_check_and_allocate(size_type units,block_ctrl * block,size_type & received_size)
```

Комментарий исходника

```
!Checks if block has enough memory and splits/unlinks the block
!returning the address to the users
```

<a id="sym-1671284"></a>

## boost::interprocess::rbtree_best_fit::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 341 · prototype

```
void boost::interprocess::rbtree_best_fit::priv_deallocate(void * addr)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671323)

Комментарий исходника

```
!Real deallocation algorithm
```

<a id="sym-1671285"></a>

## boost::interprocess::rbtree_best_fit::priv_add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 344 · prototype

```
void boost::interprocess::rbtree_best_fit::priv_add_segment(void * addr,size_type size)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671287)

Комментарий исходника

```
!Makes a new memory portion available for allocation
```

<a id="sym-1671286"></a>

## boost::interprocess::rbtree_best_fit::priv_first_block_offset_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 380 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::size_type boost::interprocess::rbtree_best_fit::priv_first_block_offset_from_this(const void * this_ptr,size_type extra_hdr_bytes)
```

AST · строки 380–389

```
382 Объявляет — size_type uint_this = (std::size_t)this_ptr;
383 Объявляет — size_type main_hdr_end = uint_this + sizeof(rbtree_best_fit) + extra_hdr_bytes;
384 Объявляет — size_type aligned_main_hdr_end = ipcdetail::get_rounded_size(main_hdr_end, Alignment);
385 Объявляет — size_type block1_off = aligned_main_hdr_end - uint_this;
386 Вызывает algo_impl_t::assert_alignment(aligned_main_hdr_end)
387 Вызывает algo_impl_t::assert_alignment(uint_this + block1_off)
388 Возвращает block1_off
```

<a id="sym-1671287"></a>

## boost::interprocess::rbtree_best_fit::priv_add_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 393 · function

```
void boost::interprocess::rbtree_best_fit::priv_add_segment(void * addr,size_type segment_size)
```

AST с фрагментами · строки 393–434

```
396 Вызывает algo_impl_t::check_alignment(addr)
398 Вызывает BOOST_ASSERT(segment_size >= (BlockCtrlBytes + EndCtrlBlockBytes))
401 Объявляет — block_ctrl *first_big_block = ::new(addr, boost_container_new_t()) block_ctrl;
402 Записывает в first_big_block->m_size значение (segment_size/Alignment - EndCtrlBlockUnits) & block_ctrl::size_mask
403 Вызывает BOOST_ASSERT(first_big_block->m_size >= BlockCtrlUnits)
406 Объявляет — SizeHolder *end_block = ::new(reinterpret_cast<char*>(addr) + first_big_block->m_size*Alignment, boost_container_new_t()) SizeHolder;
410 Вызывает priv_mark_as_free_block (first_big_block)
411 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_RBTREE_BEST_FIT_ABI_V1_HPP
412   Операция — first_big_block->m_prev_size = end_block->m_size = size_type(reinterpret_cast<char*>(first_big_block) - reinterpret_cast<char*>(end_block))/Alignment) & block_ctrl::size_mask
414   Ветка препроцессора — #else
415     Записывает в first_big_block->m_prev_size значение end_block->m_size = size_type(reinterpret_cast<char*>(end_block) - reinterpret_cast<char*>(first_big_block))/Alignment & block_ctrl::size_mask
418 Записывает в end_block->m_allocated значение 1
419 Записывает в first_big_block->m_prev_allocated значение 1
421 Вызывает BOOST_ASSERT(priv_next_block(first_big_block) == end_block)
422 Вызывает BOOST_ASSERT(priv_prev_block((block_ctrl*)end_block) == first_big_block)
423 Вызывает BOOST_ASSERT(priv_first_block() == first_big_block)
424 Вызывает BOOST_ASSERT(priv_end_block() == end_block)
430 Вызывает BOOST_ASSERT(static_cast<void*>(static_cast<SizeHolder*>(first_big_block)) < static_cast<void*>(static_cast<TreeHook*>(first_big_block)))
433 Вызывает m_header.m_imultiset.insert(*first_big_block)
```

<a id="sym-1671288"></a>

## boost::interprocess::rbtree_best_fit::priv_first_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 439 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * boost::interprocess::rbtree_best_fit::priv_first_block()
```

AST · строки 439–443

```
441 Объявляет — const size_type block1_off = priv_first_block_offset_from_this(this, m_header.m_extra_hdr_bytes);
442 Возвращает move_detail::force_ptr<block_ctrl*>(reinterpret_cast<char*>(this) + block1_off)
```

<a id="sym-1671289"></a>

## boost::interprocess::rbtree_best_fit::priv_end_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 448 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * boost::interprocess::rbtree_best_fit::priv_end_block()
```

AST · строки 448–455

```
450 Объявляет — const size_type block1_off = priv_first_block_offset_from_this(this, m_header.m_extra_hdr_bytes);
451 Объявляет — const size_type original_first_block_size = (m_header.m_size - block1_off)/Alignment - EndCtrlBlockUnits;
452 Объявляет — block_ctrl *end_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(this) + block1_off + original_first_block_size*Alignment);
454 Возвращает end_block
```

<a id="sym-1671290"></a>

## boost::interprocess::rbtree_best_fit::rbtree_best_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 459 · function

```
boost::interprocess::rbtree_best_fit::rbtree_best_fit(size_type segment_size,size_type extra_hdr_bytes)
```

AST · строки 459–471

```
462 Записывает в m_header.m_allocated значение 0
463 Записывает в m_header.m_size значение segment_size
464 Записывает в m_header.m_extra_hdr_bytes значение extra_hdr_bytes
468 Вызывает BOOST_ASSERT(get_min_size(extra_hdr_bytes) <= segment_size)
469 Объявляет — size_type block1_off = priv_first_block_offset_from_this(this, extra_hdr_bytes);
470 Вызывает priv_add_segment(reinterpret_cast<char*>(this) + block1_off, segment_size - block1_off)
```

<a id="sym-1671291"></a>

## boost::interprocess::rbtree_best_fit::~rbtree_best_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 474 · function

```
boost::interprocess::rbtree_best_fit::~rbtree_best_fit()
```

AST · строки 474–479

```
475 Пустое тело функции.
```

<a id="sym-1671292"></a>

## boost::interprocess::rbtree_best_fit::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 482 · function

```
void boost::interprocess::rbtree_best_fit::grow(size_type extra_size)
```

AST · строки 482–530

```
485 Объявляет — block_ctrl *first_block = priv_first_block();
486 Объявляет — block_ctrl *old_end_block = priv_end_block();
487 Объявляет — size_type old_border_offset = (size_type)(reinterpret_cast<char*>(old_end_block) - reinterpret_cast<char*>(this)) + EndCtrlBlockBytes;
491 Обновляет m_header.m_size операцией += с extra_size
494 Если ((m_header.m_size - old_border_offset) < BlockCtrlBytes)
495   Завершает вызов без значения
499 Объявляет — size_type align_offset = (m_header.m_size - old_border_offset)/Alignment;
500 Объявляет — block_ctrl *new_end_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(old_end_block) + align_offset*Alignment);
506 Записывает в new_end_block->m_allocated значение 1
507 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_RBTREE_BEST_FIT_ABI_V1_HPP
508   Записывает в new_end_block->m_size значение size_type(reinterpret_cast<char*>(first_block) - reinterpret_cast<char*>(new_end_block))/Alignment & block_ctrl::size_mask
510   Ветка препроцессора — #else
511     Записывает в new_end_block->m_size значение size_type(reinterpret_cast<char*>(new_end_block) - reinterpret_cast<char*>(first_block))/Alignment & block_ctrl::size_mask
514 Записывает в first_block->m_prev_size значение new_end_block->m_size
515 Записывает в first_block->m_prev_allocated значение 1
516 Вызывает BOOST_ASSERT(new_end_block == priv_end_block())
519 Объявляет — block_ctrl *new_block = old_end_block;
520 Записывает в new_block->m_size значение size_type(reinterpret_cast<char*>(new_end_block) - reinterpret_cast<char*>(new_block))/Alignment & block_ctrl::size_mask
522 Вызывает BOOST_ASSERT(new_block->m_size >= BlockCtrlUnits)
523 Вызывает priv_mark_as_allocated_block(new_block)
524 Вызывает BOOST_ASSERT(priv_next_block(new_block) == new_end_block)
526 Обновляет m_header.m_allocated операцией += с (size_type)new_block->m_size*Alignment
529 Вызывает this->priv_deallocate(priv_get_user_buffer(new_block))
```

<a id="sym-1671293"></a>

## boost::interprocess::rbtree_best_fit::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 533 · function

```
void boost::interprocess::rbtree_best_fit::shrink_to_fit()
```

AST · строки 533–604

```
536 Объявляет — block_ctrl *first_block = priv_first_block();
537 Вызывает algo_impl_t::assert_alignment(first_block)
540 Объявляет — block_ctrl *old_end_block = priv_end_block();
541 Вызывает algo_impl_t::assert_alignment(old_end_block)
542 Объявляет — size_type old_end_block_size = old_end_block->m_size;
544 Объявляет — void *unique_buffer = 0;
545 Объявляет — block_ctrl *last_block;
547 Если (priv_next_block(first_block) == old_end_block)
549   Объявляет — size_type ignore_recvd = 0;
550   Объявляет — void *ignore_reuse = 0;
551   Записывает в unique_buffer значение priv_allocate(boost::interprocess::allocate_new, 0, ignore_recvd, ignore_reuse)
553   Если (!unique_buffer)
554     Завершает вызов без значения
556   Вызывает algo_impl_t::assert_alignment(unique_buffer)
557   Объявляет — block_ctrl *unique_block = priv_get_block(unique_buffer);
558   Вызывает BOOST_ASSERT(priv_is_allocated_block(unique_block))
559   Вызывает algo_impl_t::assert_alignment(unique_block)
560   Записывает в last_block значение priv_next_block(unique_block)
561   Вызывает BOOST_ASSERT(!priv_is_allocated_block(last_block))
562   Вызывает algo_impl_t::assert_alignment(last_block)
564 Иначе
566   Если (priv_is_prev_allocated(old_end_block))
567     Завершает вызов без значения
569   Записывает в last_block значение priv_prev_block(old_end_block)
572 Объявляет — size_type last_block_size = last_block->m_size;
575 Вызывает m_header.m_imultiset.erase(Imultiset::s_iterator_to(*last_block))
577 Объявляет — size_type shrunk_border_offset = (size_type)(reinterpret_cast<char*>(last_block) - reinterpret_cast<char*>(this)) + EndCtrlBlockBytes;
580 Объявляет — block_ctrl *new_end_block = last_block;
581 Вызывает algo_impl_t::assert_alignment(new_end_block)
584 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_RBTREE_BEST_FIT_ABI_V1_HPP
585   Записывает в new_end_block->m_size значение size_type(reinterpret_cast<char*>(first_block) - reinterpret_cast<char*>(new_end_block))/Alignment & block_ctrl::size_mask
587   Записывает в first_block->m_prev_size значение new_end_block->m_size
588   Ветка препроцессора — #else
589     Записывает в new_end_block->m_size значение size_type(reinterpret_cast<char*>(new_end_block) - reinterpret_cast<char*>(first_block))/Alignment & block_ctrl::size_mask
591     Записывает в first_block->m_prev_size значение new_end_block->m_size
594 Записывает в new_end_block->m_allocated значение 1
595 Операция — (void)last_block_size
596 Операция — (void)old_end_block_size
597 Вызывает BOOST_ASSERT(new_end_block->m_size == (old_end_block_size - last_block_size))
600 Записывает в m_header.m_size значение shrunk_border_offset & block_ctrl::size_mask
601 Вызывает BOOST_ASSERT(priv_end_block() == new_end_block)
602 Если (unique_buffer)
603   Вызывает priv_deallocate(unique_buffer)
```

<a id="sym-1671294"></a>

## boost::interprocess::rbtree_best_fit::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 608 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::size_type boost::interprocess::rbtree_best_fit::get_size() const
```

AST · строки 608–609

```
609 Возвращает m_header.m_size
```

<a id="sym-1671295"></a>

## boost::interprocess::rbtree_best_fit::get_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 613 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::size_type boost::interprocess::rbtree_best_fit::get_free_memory() const
```

AST · строки 613–617

```
615 Возвращает m_header.m_size - m_header.m_allocated - priv_first_block_offset_from_this(this, m_header.m_extra_hdr_bytes)
```

<a id="sym-1671296"></a>

## boost::interprocess::rbtree_best_fit::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 622 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::size_type boost::interprocess::rbtree_best_fit::get_min_size(size_type extra_hdr_bytes)
```

AST · строки 622–627

```
624 Возвращает (algo_impl_t::ceil_units(sizeof(rbtree_best_fit)) + algo_impl_t::ceil_units(extra_hdr_bytes) + BlockCtrlUnits + EndCtrlBlockUnits)*Alignment
```

<a id="sym-1671297"></a>

## boost::interprocess::rbtree_best_fit::all_memory_deallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 631 · function

```
bool boost::interprocess::rbtree_best_fit::all_memory_deallocated()
```

AST · строки 631–644

```
634 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
636 Объявляет — size_type block1_off = priv_first_block_offset_from_this(this, m_header.m_extra_hdr_bytes);
639 Возвращает m_header.m_allocated == 0 && m_header.m_imultiset.begin() != m_header.m_imultiset.end() && (++m_header.m_imultiset.begin()) == m_header.m_imultiset.end() && m_header.m_imultiset.begin()->m_size == (m_header.m_size - block1_off - EndCtrlBlockBytes)/Alignment
```

<a id="sym-1671298"></a>

## boost::interprocess::rbtree_best_fit::check_sanity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 648 · function

```
bool boost::interprocess::rbtree_best_fit::check_sanity()
```

AST · строки 648–677

```
651 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
653 Объявляет — imultiset_iterator ib(m_header.m_imultiset.begin()), ie(m_header.m_imultiset.end());
655 Объявляет — size_type free_memory = 0;
658 Цикл — for(; ib != ie; ++ib)
659   Обновляет free_memory операцией += с (size_type)ib->m_size*Alignment
660   Если (!algo_impl_t::check_alignment(&*ib))
661     Возвращает false
665 Если (m_header.m_allocated > m_header.m_size)
666   Возвращает false
669 Объявляет — size_type block1_off = priv_first_block_offset_from_this(this, m_header.m_extra_hdr_bytes);
673 Если (free_memory > (m_header.m_size - block1_off))
674   Возвращает false
676 Возвращает true
```

<a id="sym-1671299"></a>

## boost::interprocess::rbtree_best_fit::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 681 · function

```
void * boost::interprocess::rbtree_best_fit::allocate(size_type nbytes)
```

AST · строки 681–689

```
684 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
686 Объявляет — size_type ignore_recvd = nbytes;
687 Объявляет — void *ignore_reuse = 0;
688 Возвращает priv_allocate(boost::interprocess::allocate_new, nbytes, ignore_recvd, ignore_reuse)
```

<a id="sym-1671300"></a>

## boost::interprocess::rbtree_best_fit::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 693 · function

```
void * boost::interprocess::rbtree_best_fit::allocate_aligned(size_type nbytes,size_type alignment)
```

AST · строки 693–699

```
696 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
698 Возвращает algo_impl_t::allocate_aligned(this, nbytes, alignment)
```

<a id="sym-1671301"></a>

## boost::interprocess::rbtree_best_fit::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 704 · function

```
T * boost::interprocess::rbtree_best_fit::allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,T * & reuse)
```

AST · строки 704–712

```
707 Объявляет — void* raw_reuse = reuse;
708 Объявляет — void* const ret = priv_allocation_command(command, limit_size, prefer_in_recvd_out_size, raw_reuse, sizeof(T));
709 Записывает в reuse значение static_cast<T*>(raw_reuse)
710 Вызывает BOOST_ASSERT(0 == ((std::size_t)ret % ::boost::container::dtl::alignment_of<T>::value))
711 Возвращает static_cast<T*>(ret)
```

<a id="sym-1671302"></a>

## boost::interprocess::rbtree_best_fit::raw_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 716 · function

```
void * boost::interprocess::rbtree_best_fit::raw_allocation_command(boost::interprocess::allocation_type command,size_type limit_objects,size_type & prefer_in_recvd_out_objects,void * & reuse_ptr,size_type sizeof_object)
```

AST · строки 716–734

```
719 Объявляет — size_type const preferred_objects = prefer_in_recvd_out_objects;
720 Если (!sizeof_object)
721   Возвращает reuse_ptr = 0, static_cast<void*>(0)
722 Если (command & boost::interprocess::try_shrink_in_place)
723   Если (!reuse_ptr)
723     Возвращает static_cast<void*>(0)
724   Объявляет — const bool success = algo_impl_t::try_shrink ( this, reuse_ptr, limit_objects*sizeof_object , prefer_in_recvd_out_objects = preferred_objects*sizeof_object);
727   Обновляет prefer_in_recvd_out_objects операцией /= с sizeof_object
728   Возвращает success ? reuse_ptr : 0
730 Иначе
731   Возвращает priv_allocation_command (command, limit_objects, prefer_in_recvd_out_objects, reuse_ptr, sizeof_object)
```

<a id="sym-1671303"></a>

## boost::interprocess::rbtree_best_fit::priv_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 739 · function

```
void * boost::interprocess::rbtree_best_fit::priv_allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type sizeof_object)
```

AST · строки 739–760

```
743 Объявляет — void* ret;
744 Объявляет — size_type const preferred_size = prefer_in_recvd_out_size;
745 Объявляет — size_type const max_count = m_header.m_size/sizeof_object;
746 Если (limit_size > max_count || preferred_size > max_count)
747   Возвращает reuse_ptr = 0, static_cast<void*>(0)
749 Объявляет — size_type l_size = limit_size*sizeof_object;
750 Объявляет — size_type p_size = preferred_size*sizeof_object;
751 Объявляет — size_type r_size;
754 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
756 Записывает в ret значение priv_allocate(command, l_size, r_size = p_size, reuse_ptr, sizeof_object)
758 Записывает в prefer_in_recvd_out_size значение r_size/sizeof_object
759 Возвращает ret
```

<a id="sym-1671304"></a>

## boost::interprocess::rbtree_best_fit::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 765 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::size_type boost::interprocess::rbtree_best_fit::size(const void * ptr) const
```

AST · строки 765–771

```
770 Возвращает ((size_type)priv_get_block(ptr)->m_size - AllocatedCtrlUnits)*Alignment + UsableByPreviousChunk
```

<a id="sym-1671305"></a>

## boost::interprocess::rbtree_best_fit::zero_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 774 · function

```
void boost::interprocess::rbtree_best_fit::zero_free_memory()
```

AST · строки 774–796

```
777 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
779 Объявляет — imultiset_iterator ib(m_header.m_imultiset.begin()), ie(m_header.m_imultiset.end());
782 Цикл с условием — while(ib != ie)
784   Объявляет — volatile char *ptr = reinterpret_cast<char*>(&*ib) + BlockCtrlBytes;
785   Объявляет — size_type s = (size_type)ib->m_size*Alignment - BlockCtrlBytes;
786   Цикл с условием — while(s--)
787     Записывает в *ptr++ значение 0
794   Операция — ++ib
```

<a id="sym-1671306"></a>

## boost::interprocess::rbtree_best_fit::priv_expand_both_sides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 800 · function

```
void * boost::interprocess::rbtree_best_fit::priv_expand_both_sides(boost::interprocess::allocation_type command,size_type min_size,size_type & prefer_in_recvd_out_size,void * reuse_ptr,bool only_preferred_backwards,size_type backwards_multiple)
```

AST · строки 800–938

```
807 Объявляет — size_type const preferred_size = prefer_in_recvd_out_size;
808 Вызывает algo_impl_t::assert_alignment(reuse_ptr)
809 Если (command & boost::interprocess::expand_fwd)
810   Если (priv_expand(reuse_ptr, min_size, prefer_in_recvd_out_size = preferred_size))
811     Возвращает reuse_ptr
813 Иначе
814   Записывает в prefer_in_recvd_out_size значение this->size(reuse_ptr)
815   Если (prefer_in_recvd_out_size >= preferred_size || prefer_in_recvd_out_size >= min_size)
816     Возвращает reuse_ptr
819 Если (backwards_multiple)
820   Вызывает BOOST_ASSERT(0 == (min_size % backwards_multiple))
821   Вызывает BOOST_ASSERT(0 == (preferred_size % backwards_multiple))
824 Если (command & boost::interprocess::expand_bwd)
826   Объявляет — block_ctrl *reuse = priv_get_block(reuse_ptr);
829   Вызывает algo_impl_t::assert_alignment(reuse)
831   Объявляет — block_ctrl *prev_block;
834   Если (priv_is_prev_allocated(reuse))
835     Возвращает 0
838   Записывает в prev_block значение priv_prev_block(reuse)
839   Вызывает BOOST_ASSERT(!priv_is_allocated_block(prev_block))
842   Вызывает BOOST_ASSERT(prev_block->m_size == reuse->m_prev_size)
843   Вызывает algo_impl_t::assert_alignment(prev_block)
845   Объявляет — size_type needs_backwards_aligned;
846   Объявляет — size_type lcm;
847   Если (!algo_impl_t::calculate_lcm_and_needs_backwards_lcmed ( backwards_multiple , prefer_in_recvd_out_size , only_preferred_backwards ? preferred_size : min_size , lcm, needs_backwards_aligned))
852     Возвращает 0
856   Если (size_type(prev_block->m_size*Alignment) >= needs_backwards_aligned)
858     Если (command & boost::interprocess::expand_fwd)
859       Объявляет — size_type received_size2;
860       Если (!priv_expand(reuse_ptr, prefer_in_recvd_out_size, received_size2 = prefer_in_recvd_out_size))
861         Вызывает BOOST_ASSERT(0)
863       Вызывает BOOST_ASSERT(prefer_in_recvd_out_size == received_size2)
866     Если (prev_block->m_size >= (needs_backwards_aligned/Alignment + BlockCtrlUnits))
867       Объявляет — block_ctrl *new_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(reuse) - needs_backwards_aligned);
871       Записывает в new_block->m_size значение (AllocatedCtrlUnits + (needs_backwards_aligned + (prefer_in_recvd_out_size - UsableByPreviousChunk))/Alignment) & block_ctrl::size_mask
873       Вызывает BOOST_ASSERT(new_block->m_size >= BlockCtrlUnits)
874       Вызывает priv_mark_as_allocated_block(new_block)
876       Записывает в prev_block->m_size значение size_type(reinterpret_cast<char*>(new_block) - reinterpret_cast<char*>(prev_block))/Alignment & block_ctrl::size_mask
878       Вызывает BOOST_ASSERT(prev_block->m_size >= BlockCtrlUnits)
879       Вызывает priv_mark_as_free_block(prev_block)
885       Объявляет — imultiset_iterator prev_block_it(Imultiset::s_iterator_to(*prev_block));
886       Объявляет — imultiset_iterator was_smaller_it(prev_block_it);
887       Если (prev_block_it != m_header.m_imultiset.begin() && (--(was_smaller_it = prev_block_it))->m_size > prev_block->m_size)
889         Вызывает m_header.m_imultiset.erase(prev_block_it)
890         Вызывает m_header.m_imultiset.insert(m_header.m_imultiset.begin(), *prev_block)
894       Записывает в prefer_in_recvd_out_size значение needs_backwards_aligned + prefer_in_recvd_out_size
895       Обновляет m_header.m_allocated операцией += с needs_backwards_aligned
898       Вызывает algo_impl_t::assert_alignment(new_block)
902       Объявляет — void *p = priv_get_user_buffer(new_block);
903       Объявляет — void *user_ptr = reinterpret_cast<char*>(p);
904       Вызывает BOOST_ASSERT(size_type(static_cast<char*>(reuse_ptr) - static_cast<char*>(user_ptr)) % backwards_multiple == 0)
905       Вызывает algo_impl_t::assert_alignment(user_ptr)
906       Возвращает user_ptr
910     Иначе
910       Если (prev_block->m_size >= needs_backwards_aligned/Alignment && 0 == ((prev_block->m_size*Alignment) % lcm))
913         Вызывает m_header.m_imultiset.erase(Imultiset::s_iterator_to(*prev_block))
917         Записывает в prefer_in_recvd_out_size значение prefer_in_recvd_out_size + (size_type)prev_block->m_size*Alignment
919         Обновляет m_header.m_allocated операцией += с (size_type)prev_block->m_size*Alignment
921         Записывает в prev_block->m_size значение size_type(prev_block->m_size + reuse->m_size) & block_ctrl::size_mask
922         Вызывает BOOST_ASSERT(prev_block->m_size >= BlockCtrlUnits)
923         Вызывает priv_mark_as_allocated_block(prev_block)
927         Объявляет — void *user_ptr = priv_get_user_buffer(prev_block);
928         Вызывает BOOST_ASSERT(size_type(static_cast<char*>(reuse_ptr) - static_cast<char*>(user_ptr)) % backwards_multiple == 0)
929         Вызывает algo_impl_t::assert_alignment(user_ptr)
930         Возвращает user_ptr
932       Иначе
937 Возвращает 0
```

<a id="sym-1671307"></a>

## boost::interprocess::rbtree_best_fit::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 942 · function

```
void boost::interprocess::rbtree_best_fit::deallocate_many(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::multiallocation_chain & chain)
```

AST · строки 942–948

```
945 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
947 Вызывает algo_impl_t::deallocate_many(this, chain)
```

<a id="sym-1671308"></a>

## boost::interprocess::rbtree_best_fit::priv_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 952 · function

```
void * boost::interprocess::rbtree_best_fit::priv_allocate(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,void * & reuse_ptr,size_type backwards_multiple)
```

AST · строки 952–1009

```
958 Объявляет — size_type const preferred_size = prefer_in_recvd_out_size;
959 Если (command & boost::interprocess::shrink_in_place)
960   Если (!reuse_ptr)
960     Возвращает static_cast<void*>(0)
961   Объявляет — bool success = algo_impl_t::shrink(this, reuse_ptr, limit_size, prefer_in_recvd_out_size = preferred_size);
963   Возвращает success ? reuse_ptr : 0
966 Записывает в prefer_in_recvd_out_size значение 0
968 Если (limit_size > preferred_size)
969   Возвращает reuse_ptr = 0, static_cast<void*>(0)
972 Объявляет — size_type preferred_units = priv_get_total_units(preferred_size);
975 Объявляет — size_type limit_units = priv_get_total_units(limit_size);
978 Записывает в prefer_in_recvd_out_size значение preferred_size
979 Если (reuse_ptr && (command & (boost::interprocess::expand_fwd | boost::interprocess::expand_bwd)))
980   Объявляет — void *ret = priv_expand_both_sides (command, limit_size, prefer_in_recvd_out_size, reuse_ptr, true, backwards_multiple);
982   Если (ret)
983     Возвращает ret
986 Если (command & boost::interprocess::allocate_new)
987   Объявляет — size_block_ctrl_compare comp;
988   Объявляет — imultiset_iterator it(m_header.m_imultiset.lower_bound(preferred_units, comp));
990   Если (it != m_header.m_imultiset.end())
991     Возвращает reuse_ptr = 0, this->priv_check_and_allocate (preferred_units, ipcdetail::to_raw_pointer(&*it), prefer_in_recvd_out_size)
995   Если (it != m_header.m_imultiset.begin()&& (--it)->m_size >= limit_units)
997     Возвращает reuse_ptr = 0, this->priv_check_and_allocate (it->m_size, ipcdetail::to_raw_pointer(&*it), prefer_in_recvd_out_size)
1004 Если (reuse_ptr && (command & (boost::interprocess::expand_fwd | boost::interprocess::expand_bwd)))
1005   Возвращает priv_expand_both_sides (command, limit_size, prefer_in_recvd_out_size = preferred_size, reuse_ptr, false, backwards_multiple)
1008 Возвращает reuse_ptr = 0, static_cast<void*>(0)
```

<a id="sym-1671309"></a>

## boost::interprocess::rbtree_best_fit::priv_get_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1014 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * boost::interprocess::rbtree_best_fit::priv_get_block(const void * ptr)
```

AST · строки 1014–1019

```
1016 Возвращает const_cast<block_ctrl*> (move_detail::force_ptr<const block_ctrl*> (reinterpret_cast<const char*>(ptr) - AllocatedCtrlBytes))
```

<a id="sym-1671310"></a>

## boost::interprocess::rbtree_best_fit::priv_get_user_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1024 · function

```
void * boost::interprocess::rbtree_best_fit::priv_get_user_buffer(const typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * block)
```

AST · строки 1024–1025

```
1025 Возвращает const_cast<char*>(reinterpret_cast<const char*>(block) + AllocatedCtrlBytes)
```

<a id="sym-1671311"></a>

## boost::interprocess::rbtree_best_fit::priv_get_total_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1030 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::size_type boost::interprocess::rbtree_best_fit::priv_get_total_units(size_type userbytes)
```

AST · строки 1030–1037

```
1032 Если (userbytes < UsableByPreviousChunk)
1033   Записывает в userbytes значение UsableByPreviousChunk
1034 Объявляет — size_type units = ipcdetail::get_rounded_size(userbytes - UsableByPreviousChunk, Alignment)/Alignment + AllocatedCtrlUnits;
1035 Если (units < BlockCtrlUnits)
1035   Записывает в units значение BlockCtrlUnits
1036 Возвращает units
```

<a id="sym-1671312"></a>

## boost::interprocess::rbtree_best_fit::priv_expand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1041 · function

```
bool boost::interprocess::rbtree_best_fit::priv_expand(void * ptr,const size_type min_size,size_type & prefer_in_recvd_out_size)
```

AST · строки 1041–1133

```
1043 Объявляет — size_type const preferred_size = prefer_in_recvd_out_size;
1045 Объявляет — block_ctrl *block = priv_get_block(ptr);
1046 Объявляет — size_type old_block_units = block->m_size;
1049 Вызывает BOOST_ASSERT(priv_is_allocated_block(block))
1052 Записывает в prefer_in_recvd_out_size значение (old_block_units - AllocatedCtrlUnits)*Alignment + UsableByPreviousChunk
1053 Если (prefer_in_recvd_out_size >= preferred_size || prefer_in_recvd_out_size >= min_size)
1054   Возвращает true
1057 Объявляет — const size_type min_user_units = algo_impl_t::ceil_units(min_size - UsableByPreviousChunk);
1058 Объявляет — const size_type preferred_user_units = algo_impl_t::ceil_units(preferred_size - UsableByPreviousChunk);
1061 Вызывает BOOST_ASSERT(min_user_units <= preferred_user_units)
1063 Объявляет — block_ctrl *next_block;
1065 Если (priv_is_allocated_block(next_block = priv_next_block(block)))
1066   Возвращает prefer_in_recvd_out_size >= min_size
1068 Вызывает algo_impl_t::assert_alignment(next_block)
1071 Объявляет — const size_type merged_units = old_block_units + (size_type)next_block->m_size;
1074 Объявляет — const size_type merged_user_units = merged_units - AllocatedCtrlUnits;
1076 Если (merged_user_units < min_user_units)
1077   Записывает в prefer_in_recvd_out_size значение merged_units*Alignment - UsableByPreviousChunk
1078   Возвращает false
1082 Объявляет — size_type intended_user_units = (merged_user_units < preferred_user_units) ? merged_user_units : preferred_user_units;
1086 Объявляет — const size_type intended_units = AllocatedCtrlUnits + intended_user_units;
1089 Если ((merged_units - intended_units) >= BlockCtrlUnits)
1093   Вызывает BOOST_ASSERT(next_block->m_size == priv_next_block(next_block)->m_prev_size)
1094   Объявляет — const size_type rem_units = merged_units - intended_units;
1103   Объявляет — imultiset_iterator old_next_block_it(Imultiset::s_iterator_to(*next_block));
1104   Вызывает m_header.m_imultiset.erase(old_next_block_it)
1107   Объявляет — block_ctrl *rem_block = ::new(reinterpret_cast<char*>(block) + intended_units*Alignment, boost_container_new_t()) block_ctrl;
1109   Записывает в rem_block->m_size значение rem_units & block_ctrl::size_mask
1110   Вызывает algo_impl_t::assert_alignment(rem_block)
1111   Вызывает BOOST_ASSERT(rem_block->m_size >= BlockCtrlUnits)
1112   Вызывает priv_mark_as_free_block(rem_block)
1113   Вызывает m_header.m_imultiset.insert(*rem_block)
1116   Записывает в block->m_size значение (intended_user_units + AllocatedCtrlUnits) & block_ctrl::size_mask
1117   Вызывает BOOST_ASSERT(block->m_size >= BlockCtrlUnits)
1118   Обновляет m_header.m_allocated операцией += с (intended_units - old_block_units)*Alignment
1121 Иначе
1123   Вызывает m_header.m_imultiset.erase(Imultiset::s_iterator_to(*next_block))
1126   Записывает в block->m_size значение merged_units & block_ctrl::size_mask
1127   Вызывает BOOST_ASSERT(block->m_size >= BlockCtrlUnits)
1128   Обновляет m_header.m_allocated операцией += с (merged_units - old_block_units)*Alignment
1130 Вызывает priv_mark_as_allocated_block(block)
1131 Записывает в prefer_in_recvd_out_size значение ((size_type)block->m_size - AllocatedCtrlUnits)*Alignment + UsableByPreviousChunk
1132 Возвращает true
```

<a id="sym-1671313"></a>

## boost::interprocess::rbtree_best_fit::priv_prev_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1137 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * boost::interprocess::rbtree_best_fit::priv_prev_block(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * ptr)
```

AST · строки 1137–1143

```
1140 Вызывает BOOST_ASSERT(!ptr->m_prev_allocated)
1141 Возвращает move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(ptr) - ptr->m_prev_size*Alignment)
```

<a id="sym-1671314"></a>

## boost::interprocess::rbtree_best_fit::priv_end_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1149 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * boost::interprocess::rbtree_best_fit::priv_end_block(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * first_segment_block)
```

AST · строки 1149–1162

```
1154 Вызывает BOOST_ASSERT(first_segment_block->m_prev_allocated)
1155 Объявляет — block_ctrl *end_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(first_segment_block) + first_segment_block->m_prev_size*Alignment);
1157 Операция — (void)end_block
1158 Вызывает BOOST_ASSERT(end_block->m_allocated == 1)
1159 Вызывает BOOST_ASSERT(end_block->m_size == first_segment_block->m_prev_size)
1160 Вызывает BOOST_ASSERT(end_block > first_segment_block)
1161 Возвращает end_block
```

<a id="sym-1671315"></a>

## boost::interprocess::rbtree_best_fit::priv_first_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1166 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * boost::interprocess::rbtree_best_fit::priv_first_block(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * end_segment_block)
```

AST · строки 1166–1179

```
1171 Вызывает BOOST_ASSERT(end_segment_block->m_allocated)
1172 Объявляет — block_ctrl *first_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(end_segment_block) - end_segment_block->m_size*Alignment);
1174 Операция — (void)first_block
1175 Вызывает BOOST_ASSERT(first_block->m_prev_allocated == 1)
1176 Вызывает BOOST_ASSERT(first_block->m_prev_size == end_segment_block->m_size)
1177 Вызывает BOOST_ASSERT(end_segment_block > first_block)
1178 Возвращает first_block
```

<a id="sym-1671316"></a>

## boost::interprocess::rbtree_best_fit::priv_next_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1184 · function

```
rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * boost::interprocess::rbtree_best_fit::priv_next_block(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * ptr)
```

AST · строки 1184–1189

```
1187 Возвращает move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(ptr) + ptr->m_size*Alignment)
```

<a id="sym-1671317"></a>

## boost::interprocess::rbtree_best_fit::priv_is_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1192 · function

```
bool boost::interprocess::rbtree_best_fit::priv_is_allocated_block(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * block)
```

AST · строки 1192–1206

```
1195 Объявляет — bool allocated = block->m_allocated != 0;
1196 Ветка препроцессора — #ifndef NDEBUG
1197   Если (block != priv_end_block())
1198     Объявляет — block_ctrl *next_block = move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(block) + block->m_size*Alignment);
1200     Объявляет — bool next_block_prev_allocated = next_block->m_prev_allocated != 0;
1201     Операция — (void)next_block_prev_allocated
1202     Вызывает BOOST_ASSERT(allocated == next_block_prev_allocated)
1205 Возвращает allocated
```

<a id="sym-1671318"></a>

## boost::interprocess::rbtree_best_fit::priv_is_prev_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1209 · function

```
bool boost::interprocess::rbtree_best_fit::priv_is_prev_allocated(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * block)
```

AST · строки 1209–1226

```
1212 Если (block->m_prev_allocated)
1213   Возвращает true
1215 Иначе
1216   Ветка препроцессора — #ifndef NDEBUG
1217     Если (block != priv_first_block())
1218       Объявляет — block_ctrl *prev = priv_prev_block(block);
1219       Операция — (void)prev
1220       Вызывает BOOST_ASSERT(!prev->m_allocated)
1221       Вызывает BOOST_ASSERT(prev->m_size == block->m_prev_size)
1224   Возвращает false
```

<a id="sym-1671319"></a>

## boost::interprocess::rbtree_best_fit::priv_mark_as_allocated_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1229 · function

```
void boost::interprocess::rbtree_best_fit::priv_mark_as_allocated_block(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * block)
```

AST · строки 1229–1235

```
1232 Записывает в block->m_allocated значение 1
1233 Записывает в move_detail::force_ptr<block_ctrl*> (reinterpret_cast<char*>(block)+ block->m_size*Alignment)->m_prev_allocated значение 1
```

<a id="sym-1671320"></a>

## boost::interprocess::rbtree_best_fit::priv_mark_as_free_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1238 · function

```
void boost::interprocess::rbtree_best_fit::priv_mark_as_free_block(typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * block)
```

AST · строки 1238–1245

```
1241 Записывает в block->m_allocated значение 0
1242 Объявляет — block_ctrl *next_block = priv_next_block(block);
1243 Записывает в next_block->m_prev_allocated значение 0
1244 Записывает в next_block->m_prev_size значение block->m_size
```

<a id="sym-1671321"></a>

## boost::interprocess::rbtree_best_fit::priv_check_and_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1248 · function

```
void * boost::interprocess::rbtree_best_fit::priv_check_and_allocate(size_type nunits,typename rbtree_best_fit<MutexFamily,VoidPointer,MemAlignment>::block_ctrl * block,size_type & received_size)
```

AST · строки 1248–1303

```
1253 Объявляет — size_type upper_nunits = nunits + BlockCtrlUnits;
1254 Объявляет — imultiset_iterator it_old = Imultiset::s_iterator_to(*block);
1255 Вызывает algo_impl_t::assert_alignment(block)
1257 Если (block->m_size >= upper_nunits)
1261   Объявляет — size_type block_old_size = block->m_size;
1262   Записывает в block->m_size значение nunits & block_ctrl::size_mask
1263   Вызывает BOOST_ASSERT(block->m_size >= BlockCtrlUnits)
1266   Объявляет — block_ctrl *rem_block = ::new(reinterpret_cast<char*>(block) + Alignment*nunits, boost_container_new_t()) block_ctrl;
1268   Вызывает algo_impl_t::assert_alignment(rem_block)
1269   Записывает в rem_block->m_size значение (block_old_size - nunits) & block_ctrl::size_mask
1270   Вызывает BOOST_ASSERT(rem_block->m_size >= BlockCtrlUnits)
1271   Вызывает priv_mark_as_free_block(rem_block)
1275   Вызывает m_header.m_imultiset.insert(m_header.m_imultiset.erase(it_old), *rem_block)
1277 Иначе
1277   Если (block->m_size >= nunits)
1278     Вызывает m_header.m_imultiset.erase(it_old)
1280   Иначе
1281     Вызывает BOOST_ASSERT(0)
1282     Возвращает 0
1286 Обновляет m_header.m_allocated операцией += с (size_type)block->m_size*Alignment
1287 Записывает в received_size значение ((size_type)block->m_size - AllocatedCtrlUnits)*Alignment + UsableByPreviousChunk
1290 Вызывает priv_mark_as_allocated_block(block)
1294 Объявляет — TreeHook *t = static_cast<TreeHook*>(block);
1296 Объявляет — std::size_t tree_hook_offset_in_block = std::size_t((char*)t - (char*)block);
1298 Объявляет — char *ptr = reinterpret_cast<char*>(block)+tree_hook_offset_in_block;
1299 Объявляет — const std::size_t s = BlockCtrlBytes - tree_hook_offset_in_block;
1300 Вызывает std::memset(ptr, 0, s)
1301 Записывает в this->priv_next_block(block)->m_prev_size значение 0
1302 Возвращает priv_get_user_buffer(block)
```

<a id="sym-1671322"></a>

## boost::interprocess::rbtree_best_fit::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1306 · function

```
void boost::interprocess::rbtree_best_fit::deallocate(void * addr)
```

AST · строки 1306–1313

```
1308 Если (!addr)
1308   Завершает вызов без значения
1310 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
1312 Возвращает this->priv_deallocate(addr)
```

<a id="sym-1671323"></a>

## boost::interprocess::rbtree_best_fit::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/rbtree_best_fit.hpp, строка 1316 · function

```
void boost::interprocess::rbtree_best_fit::priv_deallocate(void * addr)
```

AST · строки 1316–1362

```
1318 Если (!addr)
1318   Завершает вызов без значения
1320 Объявляет — block_ctrl *block = priv_get_block(addr);
1323 Вызывает BOOST_ASSERT(priv_is_allocated_block(block))
1326 Вызывает algo_impl_t::assert_alignment(addr)
1328 Объявляет — size_type block_old_size = Alignment*(size_type)block->m_size;
1329 Вызывает BOOST_ASSERT(m_header.m_allocated >= block_old_size)
1332 Обновляет m_header.m_allocated операцией -= с block_old_size
1335 Объявляет — block_ctrl *block_to_insert = block;
1338 Объявляет — block_ctrl *const next_block = priv_next_block(block);
1339 Объявляет — const bool merge_with_prev = !priv_is_prev_allocated(block);
1340 Объявляет — const bool merge_with_next = !priv_is_allocated_block(next_block);
1343 Если (merge_with_prev || merge_with_next)
1345   Если (merge_with_prev)
1347     Записывает в block_to_insert значение priv_prev_block(block)
1348     Записывает в block_to_insert->m_size значение size_type(block_to_insert->m_size + block->m_size) & block_ctrl::size_mask
1349     Вызывает BOOST_ASSERT(block_to_insert->m_size >= BlockCtrlUnits)
1350     Вызывает m_header.m_imultiset.erase(Imultiset::s_iterator_to(*block_to_insert))
1353   Если (merge_with_next)
1354     Записывает в block_to_insert->m_size значение size_type(block_to_insert->m_size + next_block->m_size) & block_ctrl::size_mask
1355     Вызывает BOOST_ASSERT(block_to_insert->m_size >= BlockCtrlUnits)
1356     Объявляет — const imultiset_iterator next_it = Imultiset::s_iterator_to(*next_block);
1357     Вызывает m_header.m_imultiset.erase(next_it)
1360 Вызывает priv_mark_as_free_block(block_to_insert)
1361 Вызывает m_header.m_imultiset.insert(*block_to_insert)
```

<a id="sym-1671324"></a>

## boost::interprocess::simple_seq_fit::simple_seq_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/mem_algo/simple_seq_fit.hpp, строка 51 · function

```
boost::interprocess::simple_seq_fit::simple_seq_fit(size_type segment_size,size_type extra_hdr_bytes)
```

AST · строки 51–52

```
52 Инициализирует — : base_t(segment_size, extra_hdr_bytes)
52 Пустое тело функции.
```

<a id="sym-1671325"></a>

## boost::interprocess::ipcdetail::offset_ptr_internal::BOOST_INTERPROCESS_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 111 · prototype

```
boost::interprocess::ipcdetail::offset_ptr_internal::BOOST_INTERPROCESS_STATIC_ASSERT(boost::move_detail::is_integral<OffsetType>::value && boost::move_detail::is_unsigned<OffsetType>::value)
```

[Одноимённые определения макроса](macros.md#macro-96)

<a id="sym-1671326"></a>

## boost::interprocess::ipcdetail::offset_ptr_internal::offset_ptr_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 113 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::ipcdetail::offset_ptr_internal::offset_ptr_internal(OffsetType off)
```

Границы Ctags · строки 113–115

```
115 Пустое тело функции.
```

<a id="sym-1671327"></a>

## boost::interprocess::ipcdetail::offset_ptr_to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 139 · function

```
BOOST_INTERPROCESS_FORCEINLINE void * boost::interprocess::ipcdetail::offset_ptr_to_raw_pointer(const volatile void * this_ptr,OffsetType offset)
```

AST · строки 139–156

```
141 Операция — typedef pointer_offset_caster<void*, OffsetType> caster_t;
142 Ветка препроцессора — #ifndef BOOST_INTERPROCESS_OFFSET_PTR_BRANCHLESS_TO_PTR
143   Если (offset == 1)
144     Возвращает 0
146   Иначе
147     Возвращает caster_t(caster_t(this_ptr).offset() + offset).pointer()
149   Ветка препроцессора — #else
150     Объявляет — OffsetType mask = offset == 1;
151     Операция — --mask
152     Объявляет — OffsetType target_offset = caster_t(this_ptr).offset() + offset;
153     Обновляет target_offset операцией &= с mask
154     Возвращает caster_t(target_offset).pointer()
```

<a id="sym-1671328"></a>

## boost::interprocess::ipcdetail::offset_ptr_to_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 165 · function

```
BOOST_INTERPROCESS_FORCEINLINE OffsetType boost::interprocess::ipcdetail::offset_ptr_to_offset(const volatile void * ptr,const volatile void * this_ptr)
```

AST · строки 165–190

```
167 Операция — typedef pointer_offset_caster<void*, OffsetType> caster_t;
168 Ветка препроцессора — #ifndef BOOST_INTERPROCESS_OFFSET_PTR_BRANCHLESS_TO_OFF
170   Если (!ptr)
171     Возвращает 1
173   Иначе
174     Объявляет — OffsetType offset = caster_t(ptr).offset()- caster_t(this_ptr).offset();
175     Вызывает BOOST_ASSERT(offset != 1)
176     Возвращает offset
178   Ветка препроцессора — #else
183     Объявляет — OffsetType offset = caster_t(ptr).offset() - caster_t(this_ptr).offset();
184     Операция — --offset
185     Объявляет — OffsetType mask = ptr == 0;
186     Операция — --mask
187     Обновляет offset операцией &= с mask
188     Возвращает ++offset
```

<a id="sym-1671329"></a>

## boost::interprocess::ipcdetail::offset_ptr_to_offset_from_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 199 · function

```
BOOST_INTERPROCESS_FORCEINLINE OffsetType boost::interprocess::ipcdetail::offset_ptr_to_offset_from_other(const volatile void * this_ptr,const volatile void * other_ptr,OffsetType other_offset)
```

AST · строки 199–224

```
202 Операция — typedef pointer_offset_caster<void*, OffsetType> caster_t;
203 Ветка препроцессора — #ifndef BOOST_INTERPROCESS_OFFSET_PTR_BRANCHLESS_TO_OFF_FROM_OTHER
204   Если (other_offset == 1)
205     Возвращает 1
207   Иначе
208     Объявляет — OffsetType offset = caster_t(other_ptr).offset() - caster_t(this_ptr).offset() + other_offset;
209     Вызывает BOOST_ASSERT(offset != 1)
210     Возвращает offset
212   Ветка препроцессора — #else
213     Объявляет — OffsetType mask = other_offset == 1;
214     Операция — --mask
215     Объявляет — OffsetType offset = caster_t(other_ptr).offset() - caster_t(this_ptr).offset();
216     Обновляет offset операцией &= с mask
217     Возвращает offset + other_offset
```

<a id="sym-1671330"></a>

## boost::interprocess::offset_ptr::unspecified_bool_type_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 283 · function

```
void boost::interprocess::offset_ptr::unspecified_bool_type_func() const
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1671331"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 305 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr()
```

Границы Ctags · строки 305–307

```
307 Пустое тело функции.
```

<a id="sym-1671332"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 311 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(op_nullptr_t)
```

Границы Ctags · строки 311–313

```
313 Пустое тело функции.
```

<a id="sym-1671333"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 318 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(int ipcdetail::op_nat::*)
```

AST · строки 318–320

```
320 Пустое тело функции.
```

<a id="sym-1671334"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 326 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(T * ptr,typename ipcdetail::enable_if<::boost::move_detail::is_convertible<T *,PointedType * >>::type * =0)
```

Границы Ctags · строки 326–332

```
332 Пустое тело функции.
```

<a id="sym-1671335"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 336 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(const offset_ptr & ptr)
```

Границы Ctags · строки 336–338

```
338 Пустое тело функции.
```

<a id="sym-1671336"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 343 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(const offset_ptr<T2,DifferenceType,OffsetType,OffsetAlignment> & ptr,typename ipcdetail::enable_if_convertible_equal_address<T2,PointedType>::type * =0)
```

Границы Ctags · строки 343–349

```
349 Пустое тело функции.
```

<a id="sym-1671337"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 354 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(const offset_ptr<T2,DifferenceType,OffsetType,OffsetAlignment> & ptr,typename ipcdetail::enable_if_convertible_unequal_address<T2,PointedType>::type * =0)
```

Границы Ctags · строки 354–357

```
357 Пустое тело функции.
```

<a id="sym-1671338"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 364 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(const offset_ptr<T2,P2,O2,A2> & r,ipcdetail::static_cast_tag)
```

Границы Ctags · строки 364–366

```
366 Пустое тело функции.
```

<a id="sym-1671339"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 371 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(const offset_ptr<T2,P2,O2,A2> & r,ipcdetail::const_cast_tag)
```

Границы Ctags · строки 371–373

```
373 Пустое тело функции.
```

<a id="sym-1671340"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 378 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(const offset_ptr<T2,P2,O2,A2> & r,ipcdetail::dynamic_cast_tag)
```

Границы Ctags · строки 378–380

```
380 Пустое тело функции.
```

<a id="sym-1671341"></a>

## boost::interprocess::offset_ptr::offset_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 385 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::offset_ptr(const offset_ptr<T2,P2,O2,A2> & r,ipcdetail::reinterpret_cast_tag)
```

Границы Ctags · строки 385–387

```
387 Пустое тело функции.
```

<a id="sym-1671342"></a>

## boost::interprocess::offset_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 391 · function

```
BOOST_INTERPROCESS_FORCEINLINE pointer boost::interprocess::offset_ptr::get() const
```

Границы Ctags · строки 391–392

```
392 Возвращает static_cast<pointer>(ipcdetail::offset_ptr_to_raw_pointer(this, this->internal.m_offset))
```

<a id="sym-1671343"></a>

## boost::interprocess::offset_ptr::get_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 394 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_type boost::interprocess::offset_ptr::get_offset() const
```

AST · строки 394–395

```
395 Возвращает this->internal.m_offset
```

<a id="sym-1671344"></a>

## boost::interprocess::offset_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 399 · function

```
BOOST_INTERPROCESS_FORCEINLINE pointer boost::interprocess::offset_ptr::operator ->() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 399–400

```
400 Возвращает this->get()
```

<a id="sym-1671345"></a>

## boost::interprocess::offset_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 404 · function

```
BOOST_INTERPROCESS_FORCEINLINE reference boost::interprocess::offset_ptr::operator *() const
```

Границы Ctags · строки 404–409

```
406 Объявляет — pointer p = this->get();
407 Объявляет — reference r = *p;
408 Возвращает r
```

<a id="sym-1671346"></a>

## boost::interprocess::offset_ptr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 413 · function

```
BOOST_INTERPROCESS_FORCEINLINE reference boost::interprocess::offset_ptr::operator [](difference_type idx) const
```

Границы Ctags · строки 413–414

```
414 Возвращает this->get()[idx]
```

<a id="sym-1671347"></a>

## boost::interprocess::offset_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 426 · function

```
BOOST_INTERPROCESS_FORCEINLINE typename ipcdetail::enable_if_c<::boost::move_detail::is_convertible<T *,PointedType * >::value,offset_ptr &>::type boost::interprocess::offset_ptr::operator =(T * ptr)
```

AST · строки 426–430

```
428 Записывает в this->internal.m_offset значение ipcdetail::offset_ptr_to_offset<OffsetType>(static_cast<PointedType*>(ptr), this)
429 Возвращает *this
```

<a id="sym-1671348"></a>

## boost::interprocess::offset_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 434 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr & boost::interprocess::offset_ptr::operator =(const offset_ptr & ptr)
```

Границы Ctags · строки 434–438

```
436 Записывает в this->internal.m_offset значение ipcdetail::offset_ptr_to_offset_from_other(this, &ptr, ptr.internal.m_offset)
437 Возвращает *this
```

<a id="sym-1671349"></a>

## boost::interprocess::offset_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 442 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr & boost::interprocess::offset_ptr::operator =(op_nullptr_t)
```

Границы Ctags · строки 442–446

```
444 Записывает в this->internal.m_offset значение 1
445 Возвращает *this
```

<a id="sym-1671350"></a>

## boost::interprocess::offset_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 451 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr & boost::interprocess::offset_ptr::operator =(int ipcdetail::op_nat::*)
```

Границы Ctags · строки 451–455

```
453 Записывает в this->internal.m_offset значение 1
454 Возвращает *this
```

<a id="sym-1671351"></a>

## boost::interprocess::offset_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 468 · function

```
BOOST_INTERPROCESS_FORCEINLINE typename ipcdetail::enable_if_c<::boost::move_detail::is_convertible<T2 *,PointedType * >::value,offset_ptr &>::type boost::interprocess::offset_ptr::operator =(const offset_ptr<T2,DifferenceType,OffsetType,OffsetAlignment> & ptr)
```

AST · строки 468–472

```
470 Вызывает this->assign(ptr, ipcdetail::bool_<ipcdetail::offset_ptr_maintains_address<T2, PointedType>::value>())
471 Возвращает *this
```

<a id="sym-1671352"></a>

## boost::interprocess::offset_ptr::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 478 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr & boost::interprocess::offset_ptr::operator +=(difference_type offset)
```

Границы Ctags · строки 478–479

```
479 Вызывает this->inc_offset(offset * difference_type(sizeof(PointedType)))
479 Возвращает *this
```

<a id="sym-1671353"></a>

## boost::interprocess::offset_ptr::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 483 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr & boost::interprocess::offset_ptr::operator -=(difference_type offset)
```

Границы Ctags · строки 483–484

```
484 Вызывает this->dec_offset(offset * difference_type(sizeof(PointedType)))
484 Возвращает *this
```

<a id="sym-1671354"></a>

## boost::interprocess::offset_ptr::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 488 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr & boost::interprocess::offset_ptr::operator ++(void)
```

Границы Ctags · строки 488–489

```
489 Вызывает this->inc_offset(difference_type(sizeof(PointedType)))
489 Возвращает *this
```

<a id="sym-1671355"></a>

## boost::interprocess::offset_ptr::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 493 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr boost::interprocess::offset_ptr::operator ++(int)
```

Границы Ctags · строки 493–498

```
495 Объявляет — offset_ptr tmp(*this);
496 Вызывает this->inc_offset(sizeof (PointedType))
497 Возвращает tmp
```

<a id="sym-1671356"></a>

## boost::interprocess::offset_ptr::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 502 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr & boost::interprocess::offset_ptr::operator --(void)
```

Границы Ctags · строки 502–503

```
503 Вызывает this->dec_offset(sizeof (PointedType))
503 Возвращает *this
```

<a id="sym-1671357"></a>

## boost::interprocess::offset_ptr::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 507 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr boost::interprocess::offset_ptr::operator --(int)
```

Границы Ctags · строки 507–512

```
509 Объявляет — offset_ptr tmp(*this);
510 Вызывает this->dec_offset(sizeof (PointedType))
511 Возвращает tmp
```

<a id="sym-1671358"></a>

## boost::interprocess::offset_ptr::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 517 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 517–518

```
518 Возвращает this->internal.m_offset != 1? &self_t::unspecified_bool_type_func : 0
```

<a id="sym-1671359"></a>

## boost::interprocess::offset_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 520 · function

```
boost::interprocess::offset_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда this->internal.m_offset и правого операнда 1.

Границы Ctags · строки 520–521

```
521 Возвращает this->internal.m_offset != 1
```

<a id="sym-1671360"></a>

## boost::interprocess::offset_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 526 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::offset_ptr::operator !() const
```

Результат определяет оператор == для левого операнда this->internal.m_offset и правого операнда 1.

Границы Ctags · строки 526–527

```
527 Возвращает this->internal.m_offset == 1
```

<a id="sym-1671361"></a>

## boost::interprocess::offset_ptr::pointer_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 545 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr boost::interprocess::offset_ptr::pointer_to(typename ipcdetail::op_reference<PointedType>::type r)
```

Возвращает результат offset_ptr с аргументами &r. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 545–546

```
546 Возвращает offset_ptr(&r)
```

<a id="sym-1671362"></a>

## boost::interprocess::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 550 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr boost::interprocess::operator +(difference_type diff,offset_ptr right)
```

Границы Ctags · строки 550–551

```
551 Обновляет right операцией += с diff
551 Возвращает right
```

<a id="sym-1671363"></a>

## boost::interprocess::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 555 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr boost::interprocess::operator +(offset_ptr left,difference_type diff)
```

Границы Ctags · строки 555–556

```
556 Обновляет left операцией += с diff
556 Возвращает left
```

<a id="sym-1671364"></a>

## boost::interprocess::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 560 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr boost::interprocess::operator -(offset_ptr left,difference_type diff)
```

Границы Ctags · строки 560–561

```
561 Обновляет left операцией -= с diff
561 Возвращает left
```

<a id="sym-1671365"></a>

## boost::interprocess::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 565 · function

```
BOOST_INTERPROCESS_FORCEINLINE offset_ptr boost::interprocess::operator -(difference_type diff,offset_ptr right)
```

Границы Ctags · строки 565–566

```
566 Обновляет right операцией -= с diff
566 Возвращает right
```

<a id="sym-1671366"></a>

## boost::interprocess::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 570 · function

```
BOOST_INTERPROCESS_FORCEINLINE difference_type boost::interprocess::operator -(const offset_ptr & pt,const offset_ptr & pt2)
```

Границы Ctags · строки 570–571

```
571 Возвращает difference_type(pt.get()- pt2.get())
```

<a id="sym-1671367"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 574 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator ==(const offset_ptr & pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 574–575

```
575 Возвращает pt1.get() == pt2.get()
```

<a id="sym-1671368"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 577 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator !=(const offset_ptr & pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 577–578

```
578 Возвращает pt1.get() != pt2.get()
```

<a id="sym-1671369"></a>

## boost::interprocess::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 580 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator <(const offset_ptr & pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 580–581

```
581 Возвращает pt1.get() < pt2.get()
```

<a id="sym-1671370"></a>

## boost::interprocess::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 583 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator <=(const offset_ptr & pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 583–584

```
584 Возвращает pt1.get() <= pt2.get()
```

<a id="sym-1671371"></a>

## boost::interprocess::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 586 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator >(const offset_ptr & pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 586–587

```
587 Возвращает pt1.get() > pt2.get()
```

<a id="sym-1671372"></a>

## boost::interprocess::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 589 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator >=(const offset_ptr & pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 589–590

```
590 Возвращает pt1.get() >= pt2.get()
```

<a id="sym-1671373"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 593 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator ==(pointer pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 593–594

```
594 Возвращает pt1 == pt2.get()
```

<a id="sym-1671374"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 596 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator !=(pointer pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 596–597

```
597 Возвращает pt1 != pt2.get()
```

<a id="sym-1671375"></a>

## boost::interprocess::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 599 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator <(pointer pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 599–600

```
600 Возвращает pt1 < pt2.get()
```

<a id="sym-1671376"></a>

## boost::interprocess::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 602 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator <=(pointer pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 602–603

```
603 Возвращает pt1 <= pt2.get()
```

<a id="sym-1671377"></a>

## boost::interprocess::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 605 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator >(pointer pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 605–606

```
606 Возвращает pt1 > pt2.get()
```

<a id="sym-1671378"></a>

## boost::interprocess::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 608 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator >=(pointer pt1,const offset_ptr & pt2)
```

Границы Ctags · строки 608–609

```
609 Возвращает pt1 >= pt2.get()
```

<a id="sym-1671379"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 612 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator ==(const offset_ptr & pt1,pointer pt2)
```

Границы Ctags · строки 612–613

```
613 Возвращает pt1.get() == pt2
```

<a id="sym-1671380"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 615 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator !=(const offset_ptr & pt1,pointer pt2)
```

Границы Ctags · строки 615–616

```
616 Возвращает pt1.get() != pt2
```

<a id="sym-1671381"></a>

## boost::interprocess::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 618 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator <(const offset_ptr & pt1,pointer pt2)
```

Границы Ctags · строки 618–619

```
619 Возвращает pt1.get() < pt2
```

<a id="sym-1671382"></a>

## boost::interprocess::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 621 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator <=(const offset_ptr & pt1,pointer pt2)
```

Границы Ctags · строки 621–622

```
622 Возвращает pt1.get() <= pt2
```

<a id="sym-1671383"></a>

## boost::interprocess::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 624 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator >(const offset_ptr & pt1,pointer pt2)
```

Границы Ctags · строки 624–625

```
625 Возвращает pt1.get() > pt2
```

<a id="sym-1671384"></a>

## boost::interprocess::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 627 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::operator >=(const offset_ptr & pt1,pointer pt2)
```

Границы Ctags · строки 627–628

```
628 Возвращает pt1.get() >= pt2
```

<a id="sym-1671385"></a>

## boost::interprocess::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 630 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::swap(offset_ptr & left,offset_ptr & right)
```

Границы Ctags · строки 630–635

```
632 Объявляет — pointer ptr = right.get();
633 Записывает в right значение left
634 Записывает в left значение ptr
```

<a id="sym-1671386"></a>

## boost::interprocess::offset_ptr::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 639 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::offset_ptr::assign(const offset_ptr<T2,DifferenceType,OffsetType,OffsetAlignment> & ptr,ipcdetail::bool_<true>)
```

Границы Ctags · строки 639–642

```
641 Записывает в this->internal.m_offset значение ipcdetail::offset_ptr_to_offset_from_other<OffsetType>(this, &ptr, ptr.get_offset())
```

<a id="sym-1671387"></a>

## boost::interprocess::offset_ptr::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 645 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::offset_ptr::assign(const offset_ptr<T2,DifferenceType,OffsetType,OffsetAlignment> & ptr,ipcdetail::bool_<false>)
```

Границы Ctags · строки 645–648

```
647 Записывает в this->internal.m_offset значение ipcdetail::offset_ptr_to_offset<OffsetType>(static_cast<PointedType*>(ptr.get()), this)
```

<a id="sym-1671388"></a>

## boost::interprocess::offset_ptr::inc_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 651 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::offset_ptr::inc_offset(DifferenceType bytes)
```

Границы Ctags · строки 651–652

```
652 Обновляет internal.m_offset операцией += с OffsetType(bytes)
```

<a id="sym-1671389"></a>

## boost::interprocess::offset_ptr::dec_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 654 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::offset_ptr::dec_offset(DifferenceType bytes)
```

Границы Ctags · строки 654–655

```
655 Обновляет internal.m_offset операцией -= с OffsetType(bytes)
```

<a id="sym-1671390"></a>

## boost::interprocess::offset_ptr::priv_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 660 · function

```
BOOST_INTERPROCESS_FORCEINLINE const OffsetType & boost::interprocess::offset_ptr::priv_offset() const
```

Границы Ctags · строки 660–661

```
661 Возвращает internal.m_offset
```

<a id="sym-1671391"></a>

## boost::interprocess::offset_ptr::priv_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 663 · function

```
BOOST_INTERPROCESS_FORCEINLINE OffsetType & boost::interprocess::offset_ptr::priv_offset()
```

Границы Ctags · строки 663–664

```
664 Возвращает internal.m_offset
```

<a id="sym-1671392"></a>

## boost::interprocess::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 672 · function

```
std::basic_ostream<E,T> & boost::interprocess::operator <<(std::basic_ostream<E,T> & os,offset_ptr<W,X,Y,Z> const & p)
```

Границы Ctags · строки 672–674

```
674 Возвращает os << p.get_offset()
```

<a id="sym-1671393"></a>

## boost::interprocess::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 679 · function

```
std::basic_istream<E,T> & boost::interprocess::operator >>(std::basic_istream<E,T> & is,offset_ptr<W,X,Y,Z> & p)
```

Границы Ctags · строки 679–681

```
681 Возвращает is >> p.get_offset()
```

<a id="sym-1671394"></a>

## boost::interprocess::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 686 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr<T1,P1,O1,A1> boost::interprocess::static_pointer_cast(const boost::interprocess::offset_ptr<T2,P2,O2,A2> & r)
```

AST · строки 686–690

```
688 Возвращает boost::interprocess::offset_ptr<T1, P1, O1, A1> (r, boost::interprocess::ipcdetail::static_cast_tag())
```

<a id="sym-1671395"></a>

## boost::interprocess::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 695 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr<T1,P1,O1,A1> boost::interprocess::const_pointer_cast(const boost::interprocess::offset_ptr<T2,P2,O2,A2> & r)
```

AST · строки 695–699

```
697 Возвращает boost::interprocess::offset_ptr<T1, P1, O1, A1> (r, boost::interprocess::ipcdetail::const_cast_tag())
```

<a id="sym-1671396"></a>

## boost::interprocess::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 704 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr<T1,P1,O1,A1> boost::interprocess::dynamic_pointer_cast(const boost::interprocess::offset_ptr<T2,P2,O2,A2> & r)
```

AST · строки 704–708

```
706 Возвращает boost::interprocess::offset_ptr<T1, P1, O1, A1> (r, boost::interprocess::ipcdetail::dynamic_cast_tag())
```

<a id="sym-1671397"></a>

## boost::interprocess::reinterpret_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 713 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::offset_ptr<T1,P1,O1,A1> boost::interprocess::reinterpret_pointer_cast(const boost::interprocess::offset_ptr<T2,P2,O2,A2> & r)
```

AST · строки 713–717

```
715 Возвращает boost::interprocess::offset_ptr<T1, P1, O1, A1> (r, boost::interprocess::ipcdetail::reinterpret_cast_tag())
```

<a id="sym-1671398"></a>

## boost::interprocess::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 746 · function

```
BOOST_INTERPROCESS_FORCEINLINE T * boost::interprocess::to_raw_pointer(boost::interprocess::offset_ptr<T,P,O,A> const & p)
```

Возвращает результат ipcdetail::to_raw_pointer с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–747

```
747 Возвращает ipcdetail::to_raw_pointer(p)
```

<a id="sym-1671399"></a>

## boost::intrusive::pointer_plus_bits::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 791 · function

```
BOOST_INTERPROCESS_FORCEINLINE pointer boost::intrusive::pointer_plus_bits::get_pointer(const pointer & n)
```

Границы Ctags · строки 791–797

```
793 Объявляет — pointer p;
794 Объявляет — O const tmp_off = n.priv_offset() & ~Mask;
795 Записывает в p.priv_offset() значение boost::interprocess::ipcdetail::offset_ptr_to_offset_from_other(&p, &n, tmp_off)
796 Возвращает p
```

<a id="sym-1671400"></a>

## boost::intrusive::pointer_plus_bits::set_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 799 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::intrusive::pointer_plus_bits::set_pointer(pointer & n,const pointer & p)
```

Границы Ctags · строки 799–805

```
801 Вызывает BOOST_ASSERT(0 == (get_bits)(p))
802 Объявляет — O const stored_bits = n.priv_offset() & Mask;
803 Записывает в n значение p
804 Обновляет n.priv_offset() операцией |= с stored_bits
```

<a id="sym-1671401"></a>

## boost::intrusive::pointer_plus_bits::get_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 807 · function

```
BOOST_INTERPROCESS_FORCEINLINE std::size_t boost::intrusive::pointer_plus_bits::get_bits(const pointer & n)
```

Границы Ctags · строки 807–810

```
809 Возвращает std::size_t((n.priv_offset() & Mask) >> 1u)
```

<a id="sym-1671402"></a>

## boost::intrusive::pointer_plus_bits::set_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/offset_ptr.hpp, строка 812 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::intrusive::pointer_plus_bits::set_bits(pointer & n,std::size_t const b)
```

Границы Ctags · строки 812–819

```
814 Вызывает BOOST_ASSERT(b < (std::size_t(1) << NumBits))
815 Объявляет — O tmp = n.priv_offset();
816 Обновляет tmp операцией &= с ~Mask
817 Обновляет tmp операцией |= с O(b << 1u)
818 Записывает в n.priv_offset() значение tmp
```

<a id="sym-1671403"></a>

## boost::interprocess::permissions::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/permissions.hpp, строка 86 · function

```
boost::interprocess::permissions::permissions(os_permissions_type type)
```

AST · строки 86–88

```
87 Инициализирует — : m_perm(type)
88 Пустое тело функции.
```

<a id="sym-1671404"></a>

## boost::interprocess::permissions::permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/permissions.hpp, строка 93 · function

```
boost::interprocess::permissions::permissions()
```

Передаёт управление set_default без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 93–94

```
94 Вызывает set_default()
```

<a id="sym-1671405"></a>

## boost::interprocess::permissions::set_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/permissions.hpp, строка 99 · function

```
void boost::interprocess::permissions::set_default()
```

Границы Ctags · строки 99–106

```
101 Ветка препроцессора — #if defined (BOOST_INTERPROCESS_WINDOWS)
102   Записывает в m_perm значение 0
103   Ветка препроцессора — #else
104     Записывает в m_perm значение 0644
```

<a id="sym-1671406"></a>

## boost::interprocess::permissions::set_unrestricted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/permissions.hpp, строка 110 · function

```
void boost::interprocess::permissions::set_unrestricted()
```

AST · строки 110–117

```
112 Ветка препроцессора — #if defined (BOOST_INTERPROCESS_WINDOWS)
113   Записывает в m_perm значение &ipcdetail::unrestricted_permissions_holder<0>::unrestricted
114   Ветка препроцессора — #else
115     Записывает в m_perm значение 0666
```

<a id="sym-1671407"></a>

## boost::interprocess::permissions::set_permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/permissions.hpp, строка 121 · function

```
void boost::interprocess::permissions::set_permissions(os_permissions_type perm)
```

Выполняет присваивание m_perm из perm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–122

```
122 Записывает в m_perm значение perm
```

<a id="sym-1671408"></a>

## boost::interprocess::permissions::get_permissions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/permissions.hpp, строка 126 · function

```
os_permissions_type boost::interprocess::permissions::get_permissions() const
```

AST · строки 126–127

```
127 Возвращает m_perm
```

<a id="sym-1671409"></a>

## boost::interprocess::segment_manager_base::segment_manager_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 105 · function

```
boost::interprocess::segment_manager_base::segment_manager_base(size_type sz,size_type reserved_bytes)
```

AST · строки 105–109

```
106 Инициализирует — : MemoryAlgorithm(sz, reserved_bytes)
108 Вызывает BOOST_ASSERT((sizeof(segment_manager_base<MemoryAlgorithm>) == sizeof(MemoryAlgorithm)))
```

<a id="sym-1671410"></a>

## boost::interprocess::segment_manager_base::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 113 · function

```
size_type boost::interprocess::segment_manager_base::get_size() const
```

Возвращает результат MemoryAlgorithm::get_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–114

```
114 Возвращает MemoryAlgorithm::get_size()
```

<a id="sym-1671411"></a>

## boost::interprocess::segment_manager_base::get_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 118 · function

```
size_type boost::interprocess::segment_manager_base::get_free_memory() const
```

Возвращает результат MemoryAlgorithm::get_free_memory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–119

```
119 Возвращает MemoryAlgorithm::get_free_memory()
```

<a id="sym-1671412"></a>

## boost::interprocess::segment_manager_base::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 123 · function

```
size_type boost::interprocess::segment_manager_base::get_min_size(size_type size)
```

Возвращает результат MemoryAlgorithm::get_min_size с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–124

```
124 Возвращает MemoryAlgorithm::get_min_size(size)
```

<a id="sym-1671413"></a>

## boost::interprocess::segment_manager_base::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 128 · function

```
void * boost::interprocess::segment_manager_base::allocate(size_type nbytes,const std::nothrow_t &)
```

Возвращает результат MemoryAlgorithm::allocate с аргументами nbytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–129

```
129 Возвращает MemoryAlgorithm::allocate(nbytes)
```

<a id="sym-1671414"></a>

## boost::interprocess::segment_manager_base::get_memory_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 135 · function

```
MemoryAlgorithm & boost::interprocess::segment_manager_base::get_memory_algorithm()
```

Границы Ctags · строки 135–136

```
136 Возвращает static_cast<MemoryAlgorithm&>(*this)
```

<a id="sym-1671415"></a>

## boost::interprocess::segment_manager_base::get_memory_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 142 · function

```
const MemoryAlgorithm & boost::interprocess::segment_manager_base::get_memory_algorithm() const
```

Границы Ctags · строки 142–143

```
143 Возвращает static_cast<const MemoryAlgorithm&>(*this)
```

<a id="sym-1671416"></a>

## boost::interprocess::segment_manager_base::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 150 · function

```
void boost::interprocess::segment_manager_base::allocate_many(size_type elem_bytes,size_type n_elements,multiallocation_chain & chain)
```

AST · строки 150–157

```
152 Объявляет — size_type prev_size = chain.size();
153 Вызывает MemoryAlgorithm::allocate_many(elem_bytes, n_elements, chain)
154 Если (!elem_bytes || chain.size() == prev_size)
155   Выбрасывает исключение — throw bad_alloc();
```

<a id="sym-1671417"></a>

## boost::interprocess::segment_manager_base::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 161 · function

```
void boost::interprocess::segment_manager_base::allocate_many(const size_type * element_lengths,size_type n_elements,size_type sizeof_element,multiallocation_chain & chain)
```

AST · строки 161–168

```
163 Объявляет — size_type prev_size = chain.size();
164 Вызывает MemoryAlgorithm::allocate_many(element_lengths, n_elements, sizeof_element, chain)
165 Если (!sizeof_element || chain.size() == prev_size)
166   Выбрасывает исключение — throw bad_alloc();
```

<a id="sym-1671418"></a>

## boost::interprocess::segment_manager_base::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 172 · function

```
void boost::interprocess::segment_manager_base::allocate_many(const std::nothrow_t &,size_type elem_bytes,size_type n_elements,multiallocation_chain & chain)
```

Передаёт управление MemoryAlgorithm::allocate_many с аргументами elem_bytes, n_elements, chain. Сам вызов записан как отдельная инструкция.

AST · строки 172–173

```
173 Вызывает MemoryAlgorithm::allocate_many(elem_bytes, n_elements, chain)
```

<a id="sym-1671419"></a>

## boost::interprocess::segment_manager_base::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 178 · function

```
void boost::interprocess::segment_manager_base::allocate_many(const std::nothrow_t &,const size_type * elem_sizes,size_type n_elements,size_type sizeof_element,multiallocation_chain & chain)
```

Передаёт управление MemoryAlgorithm::allocate_many с аргументами elem_sizes, n_elements, sizeof_element, chain. Сам вызов записан как отдельная инструкция.

AST · строки 178–179

```
179 Вызывает MemoryAlgorithm::allocate_many(elem_sizes, n_elements, sizeof_element, chain)
```

<a id="sym-1671420"></a>

## boost::interprocess::segment_manager_base::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 183 · function

```
void boost::interprocess::segment_manager_base::deallocate_many(multiallocation_chain & chain)
```

Передаёт управление MemoryAlgorithm::deallocate_many с аргументами chain. Сам вызов записан как отдельная инструкция.

AST · строки 183–184

```
184 Вызывает MemoryAlgorithm::deallocate_many(chain)
```

<a id="sym-1671421"></a>

## boost::interprocess::segment_manager_base::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 190 · function

```
void * boost::interprocess::segment_manager_base::allocate(size_type nbytes)
```

AST · строки 190–196

```
192 Объявляет — void * ret = MemoryAlgorithm::allocate(nbytes);
193 Если (!ret)
194   Выбрасывает исключение — throw bad_alloc();
195 Возвращает ret
```

<a id="sym-1671422"></a>

## boost::interprocess::segment_manager_base::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 200 · function

```
void * boost::interprocess::segment_manager_base::allocate_aligned(size_type nbytes,size_type alignment,const std::nothrow_t &)
```

Возвращает результат MemoryAlgorithm::allocate_aligned с аргументами nbytes, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–201

```
201 Возвращает MemoryAlgorithm::allocate_aligned(nbytes, alignment)
```

<a id="sym-1671423"></a>

## boost::interprocess::segment_manager_base::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 205 · function

```
void * boost::interprocess::segment_manager_base::allocate_aligned(size_type nbytes,size_type alignment)
```

AST · строки 205–211

```
207 Объявляет — void * ret = MemoryAlgorithm::allocate_aligned(nbytes, alignment);
208 Если (!ret)
209   Выбрасывает исключение — throw bad_alloc();
210 Возвращает ret
```

<a id="sym-1671424"></a>

## boost::interprocess::segment_manager_base::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 216 · function

```
T * boost::interprocess::segment_manager_base::allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,T * & reuse)
```

AST · строки 216–224

```
219 Объявляет — T *ret = MemoryAlgorithm::allocation_command (command | boost::interprocess::nothrow_allocation, limit_size, prefer_in_recvd_out_size, reuse);
221 Если (!(command & boost::interprocess::nothrow_allocation) && !ret)
222   Выбрасывает исключение — throw bad_alloc();
223 Возвращает ret
```

<a id="sym-1671425"></a>

## boost::interprocess::segment_manager_base::raw_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 226 · function

```
void * boost::interprocess::segment_manager_base::raw_allocation_command(boost::interprocess::allocation_type command,size_type limit_objects,size_type & prefer_in_recvd_out_size,void * & reuse,size_type sizeof_object=1)
```

AST · строки 226–235

```
229 Объявляет — void *ret = MemoryAlgorithm::raw_allocation_command ( command | boost::interprocess::nothrow_allocation, limit_objects, prefer_in_recvd_out_size, reuse, sizeof_object);
232 Если (!(command & boost::interprocess::nothrow_allocation) && !ret)
233   Выбрасывает исключение — throw bad_alloc();
234 Возвращает ret
```

<a id="sym-1671426"></a>

## boost::interprocess::segment_manager_base::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 241 · function

```
void boost::interprocess::segment_manager_base::deallocate(void * addr)
```

Передаёт управление MemoryAlgorithm::deallocate с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 241–242

```
242 Вызывает MemoryAlgorithm::deallocate(addr)
```

<a id="sym-1671427"></a>

## boost::interprocess::segment_manager_base::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 246 · function

```
void boost::interprocess::segment_manager_base::grow(size_type extra_size)
```

AST · строки 246–251

```
249 Вызывает BOOST_INTERPROCESS_STATIC_ASSERT(!(ipcdetail::is_same<void*, void_pointer>::value))
250 Вызывает MemoryAlgorithm::grow(extra_size)
```

<a id="sym-1671428"></a>

## boost::interprocess::segment_manager_base::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 255 · function

```
void boost::interprocess::segment_manager_base::shrink_to_fit()
```

Передаёт управление MemoryAlgorithm::shrink_to_fit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–256

```
256 Вызывает MemoryAlgorithm::shrink_to_fit()
```

<a id="sym-1671429"></a>

## boost::interprocess::segment_manager_base::all_memory_deallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 260 · function

```
bool boost::interprocess::segment_manager_base::all_memory_deallocated()
```

Возвращает результат MemoryAlgorithm::all_memory_deallocated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–261

```
261 Возвращает MemoryAlgorithm::all_memory_deallocated()
```

<a id="sym-1671430"></a>

## boost::interprocess::segment_manager_base::check_sanity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 265 · function

```
bool boost::interprocess::segment_manager_base::check_sanity()
```

Возвращает результат MemoryAlgorithm::check_sanity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–266

```
266 Возвращает MemoryAlgorithm::check_sanity()
```

<a id="sym-1671431"></a>

## boost::interprocess::segment_manager_base::zero_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 270 · function

```
void boost::interprocess::segment_manager_base::zero_free_memory()
```

Передаёт управление MemoryAlgorithm::zero_free_memory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–271

```
271 Вызывает MemoryAlgorithm::zero_free_memory()
```

<a id="sym-1671432"></a>

## boost::interprocess::segment_manager_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 274 · function

```
size_type boost::interprocess::segment_manager_base::size(const void * ptr) const
```

Возвращает результат MemoryAlgorithm::size с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–275

```
275 Возвращает MemoryAlgorithm::size(ptr)
```

<a id="sym-1671433"></a>

## boost::interprocess::segment_manager::segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 302 · prototype

```
boost::interprocess::segment_manager::segment_manager()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671434"></a>

## boost::interprocess::segment_manager::segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 303 · prototype

```
boost::interprocess::segment_manager::segment_manager(const segment_manager &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671435"></a>

## boost::interprocess::segment_manager::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 304 · prototype

```
segment_manager & boost::interprocess::segment_manager::operator =(const segment_manager &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671436"></a>

## boost::interprocess::segment_manager::segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 371 · function

```
boost::interprocess::segment_manager::segment_manager(size_type segment_size)
```

AST · строки 371–383

```
372 Инициализирует — : segment_manager_base_t(segment_size, priv_get_reserved_bytes()) , m_header(static_cast<segment_manager_base_t*>(get_this_pointer()))
375 Операция — (void) anonymous_instance
375 Операция — (void) unique_instance
377 Объявляет — const void * const this_addr = this;
378 Объявляет — const void *const segm_addr = static_cast<segment_manager_base_t*>(this);
379 Операция — (void)this_addr
379 Операция — (void)segm_addr
380 Вызывает BOOST_ASSERT( this_addr == segm_addr)
381 Объявляет — const std::size_t void_ptr_alignment = boost::move_detail::alignment_of<void_pointer>::value;
381 Операция — (void)void_ptr_alignment
382 Вызывает BOOST_ASSERT((0 == (std::size_t)this_addr % boost::move_detail::alignment_of<segment_manager>::value))
```

<a id="sym-1671437"></a>

## boost::interprocess::segment_manager::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 389 · function

```
std::pair<T *,size_type> boost::interprocess::segment_manager::find(char_ptr_holder_t name)
```

AST · строки 389–390

```
390 Возвращает this->priv_find_impl<T>(name, true)
```

<a id="sym-1671438"></a>

## boost::interprocess::segment_manager::find_no_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 398 · function

```
std::pair<T *,size_type> boost::interprocess::segment_manager::find_no_lock(char_ptr_holder_t name)
```

AST · строки 398–399

```
399 Возвращает this->priv_find_impl<T>(name, false)
```

<a id="sym-1671439"></a>

## boost::interprocess::segment_manager::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 405 · function

```
construct_proxy<T>::type boost::interprocess::segment_manager::construct(char_ptr_holder_t name)
```

AST с фрагментами · строки 405–406

```
406 Возвращает typename construct_proxy<T>::type (this, name, false, true)
```

<a id="sym-1671440"></a>

## boost::interprocess::segment_manager::find_or_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 411 · function

```
construct_proxy<T>::type boost::interprocess::segment_manager::find_or_construct(char_ptr_holder_t name)
```

AST с фрагментами · строки 411–412

```
412 Возвращает typename construct_proxy<T>::type (this, name, true, true)
```

<a id="sym-1671441"></a>

## boost::interprocess::segment_manager::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 418 · function

```
construct_proxy<T>::type boost::interprocess::segment_manager::construct(char_ptr_holder_t name,const std::nothrow_t &)
```

AST с фрагментами · строки 418–419

```
419 Возвращает typename construct_proxy<T>::type (this, name, false, false)
```

<a id="sym-1671442"></a>

## boost::interprocess::segment_manager::find_or_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 425 · function

```
construct_proxy<T>::type boost::interprocess::segment_manager::find_or_construct(char_ptr_holder_t name,const std::nothrow_t &)
```

AST с фрагментами · строки 425–426

```
426 Возвращает typename construct_proxy<T>::type (this, name, true, false)
```

<a id="sym-1671443"></a>

## boost::interprocess::segment_manager::construct_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 431 · function

```
construct_iter_proxy<T>::type boost::interprocess::segment_manager::construct_it(char_ptr_holder_t name)
```

AST с фрагментами · строки 431–432

```
432 Возвращает typename construct_iter_proxy<T>::type (this, name, false, true)
```

<a id="sym-1671444"></a>

## boost::interprocess::segment_manager::find_or_construct_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 438 · function

```
construct_iter_proxy<T>::type boost::interprocess::segment_manager::find_or_construct_it(char_ptr_holder_t name)
```

AST с фрагментами · строки 438–439

```
439 Возвращает typename construct_iter_proxy<T>::type (this, name, true, true)
```

<a id="sym-1671445"></a>

## boost::interprocess::segment_manager::construct_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 445 · function

```
construct_iter_proxy<T>::type boost::interprocess::segment_manager::construct_it(char_ptr_holder_t name,const std::nothrow_t &)
```

AST с фрагментами · строки 445–446

```
446 Возвращает typename construct_iter_proxy<T>::type (this, name, false, false)
```

<a id="sym-1671446"></a>

## boost::interprocess::segment_manager::find_or_construct_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 452 · function

```
construct_iter_proxy<T>::type boost::interprocess::segment_manager::find_or_construct_it(char_ptr_holder_t name,const std::nothrow_t &)
```

AST с фрагментами · строки 452–453

```
453 Возвращает typename construct_iter_proxy<T>::type (this, name, true, false)
```

<a id="sym-1671447"></a>

## boost::interprocess::segment_manager::atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 459 · function

```
void boost::interprocess::segment_manager::atomic_func(Func & f)
```

AST · строки 459–460

```
460 Объявляет — scoped_lock<rmutex> guard(m_header);
460 Вызывает f()
```

<a id="sym-1671448"></a>

## boost::interprocess::segment_manager::try_atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 468 · function

```
bool boost::interprocess::segment_manager::try_atomic_func(Func & f)
```

AST · строки 468–478

```
470 Объявляет — scoped_lock<rmutex> guard(m_header, try_to_lock);
471 Если (guard)
472   Вызывает f()
473   Возвращает true
475 Иначе
476   Возвращает false
```

<a id="sym-1671449"></a>

## boost::interprocess::segment_manager::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 483 · function

```
bool boost::interprocess::segment_manager::destroy(char_ptr_holder_t name)
```

AST · строки 483–493

```
485 Вызывает BOOST_ASSERT(!name.is_anonymous())
487 Если (name.is_unique())
488   Возвращает this->priv_generic_named_destroy<T, char>(typeid(T).name(), m_header.m_unique_index)
490 Иначе
491   Возвращает this->priv_generic_named_destroy<T, CharType>(name.get(), m_header.m_named_index)
```

<a id="sym-1671450"></a>

## boost::interprocess::segment_manager::destroy_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 498 · function

```
void boost::interprocess::segment_manager::destroy_ptr(const T * p)
```

Передаёт управление priv_destroy_ptr с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает priv_destroy_ptr(p)
```

<a id="sym-1671451"></a>

## boost::interprocess::segment_manager::get_instance_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 506 · function

```
const CharType * boost::interprocess::segment_manager::get_instance_name(const T * ptr)
```

AST · строки 506–507

```
507 Возвращает priv_get_instance_name(block_header_t::block_header_from_value(ptr))
```

<a id="sym-1671452"></a>

## boost::interprocess::segment_manager::get_instance_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 512 · function

```
size_type boost::interprocess::segment_manager::get_instance_length(const T * ptr)
```

AST · строки 512–513

```
513 Возвращает priv_get_instance_length(block_header_t::block_header_from_value(ptr), sizeof(T))
```

<a id="sym-1671453"></a>

## boost::interprocess::segment_manager::get_instance_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 518 · function

```
instance_type boost::interprocess::segment_manager::get_instance_type(const T * ptr)
```

AST · строки 518–519

```
519 Возвращает priv_get_instance_type(block_header_t::block_header_from_value(ptr))
```

<a id="sym-1671454"></a>

## boost::interprocess::segment_manager::reserve_named_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 524 · function

```
void boost::interprocess::segment_manager::reserve_named_objects(size_type num)
```

AST · строки 524–530

```
527 Объявляет — scoped_lock<rmutex> guard(m_header);
529 Вызывает m_header.m_named_index.reserve(num)
```

<a id="sym-1671455"></a>

## boost::interprocess::segment_manager::reserve_unique_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 535 · function

```
void boost::interprocess::segment_manager::reserve_unique_objects(size_type num)
```

AST · строки 535–541

```
538 Объявляет — scoped_lock<rmutex> guard(m_header);
540 Вызывает m_header.m_unique_index.reserve(num)
```

<a id="sym-1671456"></a>

## boost::interprocess::segment_manager::shrink_to_fit_indexes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 545 · function

```
void boost::interprocess::segment_manager::shrink_to_fit_indexes()
```

AST · строки 545–552

```
548 Объявляет — scoped_lock<rmutex> guard(m_header);
550 Вызывает m_header.m_named_index.shrink_to_fit()
551 Вызывает m_header.m_unique_index.shrink_to_fit()
```

<a id="sym-1671457"></a>

## boost::interprocess::segment_manager::get_num_named_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 556 · function

```
size_type boost::interprocess::segment_manager::get_num_named_objects()
```

AST · строки 556–562

```
559 Объявляет — scoped_lock<rmutex> guard(m_header);
561 Возвращает m_header.m_named_index.size()
```

<a id="sym-1671458"></a>

## boost::interprocess::segment_manager::get_num_unique_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 566 · function

```
size_type boost::interprocess::segment_manager::get_num_unique_objects()
```

AST · строки 566–572

```
569 Объявляет — scoped_lock<rmutex> guard(m_header);
571 Возвращает m_header.m_unique_index.size()
```

<a id="sym-1671459"></a>

## boost::interprocess::segment_manager::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 576 · function

```
size_type boost::interprocess::segment_manager::get_min_size()
```

AST · строки 576–577

```
577 Возвращает segment_manager_base_t::get_min_size(priv_get_reserved_bytes())
```

<a id="sym-1671460"></a>

## boost::interprocess::segment_manager::named_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 581 · function

```
const_named_iterator boost::interprocess::segment_manager::named_begin() const
```

AST · строки 581–585

```
583 Возвращает (make_transform_iterator) (m_header.m_named_index.begin(), named_transform())
```

<a id="sym-1671461"></a>

## boost::interprocess::segment_manager::named_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 589 · function

```
const_named_iterator boost::interprocess::segment_manager::named_end() const
```

AST · строки 589–593

```
591 Возвращает (make_transform_iterator) (m_header.m_named_index.end(), named_transform())
```

<a id="sym-1671462"></a>

## boost::interprocess::segment_manager::unique_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 597 · function

```
const_unique_iterator boost::interprocess::segment_manager::unique_begin() const
```

AST · строки 597–601

```
599 Возвращает (make_transform_iterator) (m_header.m_unique_index.begin(), unique_transform())
```

<a id="sym-1671463"></a>

## boost::interprocess::segment_manager::unique_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 605 · function

```
const_unique_iterator boost::interprocess::segment_manager::unique_end() const
```

AST · строки 605–609

```
607 Возвращает (make_transform_iterator) (m_header.m_unique_index.end(), unique_transform())
```

<a id="sym-1671464"></a>

## boost::interprocess::segment_manager::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 623 · function

```
allocator<T>::type boost::interprocess::segment_manager::get_allocator()
```

AST с фрагментами · строки 623–624

```
624 Возвращает typename allocator<T>::type(this)
```

<a id="sym-1671465"></a>

## boost::interprocess::segment_manager::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 638 · function

```
deleter<T>::type boost::interprocess::segment_manager::get_deleter()
```

AST с фрагментами · строки 638–639

```
639 Возвращает typename deleter<T>::type(this)
```

<a id="sym-1671466"></a>

## boost::interprocess::segment_manager::generic_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 647 · function

```
Proxy::object_type * boost::interprocess::segment_manager::generic_construct(Proxy & pr,const CharType * name,size_type num,bool try2find,bool dothrow)
```

AST · строки 647–667

```
650 Операция — typedef typename Proxy::object_type object_type;
653 Если (num > ((size_type)-1)/sizeof(object_type))
654   Возвращает ipcdetail::null_or_bad_alloc<object_type>(dothrow)
656 Если (name == 0)
657   Возвращает this->priv_anonymous_construct(pr, num, dothrow)
659 Иначе
659   Если (name == reinterpret_cast<const CharType*>(-1))
660     Возвращает this->priv_generic_named_construct (pr, unique_type, typeid(object_type).name(), num, try2find, dothrow, m_header.m_unique_index)
663   Иначе
664     Возвращает this->priv_generic_named_construct (pr, named_type, name, num, try2find, dothrow, m_header.m_named_index)
```

<a id="sym-1671467"></a>

## boost::interprocess::segment_manager::priv_find_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 674 · function

```
std::pair<T *,size_type> boost::interprocess::segment_manager::priv_find_impl(const CharType * name,bool lock)
```

AST · строки 674–688

```
677 Вызывает BOOST_ASSERT(name != 0)
678 Объявляет — size_type sz;
679 Объявляет — void *ret;
681 Если (name == reinterpret_cast<const CharType*>(-1))
682   Записывает в ret значение priv_generic_find<T>(typeid(T).name(), m_header.m_unique_index, sz, lock)
684 Иначе
685   Записывает в ret значение priv_generic_find<T>(name, m_header.m_named_index, sz, lock)
687 Возвращает std::pair<T*, size_type>(static_cast<T*>(ret), sz)
```

<a id="sym-1671468"></a>

## boost::interprocess::segment_manager::priv_find_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 694 · function

```
std::pair<T *,size_type> boost::interprocess::segment_manager::priv_find_impl(const ipcdetail::unique_instance_t *,bool lock)
```

AST · строки 694–699

```
696 Объявляет — size_type size;
697 Объявляет — void *ret = priv_generic_find<T>(typeid(T).name(), m_header.m_unique_index, size, lock);
698 Возвращает std::pair<T*, size_type>(static_cast<T*>(ret), size)
```

<a id="sym-1671469"></a>

## boost::interprocess::segment_manager::priv_anonymous_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 703 · function

```
Proxy::object_type * boost::interprocess::segment_manager::priv_anonymous_construct(Proxy pr,size_type num,bool dothrow)
```

AST с фрагментами · строки 703–744

```
705 Операция — typedef typename Proxy::object_type object_type;
706 Объявляет — BOOST_CONSTEXPR_OR_CONST std::size_t t_alignment = boost::move_detail::alignment_of<object_type>::value;
707 Объявляет — block_header_t block_info ( size_type(sizeof(object_type)*num) , size_type(t_alignment) , anonymous_type , 1 , 0);
714 Объявляет — const std::size_t total_size = block_info.template total_anonymous_size<t_alignment>();
715 Ветка препроцессора — #if (BOOST_INTERPROCESS_SEGMENT_MANAGER_ABI < 2)
716   Объявляет — void *ptr_struct = this->allocate(total_size, nothrow<>::get());
717   Ветка препроцессора — #else
718     Объявляет — void* ptr_struct = this->allocate_aligned(total_size, t_alignment, nothrow<>::get());
720 Если (!ptr_struct)
721   Возвращает ipcdetail::null_or_bad_alloc<object_type>(dothrow)
725 Объявляет — ipcdetail::mem_algo_deallocator<segment_manager_base_type> mem (ptr_struct, *static_cast<segment_manager_base_type*>(this));
729 Объявляет — const std::size_t front_space = block_header_t::template front_space_without_header<t_alignment>();
731 Объявляет — block_header_t * const hdr = ::new((char*)ptr_struct + front_space, boost_container_new_t()) block_header_t(block_info);
732 Вызывает BOOST_ASSERT(is_ptr_aligned(hdr))
733 Объявляет — void *ptr = 0;
734 Записывает в ptr значение hdr->value()
737 Вызывает pr.construct_n(ptr, num)
740 Вызывает mem.release()
741 Объявляет — object_type* const pret = static_cast<object_type*>(ptr);
742 Вызывает BOOST_ASSERT(is_ptr_aligned(pret))
743 Возвращает pret
```

<a id="sym-1671470"></a>

## boost::interprocess::segment_manager::priv_anonymous_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 748 · function

```
void boost::interprocess::segment_manager::priv_anonymous_destroy(const T * object)
```

AST с фрагментами · строки 748–769

```
750 Вызывает BOOST_ASSERT(is_ptr_aligned(object))
752 Объявляет — block_header_t *ctrl_data = block_header_t::block_header_from_value(object);
759 Вызывает BOOST_ASSERT(ctrl_data->alloc_type() == anonymous_type)
763 Вызывает priv_destroy_n(object, ctrl_data->value_bytes()/sizeof(T))
765 Объявляет — BOOST_CONSTEXPR_OR_CONST std::size_t t_alignment = boost::move_detail::alignment_of<T>::value;
767 Объявляет — const std::size_t front_space = block_header_t::template front_space_without_header<t_alignment>();
768 Вызывает this->deallocate((char*)ctrl_data - front_space)
```

<a id="sym-1671471"></a>

## boost::interprocess::segment_manager::priv_destroy_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 772 · function

```
void boost::interprocess::segment_manager::priv_destroy_ptr(const T * ptr)
```

AST · строки 772–796

```
774 Вызывает BOOST_ASSERT(is_ptr_aligned(ptr))
775 Объявляет — block_header_t *ctrl_data = block_header_t::block_header_from_value(ptr);
776 Выбор ветви — switch(ctrl_data->alloc_type())
777   Ветка anonymous_type
778     Вызывает this->priv_anonymous_destroy(ptr)
779     Выходит из ближайшего цикла или switch — break;
781   Ветка named_type
782     Вызывает this->priv_generic_named_destroy<T, CharType> (ctrl_data, m_header.m_named_index, is_node_index_t())
784     Выходит из ближайшего цикла или switch — break;
786   Ветка unique_type
787     Вызывает this->priv_generic_named_destroy<T, char> (ctrl_data, m_header.m_unique_index, is_node_index_t())
789     Выходит из ближайшего цикла или switch — break;
791   Ветка default
793     Вызывает BOOST_ASSERT(0)
794     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1671472"></a>

## boost::interprocess::segment_manager::priv_destroy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 799 · function

```
void boost::interprocess::segment_manager::priv_destroy_n(T * memory,std::size_t num)
```

AST · строки 799–803

```
801 Цикл — for (std::size_t destroyed = 0; destroyed < num; ++destroyed)
802   Вызывает (memory++)->~T()
```

<a id="sym-1671473"></a>

## boost::interprocess::segment_manager::priv_get_instance_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 807 · function

```
const CharType * boost::interprocess::segment_manager::priv_get_instance_name(block_header_t * ctrl_data)
```

AST · строки 807–821

```
809 Объявляет — boost::interprocess::allocation_type type = ctrl_data->alloc_type();
810 Если (type == anonymous_type)
811   Вызывает BOOST_ASSERT(ctrl_data->name_length() == 0)
812   Возвращает 0
815 Вызывает BOOST_ASSERT(ctrl_data->name_length() != 0)
816 Объявляет — CharType *name = static_cast<CharType*>(ctrl_data->template name<CharType>());
819 Вызывает BOOST_ASSERT(ctrl_data->name_length() == std::char_traits<CharType>::length(name))
820 Возвращает name
```

<a id="sym-1671474"></a>

## boost::interprocess::segment_manager::priv_get_instance_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 823 · function

```
size_type boost::interprocess::segment_manager::priv_get_instance_length(block_header_t * ctrl_data,size_type sizeofvalue)
```

AST · строки 823–828

```
826 Вызывает BOOST_ASSERT((ctrl_data->value_bytes() %sizeofvalue) == 0)
827 Возвращает ctrl_data->value_bytes()/sizeofvalue
```

<a id="sym-1671475"></a>

## boost::interprocess::segment_manager::priv_get_instance_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 832 · function

```
instance_type boost::interprocess::segment_manager::priv_get_instance_type(block_header_t * ctrl_data)
```

AST · строки 832–837

```
835 Вызывает BOOST_ASSERT((instance_type)ctrl_data->alloc_type() < max_allocation_type)
836 Возвращает (instance_type)ctrl_data->alloc_type()
```

<a id="sym-1671476"></a>

## boost::interprocess::segment_manager::priv_get_reserved_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 839 · function

```
size_type boost::interprocess::segment_manager::priv_get_reserved_bytes()
```

AST · строки 839–844

```
843 Возвращает sizeof(segment_manager) - sizeof(segment_manager_base_t)
```

<a id="sym-1671477"></a>

## boost::interprocess::segment_manager::priv_generic_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 847 · function

```
T * boost::interprocess::segment_manager::priv_generic_find(const CharT * name,IndexType<ipcdetail::index_config<CharT,MemoryAlgorithm>> & index,size_type & length,bool use_lock)
```

AST · строки 847–879

```
852 Операция — typedef IndexType<ipcdetail::index_config <CharT, MemoryAlgorithm> > index_t;
854 Операция — typedef typename index_t::iterator index_it;
855 Операция — typedef typename index_t::compare_key_type compare_key_t;
858 Объявляет — scoped_lock<rmutex> guard(priv_get_lock(use_lock));
861 Объявляет — compare_key_t key (name, std::char_traits<CharT>::length(name));
862 Объявляет — index_it it = index.find(key);
865 Объявляет — void *ret_ptr = 0;
866 Записывает в length значение 0
869 Если (it != index.end())
871   Объявляет — block_header_t *ctrl_data = priv_block_header_from_it(it, is_intrusive_t());
874   Вызывает BOOST_ASSERT((ctrl_data->value_bytes() % sizeof(T)) == 0)
875   Записывает в ret_ptr значение ctrl_data->value()
876   Записывает в length значение ctrl_data->value_bytes()/ sizeof(T)
878 Возвращает static_cast<T*>(ret_ptr)
```

<a id="sym-1671478"></a>

## boost::interprocess::segment_manager::priv_generic_named_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 882 · function

```
bool boost::interprocess::segment_manager::priv_generic_named_destroy(block_header_t * block_header,IndexType<ipcdetail::index_config<CharT,MemoryAlgorithm>> & index,ipcdetail::true_ is_node_index)
```

AST · строки 882–893

```
887 Операция — (void)is_node_index
888 Операция — typedef IndexType<ipcdetail::index_config<CharT, MemoryAlgorithm> > index_t;
889 Операция — typedef typename index_t::index_data_t index_data_t;
891 Объявляет — index_data_t* si = block_header_t::template to_first_header<index_data_t>(block_header);
892 Возвращает this->priv_generic_named_destroy_impl<T, CharT>(*si, index)
```

<a id="sym-1671479"></a>

## boost::interprocess::segment_manager::priv_generic_named_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 896 · function

```
bool boost::interprocess::segment_manager::priv_generic_named_destroy(block_header_t * block_header,IndexType<ipcdetail::index_config<CharT,MemoryAlgorithm>> & index,ipcdetail::false_ is_node_index)
```

AST · строки 896–904

```
901 Операция — (void)is_node_index
902 Объявляет — CharT *name = static_cast<CharT*>(block_header->template name<CharT>());
903 Возвращает this->priv_generic_named_destroy<T, CharT>(name, index)
```

<a id="sym-1671480"></a>

## boost::interprocess::segment_manager::priv_generic_named_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 907 · function

```
bool boost::interprocess::segment_manager::priv_generic_named_destroy(const CharT * name,IndexType<ipcdetail::index_config<CharT,MemoryAlgorithm>> & index)
```

AST · строки 907–928

```
910 Операция — typedef IndexType<ipcdetail::index_config<CharT, MemoryAlgorithm> > index_t;
911 Операция — typedef typename index_t::iterator index_it;
912 Операция — typedef typename index_t::compare_key_type compare_key_t;
915 Объявляет — scoped_lock<rmutex> guard(m_header);
918 Объявляет — compare_key_t key(name, std::char_traits<CharT>::length(name));
919 Объявляет — index_it it = index.find(key);
922 Если (it == index.end())
925   Возвращает false
927 Возвращает this->priv_generic_named_destroy_impl<T, CharT>(it, index)
```

<a id="sym-1671481"></a>

## boost::interprocess::segment_manager::priv_generic_named_destroy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 931 · function

```
bool boost::interprocess::segment_manager::priv_generic_named_destroy_impl(typename IndexType<ipcdetail::index_config<CharT,MemoryAlgorithm>>::iterator it,IndexType<ipcdetail::index_config<CharT,MemoryAlgorithm>> & index)
```

AST с фрагментами · строки 931–969

```
935 Операция — typedef IndexType<ipcdetail::index_config<CharT, MemoryAlgorithm> > index_t;
936 Операция — typedef typename index_t::index_data_t index_data_t;
939 Объявляет — BOOST_CONSTEXPR_OR_CONST std::size_t t_alignment = boost::move_detail::alignment_of<T>::value;
941 Объявляет — block_header_t *ctrl_data = priv_block_header_from_it(it, is_intrusive_t());
944 Вызывает BOOST_ASSERT((ctrl_data->value_bytes() % sizeof(T)) == 0)
947 Вызывает index.erase(it)
949 Объявляет — void *memory;
950 Вызывает BOOST_IF_CONSTEXPR(is_node_index_t::value || is_intrusive_t::value)
951 Объявляет — index_data_t*ihdr = block_header_t::template to_first_header<index_data_t>(ctrl_data);
952 Объявляет — const std::size_t front_space = block_header_t::template front_space_with_header<t_alignment, index_data_t>();
953 Записывает в memory значение (char*)ihdr - front_space
954 Вызывает ihdr->~index_data_t()
956 Операция — else{ const std::size_t front_space = block_header_t::template front_space_without_header<t_alignment>()
958 Записывает в memory значение (char*)ctrl_data - front_space
```

<a id="sym-1671482"></a>

## boost::interprocess::segment_manager::priv_block_header_from_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 972 · function

```
block_header_t * boost::interprocess::segment_manager::priv_block_header_from_it(IndexIt it,ipcdetail::true_)
```

Возвращает результат block_header_t::from_first_header с аргументами &*it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–973

```
973 Возвращает block_header_t::from_first_header(&*it)
```

<a id="sym-1671483"></a>

## boost::interprocess::segment_manager::priv_block_header_from_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 976 · function

```
block_header_t * boost::interprocess::segment_manager::priv_block_header_from_it(IndexIt it,ipcdetail::false_)
```

AST · строки 976–979

```
978 Возвращает static_cast<block_header_t*>(ipcdetail::to_raw_pointer(it->second.m_ptr))
```

<a id="sym-1671484"></a>

## boost::interprocess::segment_manager::priv_generic_named_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 984 · function

```
Proxy::object_type * boost::interprocess::segment_manager::priv_generic_named_construct(Proxy pr,unsigned char type,const CharT * name,size_type num,bool try2find,bool dothrow,IndexType<ipcdetail::index_config<CharT,MemoryAlgorithm>> & index)
```

AST с фрагментами · строки 984–1120

```
988 Операция — typedef typename Proxy::object_type object_type;
989 Объявляет — std::size_t namelen = std::char_traits<CharT>::length(name);
990 Объявляет — BOOST_CONSTEXPR_OR_CONST std::size_t t_alignment = boost::move_detail::alignment_of<object_type>::value;
992 Объявляет — block_header_t block_info ( size_type(sizeof(object_type)*num) , size_type(t_alignment) , type , sizeof(CharT) , namelen);
998 Операция — typedef IndexType<ipcdetail::index_config<CharT, MemoryAlgorithm> > index_t;
999 Операция — typedef typename index_t::iterator index_it;
1000 Операция — typedef typename index_t::compare_key_type compare_key_t;
1001 Операция — typedef typename index_t::insert_commit_data commit_data_t;
1002 Операция — typedef typename index_t::index_data_t index_data_t;
1005 Объявляет — scoped_lock<rmutex> guard(m_header);
1011 Объявляет — index_it existing_it;
1012 Объявляет — bool found = false;
1014 Объявляет — commit_data_t commit_data;
1015 Операция — BOOST_INTERPROCESS_TRY{ typedef std::pair<index_it, bool> index_ib
1017 Объявляет — index_ib insert_ret = index.insert_check(compare_key_t(name, namelen), commit_data);
1018 Записывает в existing_it значение insert_ret.first
1019 Записывает в found значение !insert_ret.second
```

<a id="sym-1671485"></a>

## boost::interprocess::segment_manager::get_this_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 1124 · function

```
segment_manager * boost::interprocess::segment_manager::get_this_pointer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1124–1125

```
1125 Возвращает this
```

<a id="sym-1671486"></a>

## boost::interprocess::segment_manager::priv_get_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 1129 · function

```
scoped_lock<rmutex> boost::interprocess::segment_manager::priv_get_lock(bool use_lock)
```

AST · строки 1129–1136

```
1131 Объявляет — scoped_lock<rmutex> local(m_header, defer_lock);
1132 Если (use_lock)
1133   Вызывает local.lock()
1135 Возвращает scoped_lock<rmutex>(boost::move(local))
```

<a id="sym-1671487"></a>

## boost::interprocess::segment_manager::header_t::header_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/segment_manager.hpp, строка 1146 · function

```
boost::interprocess::segment_manager::header_t::header_t(segment_manager_base_t * segment_mngr_base)
```

AST · строки 1146–1149

```
1147 Инициализирует — : m_named_index (segment_mngr_base) , m_unique_index(segment_mngr_base)
1149 Пустое тело функции.
```

<a id="sym-1671488"></a>

## boost::interprocess::shared_memory_object::shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 72 · function

```
boost::interprocess::shared_memory_object::shared_memory_object(create_only_t,const char * name,mode_t mode,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoCreate, name, mode, perm. Сам вызов записан как отдельная инструкция.

AST · строки 72–73

```
73 Вызывает this->priv_open_or_create(ipcdetail::DoCreate, name, mode, perm)
```

<a id="sym-1671489"></a>

## boost::interprocess::shared_memory_object::shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 78 · function

```
boost::interprocess::shared_memory_object::shared_memory_object(open_or_create_t,const char * name,mode_t mode,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoOpenOrCreate, name, mode, perm. Сам вызов записан как отдельная инструкция.

AST · строки 78–79

```
79 Вызывает this->priv_open_or_create(ipcdetail::DoOpenOrCreate, name, mode, perm)
```

<a id="sym-1671490"></a>

## boost::interprocess::shared_memory_object::shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 83 · function

```
boost::interprocess::shared_memory_object::shared_memory_object(open_only_t,const char * name,mode_t mode)
```

AST · строки 83–84

```
84 Вызывает this->priv_open_or_create(ipcdetail::DoOpen, name, mode, permissions())
```

<a id="sym-1671491"></a>

## boost::interprocess::shared_memory_object::shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 93 · function

```
boost::interprocess::shared_memory_object::shared_memory_object(create_only_t,const wchar_t * name,mode_t mode,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoCreate, name, mode, perm. Сам вызов записан как отдельная инструкция.

AST · строки 93–94

```
94 Вызывает this->priv_open_or_create(ipcdetail::DoCreate, name, mode, perm)
```

<a id="sym-1671492"></a>

## boost::interprocess::shared_memory_object::shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 102 · function

```
boost::interprocess::shared_memory_object::shared_memory_object(open_or_create_t,const wchar_t * name,mode_t mode,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoOpenOrCreate, name, mode, perm. Сам вызов записан как отдельная инструкция.

AST · строки 102–103

```
103 Вызывает this->priv_open_or_create(ipcdetail::DoOpenOrCreate, name, mode, perm)
```

<a id="sym-1671493"></a>

## boost::interprocess::shared_memory_object::shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 110 · function

```
boost::interprocess::shared_memory_object::shared_memory_object(open_only_t,const wchar_t * name,mode_t mode)
```

AST · строки 110–111

```
111 Вызывает this->priv_open_or_create(ipcdetail::DoOpen, name, mode, permissions())
```

<a id="sym-1671494"></a>

## boost::interprocess::shared_memory_object::shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 118 · function

```
boost::interprocess::shared_memory_object::shared_memory_object(BOOST_RV_REF (shared_memory_object)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 118–121

```
121 Вызывает this->swap(moved)
```

<a id="sym-1671495"></a>

## boost::interprocess::shared_memory_object::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 126 · function

```
shared_memory_object & boost::interprocess::shared_memory_object::operator =(BOOST_RV_REF (shared_memory_object)moved)
```

Границы Ctags · строки 126–131

```
128 Объявляет — shared_memory_object tmp(boost::move(moved));
129 Вызывает this->swap(tmp)
130 Возвращает *this
```

<a id="sym-1671496"></a>

## boost::interprocess::shared_memory_object::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 134 · prototype

```
void boost::interprocess::shared_memory_object::swap(shared_memory_object & moved)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671512)

Комментарий исходника

```
!Swaps the shared_memory_objects. Does not throw
```

<a id="sym-1671497"></a>

## boost::interprocess::shared_memory_object::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 138 · prototype

```
bool boost::interprocess::shared_memory_object::remove(const char * name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671517) · [вариант 2](symbols-1672.md#sym-1671522)

Комментарий исходника

```
!Erases a shared memory object from the system.
!Returns false on error. Never throws
```

<a id="sym-1671498"></a>

## boost::interprocess::shared_memory_object::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 147 · prototype

```
bool boost::interprocess::shared_memory_object::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671516)

Комментарий исходника

```
!Erases a shared memory object from the system.
!Returns false on error. Never throws
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1671499"></a>

## boost::interprocess::shared_memory_object::truncate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 152 · prototype

```
void boost::interprocess::shared_memory_object::truncate(offset_t length)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671518) · [вариант 2](symbols-1672.md#sym-1671523)

Комментарий исходника

```
!Sets the size of the shared memory mapping
```

<a id="sym-1671500"></a>

## boost::interprocess::shared_memory_object::~shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 161 · prototype

```
boost::interprocess::shared_memory_object::~shared_memory_object()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671509)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. All mapped regions are still
!valid after destruction. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1671501"></a>

## boost::interprocess::shared_memory_object::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 164 · prototype

```
const char * boost::interprocess::shared_memory_object::get_name() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671510)

Комментарий исходника

```
!Returns the name of the shared memory object.
```

<a id="sym-1671502"></a>

## boost::interprocess::shared_memory_object::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 168 · prototype

```
bool boost::interprocess::shared_memory_object::get_size(offset_t & size) const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671511)

Комментарий исходника

```
!Returns true if the size of the shared memory object
!can be obtained and writes the size in the passed reference
```

<a id="sym-1671503"></a>

## boost::interprocess::shared_memory_object::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 171 · prototype

```
mode_t boost::interprocess::shared_memory_object::get_mode() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671514)

Комментарий исходника

```
!Returns access mode
```

<a id="sym-1671504"></a>

## boost::interprocess::shared_memory_object::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 174 · prototype

```
mapping_handle_t boost::interprocess::shared_memory_object::get_mapping_handle() const
```

[Разбор связанной реализации](symbols-1672.md#sym-1671513)

Комментарий исходника

```
!Returns mapping handle. Never throws.
```

<a id="sym-1671505"></a>

## boost::interprocess::shared_memory_object::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 180 · prototype

```
void boost::interprocess::shared_memory_object::priv_close()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671519) · [вариант 2](symbols-1672.md#sym-1671524)

Комментарий исходника

```
!Closes a previously opened file mapping. Never throws.
```

<a id="sym-1671506"></a>

## boost::interprocess::shared_memory_object::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 184 · prototype

```
bool boost::interprocess::shared_memory_object::priv_open_or_create(ipcdetail::create_enum_t type,const CharT * filename,mode_t mode,const permissions & perm)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1672.md#sym-1671515) · [вариант 2](symbols-1672.md#sym-1671521)

Комментарий исходника

```
!Opens or creates a shared memory object.
```

<a id="sym-1671507"></a>

## boost::interprocess::shared_memory_object::eintr_aware_shm_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 191 · prototype

```
int boost::interprocess::shared_memory_object::eintr_aware_shm_open(const char * name,int oflag,::mode_t mode)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671525)

<a id="sym-1671508"></a>

## boost::interprocess::shared_memory_object::shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 199 · function

```
boost::interprocess::shared_memory_object::shared_memory_object()
```

AST · строки 199–202

```
200 Инициализирует — : m_handle(file_handle_t(ipcdetail::invalid_file())) , m_mode(read_only)
202 Пустое тело функции.
```

<a id="sym-1671509"></a>

## boost::interprocess::shared_memory_object::~shared_memory_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 204 · function

```
boost::interprocess::shared_memory_object::~shared_memory_object()
```

Передаёт управление this->priv_close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 204–205

```
205 Вызывает this->priv_close()
```

<a id="sym-1671510"></a>

## boost::interprocess::shared_memory_object::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 208 · function

```
const char * boost::interprocess::shared_memory_object::get_name() const
```

Возвращает результат m_filename.getn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–209

```
209 Возвращает m_filename.getn()
```

<a id="sym-1671511"></a>

## boost::interprocess::shared_memory_object::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 211 · function

```
bool boost::interprocess::shared_memory_object::get_size(offset_t & size) const
```

AST · строки 211–212

```
212 Возвращает ipcdetail::get_file_size((file_handle_t)m_handle, size)
```

<a id="sym-1671512"></a>

## boost::interprocess::shared_memory_object::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 214 · function

```
void boost::interprocess::shared_memory_object::swap(shared_memory_object & other)
```

AST · строки 214–219

```
216 Вызывает boost::adl_move_swap(m_handle, other.m_handle)
217 Вызывает boost::adl_move_swap(m_mode, other.m_mode)
218 Вызывает m_filename.swap(other.m_filename)
```

<a id="sym-1671513"></a>

## boost::interprocess::shared_memory_object::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 221 · function

```
mapping_handle_t boost::interprocess::shared_memory_object::get_mapping_handle() const
```

Возвращает результат ipcdetail::mapping_handle_from_file_handle с аргументами m_handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает ipcdetail::mapping_handle_from_file_handle(m_handle)
```

<a id="sym-1671514"></a>

## boost::interprocess::shared_memory_object::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 226 · function

```
mode_t boost::interprocess::shared_memory_object::get_mode() const
```

AST · строки 226–227

```
227 Возвращает m_mode
```

<a id="sym-1671515"></a>

## boost::interprocess::shared_memory_object::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 232 · function

```
bool boost::interprocess::shared_memory_object::priv_open_or_create(ipcdetail::create_enum_t type,const CharT * filename,mode_t mode,const permissions & perm)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_SHARED_MEMORY_OBJECT_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if !defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS)
```

AST · строки 232–271

```
235 Записывает в m_filename значение filename
236 Объявляет — std::basic_string<CharT> shmfile;
237 Вызывает ipcdetail::create_shared_dir_cleaning_old_and_get_filepath(filename, shmfile)
240 Если (mode != read_write && mode != read_only)
241   Объявляет — error_info err = other_error;
242   Выбрасывает исключение — throw interprocess_exception(err);
245 Выбор ветви — switch(type)
246   Ветка ipcdetail::DoOpen
247     Записывает в m_handle значение ipcdetail::open_existing_file(shmfile.c_str(), mode, true)
248     Выходит из ближайшего цикла или switch — break;
249   Ветка ipcdetail::DoCreate
250     Записывает в m_handle значение ipcdetail::create_new_file(shmfile.c_str(), mode, perm, true)
251     Выходит из ближайшего цикла или switch — break;
252   Ветка ipcdetail::DoOpenOrCreate
253     Записывает в m_handle значение ipcdetail::create_or_open_file(shmfile.c_str(), mode, perm, true)
254     Выходит из ближайшего цикла или switch — break;
255   Ветка default
257     Объявляет — error_info err = other_error;
258     Выбрасывает исключение — throw interprocess_exception(err);
263 Если (m_handle == ipcdetail::invalid_file())
264   Объявляет — error_info err = system_error_code();
265   Вызывает this->priv_close()
266   Выбрасывает исключение — throw interprocess_exception(err);
269 Записывает в m_mode значение mode
270 Возвращает true
```

<a id="sym-1671516"></a>

## boost::interprocess::shared_memory_object::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 275 · function

```
bool boost::interprocess::shared_memory_object::remove(const wchar_t * filename)
```

AST с фрагментами · строки 275–286

```
277 Операция — BOOST_INTERPROCESS_TRY{ //Make sure a temporary path is created for shared memory std::wstring shmfile; ipcdetail::shared_filepath(filename, shmfile)
281 Возвращает ipcdetail::delete_file(shmfile.c_str())
```

<a id="sym-1671517"></a>

## boost::interprocess::shared_memory_object::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 290 · function

```
bool boost::interprocess::shared_memory_object::remove(const char * filename)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_SHARED_MEMORY_OBJECT_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if !defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS)
```

AST с фрагментами · строки 290–301

```
292 Операция — BOOST_INTERPROCESS_TRY{ //Make sure a temporary path is created for shared memory std::string shmfile; ipcdetail::shared_filepath(filename, shmfile)
296 Возвращает ipcdetail::delete_file(shmfile.c_str())
```

<a id="sym-1671518"></a>

## boost::interprocess::shared_memory_object::truncate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 303 · function

```
void boost::interprocess::shared_memory_object::truncate(offset_t length)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_SHARED_MEMORY_OBJECT_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if !defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS)
```

AST · строки 303–309

```
305 Если (!ipcdetail::truncate_file(m_handle, (std::size_t)length))
306   Объявляет — error_info err = system_error_code();
307   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671519"></a>

## boost::interprocess::shared_memory_object::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 311 · function

```
void boost::interprocess::shared_memory_object::priv_close()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_SHARED_MEMORY_OBJECT_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if !defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS)
```

AST · строки 311–317

```
313 Если (m_handle != ipcdetail::invalid_file())
314   Вызывает ipcdetail::close_file(m_handle)
315   Записывает в m_handle значение ipcdetail::invalid_file()
```

<a id="sym-1671520"></a>

## boost::interprocess::shared_memory_object_detail::use_filesystem_based_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 327 · function

```
bool boost::interprocess::shared_memory_object_detail::use_filesystem_based_posix()
```

AST · строки 327–333

```
329 Объявляет — int jailed = 0;
330 Объявляет — std::size_t len = sizeof(jailed);
331 Вызывает ::sysctlbyname("security.jail.jailed", &jailed, &len, NULL, 0)
332 Возвращает jailed != 0
```

<a id="sym-1671521"></a>

## boost::interprocess::shared_memory_object::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 344 · function

```
bool boost::interprocess::shared_memory_object::priv_open_or_create(ipcdetail::create_enum_t type,const CharT * filename,mode_t mode,const permissions & perm)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_SHARED_MEMORY_OBJECT_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if !defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS) → #else //!defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS)
```

AST · строки 344–436

```
349 Ветка препроцессора — #if defined(BOOST_INTERPROCESS_FILESYSTEM_BASED_POSIX_SHARED_MEMORY)
350   Объявляет — const bool add_leading_slash = false;
351   Ветка препроцессора — #elif defined(BOOST_INTERPROCESS_RUNTIME_FILESYSTEM_BASED_POSIX_SHARED_MEMORY)
352     Объявляет — const bool add_leading_slash = !shared_memory_object_detail::use_filesystem_based_posix();
353     Ветка препроцессора — #else
354       Объявляет — const bool add_leading_slash = true;
356 Объявляет — std::basic_string<CharT> fname;
357 Если (add_leading_slash)
358   Вызывает ipcdetail::add_leading_slash(filename, fname)
360 Иначе
361   Вызывает ipcdetail::create_shared_dir_cleaning_old_and_get_filepath(filename, fname)
365 Объявляет — int oflag = 0;
366 Если (mode == read_only)
367   Обновляет oflag операцией |= с O_RDONLY
369 Иначе
369   Если (mode == read_write)
370     Обновляет oflag операцией |= с O_RDWR
372   Иначе
373     Объявляет — error_info err(mode_error);
374     Выбрасывает исключение — throw interprocess_exception(err);
376 Объявляет — ::mode_t unix_perm = perm.get_permissions();
378 Выбор ветви — switch(type)
379   Ветка ipcdetail::DoOpen
382     Записывает в m_handle значение eintr_aware_shm_open(fname.c_str(), oflag, unix_perm)
384     Выходит из ближайшего цикла или switch — break;
385   Ветка ipcdetail::DoCreate
387     Обновляет oflag операцией |= с (O_CREAT | O_EXCL)
388     Записывает в m_handle значение eintr_aware_shm_open(fname.c_str(), oflag, unix_perm)
389     Если (m_handle >= 0)
390       Вызывает ::fchmod(m_handle, unix_perm)
393     Выходит из ближайшего цикла или switch — break;
394   Ветка ipcdetail::DoOpenOrCreate
398     Цикл с условием — while(true)
400       Записывает в m_handle значение eintr_aware_shm_open(fname.c_str(), oflag | (O_CREAT | O_EXCL), unix_perm)
402       Если (m_handle >= 0)
403         Вызывает ::fchmod(m_handle, unix_perm)
406       Иначе
406         Если (errno == EEXIST)
407           Записывает в m_handle значение eintr_aware_shm_open(fname.c_str(), oflag, unix_perm)
410           Если (m_handle < 0 && errno == ENOENT)
411             Переходит к следующей итерации — continue;
415       Выходит из ближайшего цикла или switch — break;
418     Выходит из ближайшего цикла или switch — break;
419   Ветка default
421     Объявляет — error_info err = other_error;
422     Выбрасывает исключение — throw interprocess_exception(err);
427 Если (m_handle < 0)
428   Объявляет — error_info err = errno;
429   Вызывает this->priv_close()
430   Выбрасывает исключение — throw interprocess_exception(err);
433 Записывает в m_filename значение filename
434 Записывает в m_mode значение mode
435 Возвращает true
```

<a id="sym-1671522"></a>

## boost::interprocess::shared_memory_object::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 438 · function

```
bool boost::interprocess::shared_memory_object::remove(const char * filename)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_SHARED_MEMORY_OBJECT_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if !defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS) → #else //!defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS)
```

AST с фрагментами · строки 438–460

```
440 Фрагмент с неоднозначным синтаксисом — BOOST_INTERPROCESS_TRY{ std::string filepath;
442 Ветка препроцессора — #if defined(BOOST_INTERPROCESS_FILESYSTEM_BASED_POSIX_SHARED_MEMORY)
443   Объявляет — const bool add_leading_slash = false;
444   Ветка препроцессора — #elif defined(BOOST_INTERPROCESS_RUNTIME_FILESYSTEM_BASED_POSIX_SHARED_MEMORY)
445     Объявляет — const bool add_leading_slash = !shared_memory_object_detail::use_filesystem_based_posix();
446     Ветка препроцессора — #else
447       Объявляет — const bool add_leading_slash = true;
449 Если (add_leading_slash)
450   Вызывает ipcdetail::add_leading_slash(filename, filepath)
452 Иначе
453   Вызывает ipcdetail::shared_filepath(filename, filepath)
455 Возвращает 0 == shm_unlink(filepath.c_str())
```

<a id="sym-1671523"></a>

## boost::interprocess::shared_memory_object::truncate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 462 · function

```
void boost::interprocess::shared_memory_object::truncate(offset_t length)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_SHARED_MEMORY_OBJECT_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if !defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS) → #else //!defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS)
```

AST · строки 462–484

```
464 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_FALLOCATE
465   Объявляет — int ret = EINTR;
466   Цикл с условием — while (EINTR == ret)
467     Записывает в ret значение posix_fallocate(m_handle, 0, length)
470   Если (ret && ret != EOPNOTSUPP && ret != ENODEV)
471     Объявляет — error_info err(ret);
472     Выбрасывает исключение — throw interprocess_exception(err);
477 Операция — handle_eintr: if (0 != ftruncate(m_handle, length)){ if (errno == EINTR) goto handle_eintr; error_info err(system_error_code()); throw interprocess_exception(err); }
```

<a id="sym-1671524"></a>

## boost::interprocess::shared_memory_object::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 486 · function

```
void boost::interprocess::shared_memory_object::priv_close()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_SHARED_MEMORY_OBJECT_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
#if !defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS) → #else //!defined(BOOST_INTERPROCESS_POSIX_SHARED_MEMORY_OBJECTS)
```

AST · строки 486–492

```
488 Если (m_handle != -1)
489   Вызывает ::close(m_handle)
490   Записывает в m_handle значение -1
```

<a id="sym-1671525"></a>

## boost::interprocess::shared_memory_object::eintr_aware_shm_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 494 · function

```
int boost::interprocess::shared_memory_object::eintr_aware_shm_open(const char * name,int oflag,::mode_t mode)
```

AST · строки 494–501

```
496 Объявляет — int shm_open_ret;
497 Тело цикла — do
498   Записывает в shm_open_ret значение shm_open(name, oflag, mode)
497 Условие продолжения — (shm_open_ret == -1 && errno == EINTR)
500 Возвращает shm_open_ret
```

<a id="sym-1671526"></a>

## boost::interprocess::remove_shared_memory_on_destroy::remove_shared_memory_on_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 513 · function

```
boost::interprocess::remove_shared_memory_on_destroy::remove_shared_memory_on_destroy(const char * name)
```

AST · строки 513–515

```
514 Инициализирует — : m_name(name)
515 Пустое тело функции.
```

<a id="sym-1671527"></a>

## boost::interprocess::remove_shared_memory_on_destroy::~remove_shared_memory_on_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/shared_memory_object.hpp, строка 517 · function

```
boost::interprocess::remove_shared_memory_on_destroy::~remove_shared_memory_on_destroy()
```

Передаёт управление shared_memory_object::remove с аргументами m_name. Сам вызов записан как отдельная инструкция.

AST · строки 517–518

```
518 Вызывает shared_memory_object::remove(m_name)
```

<a id="sym-1671528"></a>

## boost::interprocess::deleter::deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/deleter.hpp, строка 55 · function

```
boost::interprocess::deleter::deleter(segment_manager_pointer pmngr)
```

AST · строки 55–57

```
56 Инициализирует — : mp_mngr(pmngr)
57 Пустое тело функции.
```

<a id="sym-1671529"></a>

## boost::interprocess::deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/deleter.hpp, строка 59 · function

```
void boost::interprocess::deleter::operator ()(const pointer & p)
```

AST · строки 59–60

```
60 Вызывает mp_mngr->destroy_ptr(ipcdetail::to_raw_pointer(p))
```

<a id="sym-1671530"></a>

## boost::interprocess::bad_weak_ptr::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/bad_weak_ptr.hpp, строка 39 · function

```
char const * boost::interprocess::bad_weak_ptr::what() const
```

Границы Ctags · строки 39–40

```
40 Возвращает "boost::interprocess::bad_weak_ptr"
```

<a id="sym-1671531"></a>

## boost::interprocess::ipcdetail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 89 · function

```
boost::interprocess::ipcdetail::shared_count::shared_count()
```

AST · строки 89–91

```
90 Инициализирует — : m_px(0), m_pi(0)
91 Пустое тело функции.
```

<a id="sym-1671532"></a>

## boost::interprocess::ipcdetail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 94 · function

```
boost::interprocess::ipcdetail::shared_count::shared_count(const shared_count & other_shared_count,const Ptr & p)
```

AST · строки 94–96

```
95 Инициализирует — : m_px(p), m_pi(other_shared_count.m_pi)
96 Пустое тело функции.
```

<a id="sym-1671533"></a>

## boost::interprocess::ipcdetail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 99 · function

```
boost::interprocess::ipcdetail::shared_count::shared_count(const Ptr & p,const VoidAllocator & a,Deleter d)
```

AST с фрагментами · строки 99–121

```
100 Инициализирует — : m_px(p), m_pi(0)
102 Операция — BOOST_INTERPROCESS_TRY{ if(p){ counted_impl_allocator alloc(a); m_pi = alloc.allocate(1); //Anti-exception deallocator scoped_ptr<counted_impl, scoped_ptr_dealloc_functor<counted_impl_allocator> > deallocator(m_pi, alloc); //It's more correct to use VoidAllocator::construct but
            //this needs copy constructor and we don't like it ::new(ipcdetail::to_raw_pointer(m_pi), boost_container_new_t())counted_impl(p, a, d); deallocator.release(); } }
116 Вложенное определение — BOOST_INTERPROCESS_CATCH (...){
```

<a id="sym-1671534"></a>

## boost::interprocess::ipcdetail::shared_count::~shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 123 · function

```
boost::interprocess::ipcdetail::shared_count::~shared_count()
```

AST · строки 123–127

```
125 Если (m_pi)
126   Вызывает m_pi->release()
```

<a id="sym-1671535"></a>

## boost::interprocess::ipcdetail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 129 · function

```
boost::interprocess::ipcdetail::shared_count::shared_count(shared_count const & r)
```

AST · строки 129–131

```
130 Инициализирует — : m_px(r.m_px), m_pi(r.m_pi)
131 Если ( m_pi != 0 )
131   Вызывает m_pi->add_ref_copy()
```

<a id="sym-1671536"></a>

## boost::interprocess::ipcdetail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 135 · function

```
boost::interprocess::ipcdetail::shared_count::shared_count(shared_count<Y,VoidAllocator,Deleter> const & r)
```

AST · строки 135–137

```
136 Инициализирует — : m_px(r.m_px), m_pi(r.m_pi)
137 Если ( m_pi != 0 )
137   Вызывает m_pi->add_ref_copy()
```

<a id="sym-1671537"></a>

## boost::interprocess::ipcdetail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 141 · function

```
boost::interprocess::ipcdetail::shared_count::shared_count(const pointer & ptr,shared_count<Y,VoidAllocator,Deleter> const & r)
```

AST · строки 141–143

```
142 Инициализирует — : m_px(ptr), m_pi(r.m_pi)
143 Если ( m_pi != 0 )
143   Вызывает m_pi->add_ref_copy()
```

<a id="sym-1671538"></a>

## boost::interprocess::ipcdetail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 156 · function

```
boost::interprocess::ipcdetail::shared_count::shared_count(weak_count<Y,VoidAllocator,Deleter> const & r)
```

AST · строки 156–163

```
158 Инициализирует — : m_px(r.m_px), m_pi( r.m_pi )
160 Если ( m_pi == 0 || !m_pi->add_ref_lock() )
161   Выбрасывает исключение — throw( boost::interprocess::bad_weak_ptr() );
```

<a id="sym-1671539"></a>

## boost::interprocess::ipcdetail::shared_count::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 165 · function

```
const pointer & boost::interprocess::ipcdetail::shared_count::to_raw_pointer() const
```

Границы Ctags · строки 165–166

```
166 Возвращает m_px
```

<a id="sym-1671540"></a>

## boost::interprocess::ipcdetail::shared_count::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 168 · function

```
pointer & boost::interprocess::ipcdetail::shared_count::to_raw_pointer()
```

Границы Ctags · строки 168–169

```
169 Возвращает m_px
```

<a id="sym-1671541"></a>

## boost::interprocess::ipcdetail::shared_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 171 · function

```
shared_count & boost::interprocess::ipcdetail::shared_count::operator =(shared_count const & r)
```

Границы Ctags · строки 171–181

```
173 Записывает в m_px значение r.m_px
174 Объявляет — counted_impl_ptr tmp = r.m_pi;
175 Если ( tmp != m_pi )
176   Если (tmp != 0)
176     Вызывает tmp->add_ref_copy()
177   Если (m_pi != 0)
177     Вызывает m_pi->release()
178   Записывает в m_pi значение tmp
180 Возвращает *this
```

<a id="sym-1671542"></a>

## boost::interprocess::ipcdetail::shared_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 184 · function

```
shared_count & boost::interprocess::ipcdetail::shared_count::operator =(shared_count<Y,VoidAllocator,Deleter> const & r)
```

Границы Ctags · строки 184–194

```
186 Записывает в m_px значение r.m_px
187 Объявляет — counted_impl_ptr tmp = r.m_pi;
188 Если ( tmp != m_pi )
189   Если (tmp != 0)
189     Вызывает tmp->add_ref_copy()
190   Если (m_pi != 0)
190     Вызывает m_pi->release()
191   Записывает в m_pi значение tmp
193 Возвращает *this
```

<a id="sym-1671543"></a>

## boost::interprocess::ipcdetail::shared_count::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 196 · function

```
void boost::interprocess::ipcdetail::shared_count::swap(shared_count & r)
```

AST · строки 196–197

```
197 Вызывает ::boost::adl_move_swap(m_px, r.m_px)
197 Вызывает ::boost::adl_move_swap(m_pi, r.m_pi)
```

<a id="sym-1671544"></a>

## boost::interprocess::ipcdetail::shared_count::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 199 · function

```
long boost::interprocess::ipcdetail::shared_count::use_count() const
```

AST · строки 199–200

```
200 Возвращает m_pi != 0? m_pi->use_count(): 0
```

<a id="sym-1671545"></a>

## boost::interprocess::ipcdetail::shared_count::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 202 · function

```
bool boost::interprocess::ipcdetail::shared_count::unique() const
```

AST · строки 202–203

```
203 Возвращает use_count() == 1
```

<a id="sym-1671546"></a>

## boost::interprocess::ipcdetail::shared_count::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 205 · function

```
const_deleter_pointer boost::interprocess::ipcdetail::shared_count::get_deleter() const
```

AST · строки 205–206

```
206 Возвращает m_pi ? m_pi->get_deleter() : 0
```

<a id="sym-1671547"></a>

## boost::interprocess::ipcdetail::shared_count::internal_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 212 · function

```
bool boost::interprocess::ipcdetail::shared_count::internal_equal(shared_count<T2,VoidAllocator2,Deleter2> const & other) const
```

Результат определяет оператор == для левого операнда this->m_pi и правого операнда other.m_pi.

AST · строки 212–213

```
213 Возвращает this->m_pi == other.m_pi
```

<a id="sym-1671548"></a>

## boost::interprocess::ipcdetail::shared_count::internal_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 216 · function

```
bool boost::interprocess::ipcdetail::shared_count::internal_less(shared_count<T2,VoidAllocator2,Deleter2> const & other) const
```

AST · строки 216–217

```
217 Возвращает std::less<counted_base_ptr>()(this->m_pi, other.m_pi)
```

<a id="sym-1671549"></a>

## boost::interprocess::ipcdetail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 221 · function

```
bool boost::interprocess::ipcdetail::operator ==(shared_count<T,VoidAllocator,Deleter> const & a,shared_count<T2,VoidAllocator2,Deleter2> const & b)
```

Возвращает результат a.internal_equal с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–222

```
222 Возвращает a.internal_equal(b)
```

<a id="sym-1671550"></a>

## boost::interprocess::ipcdetail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 225 · function

```
bool boost::interprocess::ipcdetail::operator <(shared_count<T,VoidAllocator,Deleter> const & a,shared_count<T2,VoidAllocator2,Deleter2> const & b)
```

Возвращает результат a.internal_less с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–226

```
226 Возвращает a.internal_less(b)
```

<a id="sym-1671551"></a>

## boost::interprocess::ipcdetail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 261 · function

```
boost::interprocess::ipcdetail::weak_count::weak_count()
```

AST · строки 261–262

```
261 Инициализирует — : m_px(0), m_pi(0)
262 Пустое тело функции.
```

<a id="sym-1671552"></a>

## boost::interprocess::ipcdetail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 265 · function

```
boost::interprocess::ipcdetail::weak_count::weak_count(shared_count<Y,VoidAllocator,Deleter> const & r)
```

AST · строки 265–267

```
266 Инициализирует — : m_px(r.m_px), m_pi(r.m_pi)
267 Если (m_pi != 0)
267   Вызывает m_pi->weak_add_ref()
```

<a id="sym-1671553"></a>

## boost::interprocess::ipcdetail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 269 · function

```
boost::interprocess::ipcdetail::weak_count::weak_count(weak_count const & r)
```

AST · строки 269–271

```
270 Инициализирует — : m_px(r.m_px), m_pi(r.m_pi)
271 Если (m_pi != 0)
271   Вызывает m_pi->weak_add_ref()
```

<a id="sym-1671554"></a>

## boost::interprocess::ipcdetail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 274 · function

```
boost::interprocess::ipcdetail::weak_count::weak_count(weak_count<Y,VoidAllocator,Deleter> const & r)
```

AST · строки 274–276

```
275 Инициализирует — : m_px(r.m_px), m_pi(r.m_pi)
276 Если (m_pi != 0)
276   Вызывает m_pi->weak_add_ref()
```

<a id="sym-1671555"></a>

## boost::interprocess::ipcdetail::weak_count::~weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 278 · function

```
boost::interprocess::ipcdetail::weak_count::~weak_count()
```

AST · строки 278–279

```
279 Если (m_pi != 0)
279   Вызывает m_pi->weak_release()
```

<a id="sym-1671556"></a>

## boost::interprocess::ipcdetail::weak_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 282 · function

```
weak_count & boost::interprocess::ipcdetail::weak_count::operator =(shared_count<Y,VoidAllocator,Deleter> const & r)
```

Границы Ctags · строки 282–290

```
284 Записывает в m_px значение r.m_px
285 Объявляет — counted_impl_ptr tmp = r.m_pi;
286 Если (tmp != 0)
286   Вызывает tmp->weak_add_ref()
287 Если (m_pi != 0)
287   Вызывает m_pi->weak_release()
288 Записывает в m_pi значение tmp
289 Возвращает *this
```

<a id="sym-1671557"></a>

## boost::interprocess::ipcdetail::weak_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 292 · function

```
weak_count & boost::interprocess::ipcdetail::weak_count::operator =(weak_count const & r)
```

Границы Ctags · строки 292–300

```
294 Записывает в m_px значение r.m_px
295 Объявляет — counted_impl_ptr tmp = r.m_pi;
296 Если (tmp != 0)
296   Вызывает tmp->weak_add_ref()
297 Если (m_pi != 0)
297   Вызывает m_pi->weak_release()
298 Записывает в m_pi значение tmp
299 Возвращает *this
```

<a id="sym-1671558"></a>

## boost::interprocess::ipcdetail::weak_count::set_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 302 · function

```
void boost::interprocess::ipcdetail::weak_count::set_pointer(const pointer & ptr)
```

Выполняет присваивание m_px из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 302–303

```
303 Записывает в m_px значение ptr
```

<a id="sym-1671559"></a>

## boost::interprocess::ipcdetail::weak_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 306 · function

```
weak_count & boost::interprocess::ipcdetail::weak_count::operator =(weak_count<Y,VoidAllocator,Deleter> const & r)
```

Границы Ctags · строки 306–313

```
308 Объявляет — counted_impl_ptr tmp = r.m_pi;
309 Если (tmp != 0)
309   Вызывает tmp->weak_add_ref()
310 Если (m_pi != 0)
310   Вызывает m_pi->weak_release()
311 Записывает в m_pi значение tmp
312 Возвращает *this
```

<a id="sym-1671560"></a>

## boost::interprocess::ipcdetail::weak_count::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 315 · function

```
void boost::interprocess::ipcdetail::weak_count::swap(weak_count & r)
```

AST · строки 315–316

```
316 Вызывает ::boost::adl_move_swap(m_px, r.m_px)
316 Вызывает ::boost::adl_move_swap(m_pi, r.m_pi)
```

<a id="sym-1671561"></a>

## boost::interprocess::ipcdetail::weak_count::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 318 · function

```
long boost::interprocess::ipcdetail::weak_count::use_count() const
```

AST · строки 318–319

```
319 Возвращает m_pi != 0? m_pi->use_count() : 0
```

<a id="sym-1671562"></a>

## boost::interprocess::ipcdetail::weak_count::internal_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 322 · function

```
bool boost::interprocess::ipcdetail::weak_count::internal_equal(weak_count<T2,VoidAllocator2,Deleter2> const & other) const
```

Результат определяет оператор == для левого операнда this->m_pi и правого операнда other.m_pi.

AST · строки 322–323

```
323 Возвращает this->m_pi == other.m_pi
```

<a id="sym-1671563"></a>

## boost::interprocess::ipcdetail::weak_count::internal_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 326 · function

```
bool boost::interprocess::ipcdetail::weak_count::internal_less(weak_count<T2,VoidAllocator2,Deleter2> const & other) const
```

AST · строки 326–327

```
327 Возвращает std::less<counted_base_ptr>()(this->m_pi, other.m_pi)
```

<a id="sym-1671564"></a>

## boost::interprocess::ipcdetail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 331 · function

```
bool boost::interprocess::ipcdetail::operator ==(weak_count<T,VoidAllocator,Deleter> const & a,weak_count<T2,VoidAllocator2,Deleter2> const & b)
```

Возвращает результат a.internal_equal с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–332

```
332 Возвращает a.internal_equal(b)
```

<a id="sym-1671565"></a>

## boost::interprocess::ipcdetail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/shared_count.hpp, строка 335 · function

```
bool boost::interprocess::ipcdetail::operator <(weak_count<T,VoidAllocator,Deleter> const & a,weak_count<T2,VoidAllocator2,Deleter2> const & b)
```

Возвращает результат a.internal_less с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–336

```
336 Возвращает a.internal_less(b)
```

<a id="sym-1671566"></a>

## boost::interprocess::ipcdetail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 43 · prototype

```
boost::interprocess::ipcdetail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671567"></a>

## boost::interprocess::ipcdetail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 44 · prototype

```
sp_counted_base & boost::interprocess::ipcdetail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671568"></a>

## boost::interprocess::ipcdetail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 51 · function

```
boost::interprocess::ipcdetail::sp_counted_base::sp_counted_base()
```

AST · строки 51–52

```
51 Инициализирует — : use_count_( 1 ), weak_count_( 1 )
52 Пустое тело функции.
```

<a id="sym-1671569"></a>

## boost::interprocess::ipcdetail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 54 · function

```
boost::interprocess::ipcdetail::sp_counted_base::~sp_counted_base()
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1671570"></a>

## boost::interprocess::ipcdetail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 57 · function

```
void boost::interprocess::ipcdetail::sp_counted_base::add_ref_copy()
```

Передаёт управление ipcdetail::atomic_inc32 с аргументами  &use_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает ipcdetail::atomic_inc32( &use_count_ )
```

<a id="sym-1671571"></a>

## boost::interprocess::ipcdetail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 62 · function

```
bool boost::interprocess::ipcdetail::sp_counted_base::add_ref_lock()
```

AST · строки 62–71

```
64 Цикл — for( ;; )
66   Объявляет — boost::uint32_t tmp = static_cast< boost::uint32_t const volatile& >( use_count_ );
67   Если ( tmp == 0 )
67     Возвращает false
68   Если ( ipcdetail::atomic_cas32( &use_count_, tmp + 1, tmp ) == tmp )
69     Возвращает true
```

<a id="sym-1671572"></a>

## boost::interprocess::ipcdetail::sp_counted_base::ref_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 73 · function

```
bool boost::interprocess::ipcdetail::sp_counted_base::ref_release()
```

AST · строки 73–74

```
74 Возвращает 1 == ipcdetail::atomic_dec32( &use_count_ )
```

<a id="sym-1671573"></a>

## boost::interprocess::ipcdetail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 76 · function

```
void boost::interprocess::ipcdetail::sp_counted_base::weak_add_ref()
```

Передаёт управление ipcdetail::atomic_inc32 с аргументами  &weak_count_ . Сам вызов записан как отдельная инструкция.

AST · строки 76–77

```
77 Вызывает ipcdetail::atomic_inc32( &weak_count_ )
```

<a id="sym-1671574"></a>

## boost::interprocess::ipcdetail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 79 · function

```
bool boost::interprocess::ipcdetail::sp_counted_base::weak_release()
```

AST · строки 79–80

```
80 Возвращает 1 == ipcdetail::atomic_dec32( &weak_count_ )
```

<a id="sym-1671575"></a>

## boost::interprocess::ipcdetail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_base_atomic.hpp, строка 82 · function

```
long boost::interprocess::ipcdetail::sp_counted_base::use_count() const
```

AST · строки 82–83

```
83 Возвращает (long)static_cast<boost::uint32_t const volatile &>( use_count_ )
```

<a id="sym-1671576"></a>

## boost::interprocess::ipcdetail::scoped_ptr_dealloc_functor::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 55 · function

```
void boost::interprocess::ipcdetail::scoped_ptr_dealloc_functor::priv_deallocate(const pointer & p,allocator_v1)
```

Передаёт управление m_alloc.deallocate с аргументами p, 1. Сам вызов записан как отдельная инструкция.

AST · строки 55–56

```
56 Вызывает m_alloc.deallocate(p, 1)
```

<a id="sym-1671577"></a>

## boost::interprocess::ipcdetail::scoped_ptr_dealloc_functor::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 58 · function

```
void boost::interprocess::ipcdetail::scoped_ptr_dealloc_functor::priv_deallocate(const pointer & p,allocator_v2)
```

Передаёт управление m_alloc.deallocate_one с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 58–59

```
59 Вызывает m_alloc.deallocate_one(p)
```

<a id="sym-1671578"></a>

## boost::interprocess::ipcdetail::scoped_ptr_dealloc_functor::scoped_ptr_dealloc_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 64 · function

```
boost::interprocess::ipcdetail::scoped_ptr_dealloc_functor::scoped_ptr_dealloc_functor(Allocator & a)
```

AST · строки 64–65

```
65 Инициализирует — : m_alloc(a)
65 Пустое тело функции.
```

<a id="sym-1671579"></a>

## boost::interprocess::ipcdetail::scoped_ptr_dealloc_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 67 · function

```
void boost::interprocess::ipcdetail::scoped_ptr_dealloc_functor::operator ()(pointer ptr)
```

AST · строки 67–68

```
68 Если (ptr)
68   Вызывает priv_deallocate(ptr, alloc_version())
```

<a id="sym-1671580"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::sp_counted_impl_pd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 98 · prototype

```
boost::interprocess::ipcdetail::sp_counted_impl_pd::sp_counted_impl_pd(sp_counted_impl_pd const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671581"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 99 · prototype

```
sp_counted_impl_pd & boost::interprocess::ipcdetail::sp_counted_impl_pd::operator =(sp_counted_impl_pd const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671582"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::sp_counted_impl_pd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 114 · function

```
boost::interprocess::ipcdetail::sp_counted_impl_pd::sp_counted_impl_pd(const Ptr & p,const A & a,const D & d)
```

AST · строки 114–116

```
115 Инициализирует — : this_allocator(a), D(d), m_ptr(p)
116 Пустое тело функции.
```

<a id="sym-1671583"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 118 · function

```
const_deleter_pointer boost::interprocess::ipcdetail::sp_counted_impl_pd::get_deleter() const
```

AST · строки 118–119

```
119 Возвращает const_deleter_pointer(&static_cast<const D&>(*this))
```

<a id="sym-1671584"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 121 · function

```
const_allocator_pointer boost::interprocess::ipcdetail::sp_counted_impl_pd::get_allocator() const
```

AST · строки 121–122

```
122 Возвращает const_allocator_pointer(&static_cast<const A&>(*this))
```

<a id="sym-1671585"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 124 · function

```
void boost::interprocess::ipcdetail::sp_counted_impl_pd::dispose()
```

AST · строки 124–125

```
125 Вызывает static_cast<D&>(*this)(m_ptr)
```

<a id="sym-1671586"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 127 · function

```
void boost::interprocess::ipcdetail::sp_counted_impl_pd::destroy()
```

AST · строки 127–137

```
130 Объявляет — this_allocator a_copy(::boost::move(static_cast<this_allocator&>(*this)));
131 Вызывает BOOST_ASSERT(a_copy == *this)
132 Объявляет — this_pointer this_ptr(this_pointer_traits::pointer_to(*this));
134 Объявляет — scoped_ptr< this_type, scoped_ptr_dealloc_functor<this_allocator> > deleter_ptr(this_ptr, a_copy);
136 Вызывает ipcdetail::to_raw_pointer(this_ptr)->~this_type()
```

<a id="sym-1671587"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 139 · function

```
void boost::interprocess::ipcdetail::sp_counted_impl_pd::release()
```

AST · строки 139–145

```
141 Если (this->ref_release())
142   Вызывает this->dispose()
143   Вызывает this->weak_release()
```

<a id="sym-1671588"></a>

## boost::interprocess::ipcdetail::sp_counted_impl_pd::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/detail/sp_counted_impl.hpp, строка 147 · function

```
void boost::interprocess::ipcdetail::sp_counted_impl_pd::weak_release()
```

AST · строки 147–152

```
149 Если (sp_counted_base::weak_release())
150   Вызывает this->destroy()
```

<a id="sym-1671589"></a>

## boost::interprocess::enable_shared_from_this::enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/enable_shared_from_this.hpp, строка 47 · function

```
boost::interprocess::enable_shared_from_this::enable_shared_from_this()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1671590"></a>

## boost::interprocess::enable_shared_from_this::enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/enable_shared_from_this.hpp, строка 50 · function

```
boost::interprocess::enable_shared_from_this::enable_shared_from_this(enable_shared_from_this const &)
```

AST · строки 50–51

```
51 Пустое тело функции.
```

<a id="sym-1671591"></a>

## boost::interprocess::enable_shared_from_this::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/enable_shared_from_this.hpp, строка 53 · function

```
enable_shared_from_this & boost::interprocess::enable_shared_from_this::operator =(enable_shared_from_this const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 53–54

```
54 Возвращает *this
```

<a id="sym-1671592"></a>

## boost::interprocess::enable_shared_from_this::~enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/enable_shared_from_this.hpp, строка 56 · function

```
boost::interprocess::enable_shared_from_this::~enable_shared_from_this()
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-1671593"></a>

## boost::interprocess::enable_shared_from_this::shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/enable_shared_from_this.hpp, строка 61 · function

```
shared_ptr<T,A,D> boost::interprocess::enable_shared_from_this::shared_from_this()
```

AST · строки 61–66

```
63 Объявляет — shared_ptr<T, A, D> p(_internal_weak_this);
64 Вызывает BOOST_ASSERT(ipcdetail::to_raw_pointer(p.get()) == this)
65 Возвращает p
```

<a id="sym-1671594"></a>

## boost::interprocess::enable_shared_from_this::shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/enable_shared_from_this.hpp, строка 68 · function

```
shared_ptr<T const,A,D> boost::interprocess::enable_shared_from_this::shared_from_this() const
```

AST · строки 68–73

```
70 Объявляет — shared_ptr<T const, A, D> p(_internal_weak_this);
71 Вызывает BOOST_ASSERT(ipcdetail::to_raw_pointer(p.get()) == this)
72 Возвращает p
```

<a id="sym-1671595"></a>

## boost::interprocess::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 81 · function

```
boost::interprocess::intrusive_ptr::intrusive_ptr()
```

Границы Ctags · строки 81–83

```
83 Пустое тело функции.
```

<a id="sym-1671596"></a>

## boost::interprocess::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 88 · function

```
boost::interprocess::intrusive_ptr::intrusive_ptr(const pointer & p,bool add_ref=true)
```

AST · строки 88–92

```
89 Инициализирует — : m_ptr(p)
91 Если (m_ptr != 0 && add_ref)
91   Вызывает intrusive_ptr_add_ref(ipcdetail::to_raw_pointer(m_ptr))
```

<a id="sym-1671597"></a>

## boost::interprocess::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 96 · function

```
boost::interprocess::intrusive_ptr::intrusive_ptr(intrusive_ptr const & rhs)
```

AST · строки 96–100

```
97 Инициализирует — : m_ptr(rhs.m_ptr)
99 Если (m_ptr != 0)
99   Вызывает intrusive_ptr_add_ref(ipcdetail::to_raw_pointer(m_ptr))
```

<a id="sym-1671598"></a>

## boost::interprocess::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 103 · function

```
boost::interprocess::intrusive_ptr::intrusive_ptr(BOOST_RV_REF (intrusive_ptr)rhs)
```

Выполняет присваивание rhs.m_ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 103–107

```
106 Записывает в rhs.m_ptr значение 0
```

<a id="sym-1671599"></a>

## boost::interprocess::intrusive_ptr::intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 111 · function

```
boost::interprocess::intrusive_ptr::intrusive_ptr(intrusive_ptr<U,VP> const & rhs)
```

AST · строки 111–115

```
112 Инициализирует — : m_ptr(rhs.get())
114 Если (m_ptr != 0)
114   Вызывает intrusive_ptr_add_ref(ipcdetail::to_raw_pointer(m_ptr))
```

<a id="sym-1671600"></a>

## boost::interprocess::intrusive_ptr::~intrusive_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 118 · function

```
boost::interprocess::intrusive_ptr::~intrusive_ptr()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает reset()
```

<a id="sym-1671601"></a>

## boost::interprocess::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 125 · function

```
intrusive_ptr & boost::interprocess::intrusive_ptr::operator =(BOOST_COPY_ASSIGN_REF (intrusive_ptr)rhs)
```

Границы Ctags · строки 125–129

```
127 Вызывает this_type(rhs).swap(*this)
128 Возвращает *this
```

<a id="sym-1671602"></a>

## boost::interprocess::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 133 · function

```
intrusive_ptr & boost::interprocess::intrusive_ptr::operator =(BOOST_RV_REF (intrusive_ptr)rhs)
```

Границы Ctags · строки 133–138

```
135 Вызывает rhs.swap(*this)
136 Вызывает rhs.reset()
137 Возвращает *this
```

<a id="sym-1671603"></a>

## boost::interprocess::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 142 · function

```
intrusive_ptr & boost::interprocess::intrusive_ptr::operator =(intrusive_ptr<U,VP> const & rhs)
```

Границы Ctags · строки 142–146

```
144 Вызывает this_type(rhs).swap(*this)
145 Возвращает *this
```

<a id="sym-1671604"></a>

## boost::interprocess::intrusive_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 150 · function

```
intrusive_ptr & boost::interprocess::intrusive_ptr::operator =(pointer rhs)
```

Границы Ctags · строки 150–154

```
152 Вызывает this_type(rhs).swap(*this)
153 Возвращает *this
```

<a id="sym-1671605"></a>

## boost::interprocess::intrusive_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 158 · function

```
void boost::interprocess::intrusive_ptr::reset()
```

Границы Ctags · строки 158–164

```
159 Если (m_ptr != 0)
160   Объявляет — pointer ptr = m_ptr;
161   Записывает в m_ptr значение 0
162   Вызывает intrusive_ptr_release(ipcdetail::to_raw_pointer(ptr))
```

<a id="sym-1671606"></a>

## boost::interprocess::intrusive_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 168 · function

```
pointer & boost::interprocess::intrusive_ptr::get()
```

Границы Ctags · строки 168–169

```
169 Возвращает m_ptr
```

<a id="sym-1671607"></a>

## boost::interprocess::intrusive_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 173 · function

```
const pointer & boost::interprocess::intrusive_ptr::get() const
```

Границы Ctags · строки 173–174

```
174 Возвращает m_ptr
```

<a id="sym-1671608"></a>

## boost::interprocess::intrusive_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 178 · function

```
T & boost::interprocess::intrusive_ptr::operator *() const
```

Границы Ctags · строки 178–179

```
179 Возвращает *m_ptr
```

<a id="sym-1671609"></a>

## boost::interprocess::intrusive_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 183 · function

```
const pointer & boost::interprocess::intrusive_ptr::operator ->() const
```

Границы Ctags · строки 183–184

```
184 Возвращает m_ptr
```

<a id="sym-1671610"></a>

## boost::interprocess::intrusive_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 188 · function

```
pointer & boost::interprocess::intrusive_ptr::operator ->()
```

Границы Ctags · строки 188–189

```
189 Возвращает m_ptr
```

<a id="sym-1671611"></a>

## boost::interprocess::intrusive_ptr::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 193 · function

```
boost::interprocess::intrusive_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 193–194

```
194 Возвращает m_ptr == 0? 0: &this_type::m_ptr
```

<a id="sym-1671612"></a>

## boost::interprocess::intrusive_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 198 · function

```
bool boost::interprocess::intrusive_ptr::operator !() const
```

Результат определяет оператор == для левого операнда m_ptr и правого операнда 0.

AST · строки 198–199

```
199 Возвращает m_ptr == 0
```

<a id="sym-1671613"></a>

## boost::interprocess::intrusive_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 203 · function

```
void boost::interprocess::intrusive_ptr::swap(intrusive_ptr & rhs)
```

AST · строки 203–204

```
204 Вызывает ::boost::adl_move_swap(m_ptr, rhs.m_ptr)
```

<a id="sym-1671614"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 215 · function

```
bool boost::interprocess::operator ==(intrusive_ptr<T,VP> const & a,intrusive_ptr<U,VP> const & b)
```

AST · строки 215–217

```
217 Возвращает a.get() == b.get()
```

<a id="sym-1671615"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 222 · function

```
bool boost::interprocess::operator !=(intrusive_ptr<T,VP> const & a,intrusive_ptr<U,VP> const & b)
```

AST · строки 222–224

```
224 Возвращает a.get() != b.get()
```

<a id="sym-1671616"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 229 · function

```
bool boost::interprocess::operator ==(intrusive_ptr<T,VP> const & a,const typename intrusive_ptr<T,VP>::pointer & b)
```

AST · строки 229–231

```
231 Возвращает a.get() == b
```

<a id="sym-1671617"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 236 · function

```
bool boost::interprocess::operator !=(intrusive_ptr<T,VP> const & a,const typename intrusive_ptr<T,VP>::pointer & b)
```

AST · строки 236–238

```
238 Возвращает a.get() != b
```

<a id="sym-1671618"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 243 · function

```
bool boost::interprocess::operator ==(const typename intrusive_ptr<T,VP>::pointer & a,intrusive_ptr<T,VP> const & b)
```

AST · строки 243–245

```
245 Возвращает a == b.get()
```

<a id="sym-1671619"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 250 · function

```
bool boost::interprocess::operator !=(const typename intrusive_ptr<T,VP>::pointer & a,intrusive_ptr<T,VP> const & b)
```

AST · строки 250–252

```
252 Возвращает a != b.get()
```

<a id="sym-1671620"></a>

## boost::interprocess::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 257 · function

```
bool boost::interprocess::operator <(intrusive_ptr<T,VP> const & a,intrusive_ptr<T,VP> const & b)
```

AST · строки 257–262

```
260 Возвращает std::less<typename intrusive_ptr<T, VP>::pointer>() (a.get(), b.get())
```

<a id="sym-1671621"></a>

## boost::interprocess::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 267 · function

```
void boost::interprocess::swap(intrusive_ptr<T,VP> & lhs,intrusive_ptr<T,VP> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 267–269

```
269 Вызывает lhs.swap(rhs)
```

<a id="sym-1671622"></a>

## boost::interprocess::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 273 · function

```
std::basic_ostream<E,T> & boost::interprocess::operator <<(std::basic_ostream<E,T> & os,intrusive_ptr<Y,VP> const & p)
```

Границы Ctags · строки 273–275

```
275 Операция — os << p.get()
275 Возвращает os
```

<a id="sym-1671623"></a>

## boost::interprocess::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 281 · function

```
boost::interprocess::intrusive_ptr<T,VP>::pointer boost::interprocess::to_raw_pointer(intrusive_ptr<T,VP> p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–282

```
282 Возвращает p.get()
```

<a id="sym-1671624"></a>

## boost::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/intrusive_ptr.hpp, строка 323 · function

```
T * boost::to_raw_pointer(boost::interprocess::intrusive_ptr<T,VP> p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–324

```
324 Возвращает p.get()
```

<a id="sym-1671625"></a>

## boost::interprocess::scoped_ptr::scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 53 · prototype

```
boost::interprocess::scoped_ptr::scoped_ptr(scoped_ptr const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671626"></a>

## boost::interprocess::scoped_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 54 · prototype

```
scoped_ptr & boost::interprocess::scoped_ptr::operator =(scoped_ptr const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671627"></a>

## boost::interprocess::scoped_ptr::scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 68 · function

```
boost::interprocess::scoped_ptr::scoped_ptr(const pointer & p=0,const Deleter & d=Deleter ())
```

AST · строки 68–70

```
69 Инициализирует — : Deleter(d), m_ptr(p)
70 Пустое тело функции.
```

<a id="sym-1671628"></a>

## boost::interprocess::scoped_ptr::~scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 74 · function

```
boost::interprocess::scoped_ptr::~scoped_ptr()
```

AST · строки 74–80

```
76 Если (m_ptr)
77   Объявляет — Deleter &del = static_cast<Deleter&>(*this);
78   Вызывает del(m_ptr)
```

<a id="sym-1671629"></a>

## boost::interprocess::scoped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 84 · function

```
void boost::interprocess::scoped_ptr::reset(const pointer & p=0)
```

AST · строки 84–85

```
85 Вызывает BOOST_ASSERT(p == 0 || p != m_ptr)
85 Вызывает this_type(p).swap(*this)
```

<a id="sym-1671630"></a>

## boost::interprocess::scoped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 89 · function

```
void boost::interprocess::scoped_ptr::reset(const pointer & p,const Deleter & d)
```

AST · строки 89–90

```
90 Вызывает BOOST_ASSERT(p == 0 || p != m_ptr)
90 Вызывает this_type(p, d).swap(*this)
```

<a id="sym-1671631"></a>

## boost::interprocess::scoped_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 94 · function

```
pointer boost::interprocess::scoped_ptr::release()
```

Границы Ctags · строки 94–95

```
95 Объявляет — pointer tmp(m_ptr);
95 Записывает в m_ptr значение 0
95 Возвращает tmp
```

<a id="sym-1671632"></a>

## boost::interprocess::scoped_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 99 · function

```
reference boost::interprocess::scoped_ptr::operator *() const
```

AST · строки 99–100

```
100 Вызывает BOOST_ASSERT(m_ptr != 0)
100 Возвращает *m_ptr
```

<a id="sym-1671633"></a>

## boost::interprocess::scoped_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 104 · function

```
pointer & boost::interprocess::scoped_ptr::operator ->()
```

Границы Ctags · строки 104–105

```
105 Вызывает BOOST_ASSERT(m_ptr != 0)
105 Возвращает m_ptr
```

<a id="sym-1671634"></a>

## boost::interprocess::scoped_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 109 · function

```
const pointer & boost::interprocess::scoped_ptr::operator ->() const
```

Границы Ctags · строки 109–110

```
110 Вызывает BOOST_ASSERT(m_ptr != 0)
110 Возвращает m_ptr
```

<a id="sym-1671635"></a>

## boost::interprocess::scoped_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 114 · function

```
pointer & boost::interprocess::scoped_ptr::get()
```

Границы Ctags · строки 114–115

```
115 Возвращает m_ptr
```

<a id="sym-1671636"></a>

## boost::interprocess::scoped_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 119 · function

```
const pointer & boost::interprocess::scoped_ptr::get() const
```

Границы Ctags · строки 119–120

```
120 Возвращает m_ptr
```

<a id="sym-1671637"></a>

## boost::interprocess::scoped_ptr::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 126 · function

```
boost::interprocess::scoped_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 126–127

```
127 Возвращает m_ptr == 0? 0: &this_type::m_ptr
```

<a id="sym-1671638"></a>

## boost::interprocess::scoped_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 131 · function

```
bool boost::interprocess::scoped_ptr::operator !() const
```

Результат определяет оператор == для левого операнда m_ptr и правого операнда 0.

Границы Ctags · строки 131–132

```
132 Возвращает m_ptr == 0
```

<a id="sym-1671639"></a>

## boost::interprocess::scoped_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 136 · function

```
void boost::interprocess::scoped_ptr::swap(scoped_ptr & b)
```

Границы Ctags · строки 136–140

```
138 Вызывает ::boost::adl_move_swap(static_cast<Deleter&>(*this), static_cast<Deleter&>(b))
139 Вызывает ::boost::adl_move_swap(m_ptr, b.m_ptr)
```

<a id="sym-1671640"></a>

## boost::interprocess::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 151 · function

```
void boost::interprocess::swap(scoped_ptr<T,D> & a,scoped_ptr<T,D> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 151–152

```
152 Вызывает a.swap(b)
```

<a id="sym-1671641"></a>

## boost::interprocess::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 157 · function

```
scoped_ptr<T,D>::pointer boost::interprocess::to_raw_pointer(scoped_ptr<T,D> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–158

```
158 Возвращает p.get()
```

<a id="sym-1671642"></a>

## boost::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/scoped_ptr.hpp, строка 166 · function

```
T * boost::to_raw_pointer(boost::interprocess::scoped_ptr<T,D> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–167

```
167 Возвращает p.get()
```

<a id="sym-1671643"></a>

## boost::interprocess::ipcdetail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 56 · function

```
void boost::interprocess::ipcdetail::sp_enable_shared_from_this(shared_count<T,VoidAllocator,Deleter> const & pn,enable_shared_from_this<T,VoidAllocator,Deleter> const * pe,T * ptr)
```

AST · строки 56–66

```
62 Операция — (void)ptr
63 Если (pe != 0)
64   Вызывает pe->_internal_weak_this._internal_assign(pn)
```

<a id="sym-1671644"></a>

## boost::interprocess::ipcdetail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 69 · function

```
void boost::interprocess::ipcdetail::sp_enable_shared_from_this(shared_count<T,VoidAllocator,Deleter> const &,...)
```

AST · строки 69–70

```
70 Пустое тело функции.
```

<a id="sym-1671645"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 126 · function

```
boost::interprocess::shared_ptr::shared_ptr()
```

AST · строки 126–128

```
127 Инициализирует — : m_pn()
128 Пустое тело функции.
```

<a id="sym-1671646"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 133 · function

```
boost::interprocess::shared_ptr::shared_ptr(const pointer & p,const VoidAllocator & a=VoidAllocator (),const Deleter & d=Deleter ())
```

AST · строки 133–145

```
134 Инициализирует — : m_pn(p, a, d)
138 Операция — typedef typename boost::intrusive:: pointer_traits<pointer>::template rebind_pointer<T>::type ParameterPointer;
142 Вызывает BOOST_INTERPROCESS_STATIC_ASSERT((ipcdetail::is_same<pointer, ParameterPointer>::value) || (ipcdetail::is_pointer<pointer>::value))
144 Вызывает ipcdetail::sp_enable_shared_from_this<T, VoidAllocator, Deleter>( m_pn, ipcdetail::to_raw_pointer(p), ipcdetail::to_raw_pointer(p) )
```

<a id="sym-1671647"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 149 · function

```
boost::interprocess::shared_ptr::shared_ptr(const shared_ptr & r)
```

AST · строки 149–151

```
150 Инициализирует — : m_pn(r.m_pn)
151 Пустое тело функции.
```

<a id="sym-1671648"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 156 · function

```
boost::interprocess::shared_ptr::shared_ptr(const shared_ptr & other,const pointer & p)
```

AST · строки 156–158

```
157 Инициализирует — : m_pn(other.m_pn, p)
158 Пустое тело функции.
```

<a id="sym-1671649"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 163 · function

```
boost::interprocess::shared_ptr::shared_ptr(shared_ptr<Y,VoidAllocator,Deleter> const & r)
```

AST · строки 163–165

```
164 Инициализирует — : m_pn(r.m_pn)
165 Пустое тело функции.
```

<a id="sym-1671650"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 170 · function

```
boost::interprocess::shared_ptr::shared_ptr(weak_ptr<Y,VoidAllocator,Deleter> const & r)
```

AST · строки 170–172

```
171 Инициализирует — : m_pn(r.m_pn)
172 Пустое тело функции.
```

<a id="sym-1671651"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 177 · function

```
boost::interprocess::shared_ptr::shared_ptr(BOOST_RV_REF (shared_ptr)other)
```

AST · строки 177–179

```
178 Инициализирует — : m_pn()
179 Вызывает this->swap(other)
```

<a id="sym-1671652"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 183 · function

```
boost::interprocess::shared_ptr::shared_ptr(shared_ptr<Y,VoidAllocator,Deleter> const & r,ipcdetail::static_cast_tag)
```

AST · строки 183–186

```
184 Инициализирует — : m_pn( pointer(static_cast<T*>(ipcdetail::to_raw_pointer(r.m_pn.to_raw_pointer()))) , r.m_pn)
186 Пустое тело функции.
```

<a id="sym-1671653"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 189 · function

```
boost::interprocess::shared_ptr::shared_ptr(shared_ptr<Y,VoidAllocator,Deleter> const & r,ipcdetail::const_cast_tag)
```

AST · строки 189–192

```
190 Инициализирует — : m_pn( pointer(const_cast<T*>(ipcdetail::to_raw_pointer(r.m_pn.to_raw_pointer()))) , r.m_pn)
192 Пустое тело функции.
```

<a id="sym-1671654"></a>

## boost::interprocess::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 195 · function

```
boost::interprocess::shared_ptr::shared_ptr(shared_ptr<Y,VoidAllocator,Deleter> const & r,ipcdetail::dynamic_cast_tag)
```

AST · строки 195–202

```
196 Инициализирует — : m_pn( pointer(dynamic_cast<T*>(ipcdetail::to_raw_pointer(r.m_pn.to_raw_pointer()))) , r.m_pn)
199 Если (!m_pn.to_raw_pointer())
200   Записывает в m_pn значение ipcdetail::shared_count<T, VoidAllocator, Deleter>()
```

<a id="sym-1671655"></a>

## boost::interprocess::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 208 · function

```
shared_ptr & boost::interprocess::shared_ptr::operator =(shared_ptr<Y,VoidAllocator,Deleter> const & r)
```

Границы Ctags · строки 208–212

```
210 Записывает в m_pn значение r.m_pn
211 Возвращает *this
```

<a id="sym-1671656"></a>

## boost::interprocess::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 216 · function

```
shared_ptr & boost::interprocess::shared_ptr::operator =(BOOST_COPY_ASSIGN_REF (shared_ptr)r)
```

Границы Ctags · строки 216–220

```
218 Записывает в m_pn значение r.m_pn
219 Возвращает *this
```

<a id="sym-1671657"></a>

## boost::interprocess::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 224 · function

```
shared_ptr & boost::interprocess::shared_ptr::operator =(BOOST_RV_REF (shared_ptr)other)
```

Границы Ctags · строки 224–228

```
226 Вызывает this_type(other).swap(*this)
227 Возвращает *this
```

<a id="sym-1671658"></a>

## boost::interprocess::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 232 · function

```
void boost::interprocess::shared_ptr::reset()
```

AST · строки 232–235

```
234 Вызывает this_type().swap(*this)
```

<a id="sym-1671659"></a>

## boost::interprocess::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 240 · function

```
void boost::interprocess::shared_ptr::reset(const Pointer & p,const VoidAllocator & a=VoidAllocator (),const Deleter & d=Deleter ())
```

AST · строки 240–250

```
244 Операция — typedef typename boost::intrusive:: pointer_traits<Pointer>::template rebind_pointer<T>::type ParameterPointer;
247 Вызывает BOOST_INTERPROCESS_STATIC_ASSERT((ipcdetail::is_same<pointer, ParameterPointer>::value) || (ipcdetail::is_pointer<Pointer>::value))
249 Вызывает this_type(p, a, d).swap(*this)
```

<a id="sym-1671660"></a>

## boost::interprocess::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 253 · function

```
void boost::interprocess::shared_ptr::reset(shared_ptr<Y,VoidAllocator,Deleter> const & r,const pointer & p)
```

AST · строки 253–256

```
255 Вызывает this_type(r, p).swap(*this)
```

<a id="sym-1671661"></a>

## boost::interprocess::shared_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 260 · function

```
reference boost::interprocess::shared_ptr::operator *() const
```

AST · строки 260–261

```
261 Вызывает BOOST_ASSERT(m_pn.to_raw_pointer() != 0)
261 Возвращает *m_pn.to_raw_pointer()
```

<a id="sym-1671662"></a>

## boost::interprocess::shared_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 265 · function

```
pointer boost::interprocess::shared_ptr::operator ->() const
```

AST · строки 265–266

```
266 Вызывает BOOST_ASSERT(m_pn.to_raw_pointer() != 0)
266 Возвращает m_pn.to_raw_pointer()
```

<a id="sym-1671663"></a>

## boost::interprocess::shared_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 270 · function

```
pointer boost::interprocess::shared_ptr::get() const
```

Возвращает результат m_pn.to_raw_pointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–271

```
271 Возвращает m_pn.to_raw_pointer()
```

<a id="sym-1671664"></a>

## boost::interprocess::shared_ptr::unspecified_bool_type_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 275 · function

```
void boost::interprocess::shared_ptr::unspecified_bool_type_func() const
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1671665"></a>

## boost::interprocess::shared_ptr::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 278 · function

```
boost::interprocess::shared_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 278–279

```
279 Возвращает !m_pn.to_raw_pointer() ? 0 : &this_type::unspecified_bool_type_func
```

<a id="sym-1671666"></a>

## boost::interprocess::shared_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 284 · function

```
bool boost::interprocess::shared_ptr::operator !() const
```

AST · строки 284–285

```
285 Возвращает !m_pn.to_raw_pointer()
```

<a id="sym-1671667"></a>

## boost::interprocess::shared_ptr::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 289 · function

```
bool boost::interprocess::shared_ptr::unique() const
```

Возвращает результат m_pn.unique без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–290

```
290 Возвращает m_pn.unique()
```

<a id="sym-1671668"></a>

## boost::interprocess::shared_ptr::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 297 · function

```
long boost::interprocess::shared_ptr::use_count() const
```

Возвращает результат m_pn.use_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–298

```
298 Возвращает m_pn.use_count()
```

<a id="sym-1671669"></a>

## boost::interprocess::shared_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 302 · function

```
void boost::interprocess::shared_ptr::swap(shared_ptr<T,VoidAllocator,Deleter> & other)
```

Передаёт управление m_pn.swap с аргументами other.m_pn. Сам вызов записан как отдельная инструкция.

AST · строки 302–303

```
303 Вызывает m_pn.swap(other.m_pn)
```

<a id="sym-1671670"></a>

## boost::interprocess::shared_ptr::_internal_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 308 · function

```
bool boost::interprocess::shared_ptr::_internal_less(shared_ptr<T2,A2,Deleter2> const & rhs) const
```

Результат определяет оператор < для левого операнда m_pn и правого операнда rhs.m_pn.

AST · строки 308–309

```
309 Возвращает m_pn < rhs.m_pn
```

<a id="sym-1671671"></a>

## boost::interprocess::shared_ptr::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 311 · function

```
const_deleter_pointer boost::interprocess::shared_ptr::get_deleter() const
```

Возвращает результат m_pn.get_deleter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–312

```
312 Возвращает m_pn.get_deleter()
```

<a id="sym-1671672"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 327 · function

```
bool boost::interprocess::operator ==(shared_ptr<T,VoidAllocator,Deleter> const & a,shared_ptr<U,VoidAllocator2,Deleter2> const & b)
```

AST · строки 327–328

```
328 Возвращает a.get() == b.get()
```

<a id="sym-1671673"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 331 · function

```
bool boost::interprocess::operator !=(shared_ptr<T,VoidAllocator,Deleter> const & a,shared_ptr<U,VoidAllocator2,Deleter2> const & b)
```

AST · строки 331–332

```
332 Возвращает a.get() != b.get()
```

<a id="sym-1671674"></a>

## boost::interprocess::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 335 · function

```
bool boost::interprocess::operator <(shared_ptr<T,VoidAllocator,Deleter> const & a,shared_ptr<U,VoidAllocator2,Deleter2> const & b)
```

Возвращает результат a._internal_less с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–336

```
336 Возвращает a._internal_less(b)
```

<a id="sym-1671675"></a>

## boost::interprocess::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 339 · function

```
void boost::interprocess::swap(shared_ptr<T,VoidAllocator,Deleter> & a,shared_ptr<T,VoidAllocator,Deleter> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 339–340

```
340 Вызывает a.swap(b)
```

<a id="sym-1671676"></a>

## boost::interprocess::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 343 · function

```
shared_ptr<T,VoidAllocator,Deleter> boost::interprocess::static_pointer_cast(shared_ptr<U,VoidAllocator,Deleter> const & r)
```

AST · строки 343–344

```
344 Возвращает shared_ptr<T, VoidAllocator, Deleter>(r, ipcdetail::static_cast_tag())
```

<a id="sym-1671677"></a>

## boost::interprocess::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 347 · function

```
shared_ptr<T,VoidAllocator,Deleter> boost::interprocess::const_pointer_cast(shared_ptr<U,VoidAllocator,Deleter> const & r)
```

AST · строки 347–348

```
348 Возвращает shared_ptr<T, VoidAllocator, Deleter>(r, ipcdetail::const_cast_tag())
```

<a id="sym-1671678"></a>

## boost::interprocess::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 351 · function

```
shared_ptr<T,VoidAllocator,Deleter> boost::interprocess::dynamic_pointer_cast(shared_ptr<U,VoidAllocator,Deleter> const & r)
```

AST · строки 351–352

```
352 Возвращает shared_ptr<T, VoidAllocator, Deleter>(r, ipcdetail::dynamic_cast_tag())
```

<a id="sym-1671679"></a>

## boost::interprocess::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 356 · function

```
T * boost::interprocess::to_raw_pointer(shared_ptr<T,VoidAllocator,Deleter> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–357

```
357 Возвращает p.get()
```

<a id="sym-1671680"></a>

## boost::interprocess::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 361 · function

```
std::basic_ostream<E,T> & boost::interprocess::operator <<(std::basic_ostream<E,T> & os,shared_ptr<Y,VoidAllocator,Deleter> const & p)
```

Границы Ctags · строки 361–363

```
363 Операция — os << p.get()
363 Возвращает os
```

<a id="sym-1671681"></a>

## boost::interprocess::make_managed_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 382 · function

```
managed_shared_ptr<T,ManagedMemory>::type boost::interprocess::make_managed_shared_ptr(T * constructed_object,ManagedMemory & managed_memory)
```

AST с фрагментами · строки 382–389

```
384 Возвращает typename managed_shared_ptr<T, ManagedMemory>::type ( constructed_object , managed_memory.template get_allocator<void>() , managed_memory.template get_deleter<T>() )
```

<a id="sym-1671682"></a>

## boost::interprocess::make_managed_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 397 · function

```
managed_shared_ptr<T,ManagedMemory>::type boost::interprocess::make_managed_shared_ptr(T * constructed_object,ManagedMemory & managed_memory,const std::nothrow_t &)
```

AST с фрагментами · строки 397–409

```
399 Операция — BOOST_INTERPROCESS_TRY{ return typename managed_shared_ptr<T, ManagedMemory>::type ( constructed_object , managed_memory.template get_allocator<void>() , managed_memory.template get_deleter<T>() )
```

<a id="sym-1671683"></a>

## boost::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/shared_ptr.hpp, строка 419 · function

```
T * boost::to_raw_pointer(boost::interprocess::shared_ptr<T,VoidAllocator,Deleter> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–420

```
420 Возвращает p.get()
```

<a id="sym-1671684"></a>

## boost::interprocess::make_managed_unique_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/unique_ptr.hpp, строка 52 · function

```
managed_unique_ptr<T,ManagedMemory>::type boost::interprocess::make_managed_unique_ptr(T * constructed_object,ManagedMemory & managed_memory)
```

AST с фрагментами · строки 52–56

```
54 Возвращает typename managed_unique_ptr<T, ManagedMemory>::type (constructed_object, managed_memory.template get_deleter<T>())
```

<a id="sym-1671685"></a>

## boost::interprocess::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 82 · function

```
boost::interprocess::weak_ptr::weak_ptr()
```

AST · строки 82–84

```
83 Инициализирует — : m_pn()
84 Пустое тело функции.
```

<a id="sym-1671686"></a>

## boost::interprocess::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 110 · function

```
boost::interprocess::weak_ptr::weak_ptr(weak_ptr<Y,A,D> const & r)
```

AST · строки 110–117

```
111 Инициализирует — : m_pn(r.m_pn)
115 Объявляет — const shared_ptr<T, A, D> &ref = r.lock();
116 Вызывает m_pn.set_pointer(ref.get())
```

<a id="sym-1671687"></a>

## boost::interprocess::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 127 · function

```
boost::interprocess::weak_ptr::weak_ptr(shared_ptr<Y,A,D> const & r)
```

AST · строки 127–129

```
128 Инициализирует — : m_pn(r.m_pn)
129 Пустое тело функции.
```

<a id="sym-1671688"></a>

## boost::interprocess::weak_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 138 · function

```
weak_ptr & boost::interprocess::weak_ptr::operator =(weak_ptr<Y,A,D> const & r)
```

Границы Ctags · строки 138–146

```
142 Объявляет — const shared_ptr<T, A, D> &ref = r.lock();
143 Записывает в m_pn значение r.m_pn
144 Вызывает m_pn.set_pointer(ref.get())
145 Возвращает *this
```

<a id="sym-1671689"></a>

## boost::interprocess::weak_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 155 · function

```
weak_ptr & boost::interprocess::weak_ptr::operator =(shared_ptr<Y,A,D> const & r)
```

Границы Ctags · строки 155–156

```
156 Записывает в m_pn значение r.m_pn
156 Возвращает *this
```

<a id="sym-1671690"></a>

## boost::interprocess::weak_ptr::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 161 · function

```
shared_ptr<T,A,D> boost::interprocess::weak_ptr::lock() const
```

AST с фрагментами · строки 161–176

```
164 Если (expired())
165   Возвращает shared_ptr<element_type, A, D>()
167 Операция — BOOST_INTERPROCESS_TRY{ return shared_ptr<element_type, A, D>(*this)
```

<a id="sym-1671691"></a>

## boost::interprocess::weak_ptr::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 185 · function

```
long boost::interprocess::weak_ptr::use_count() const
```

Возвращает результат m_pn.use_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–186

```
186 Возвращает m_pn.use_count()
```

<a id="sym-1671692"></a>

## boost::interprocess::weak_ptr::expired

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 193 · function

```
bool boost::interprocess::weak_ptr::expired() const
```

AST · строки 193–194

```
194 Возвращает m_pn.use_count() == 0
```

<a id="sym-1671693"></a>

## boost::interprocess::weak_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 198 · function

```
void boost::interprocess::weak_ptr::reset()
```

AST · строки 198–199

```
199 Вызывает this_type().swap(*this)
```

<a id="sym-1671694"></a>

## boost::interprocess::weak_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 205 · function

```
void boost::interprocess::weak_ptr::swap(this_type & other)
```

AST · строки 205–206

```
206 Вызывает ::boost::adl_move_swap(m_pn, other.m_pn)
```

<a id="sym-1671695"></a>

## boost::interprocess::weak_ptr::_internal_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 210 · function

```
bool boost::interprocess::weak_ptr::_internal_less(weak_ptr<T2,A2,D2> const & rhs) const
```

Результат определяет оператор < для левого операнда m_pn и правого операнда rhs.m_pn.

AST · строки 210–211

```
211 Возвращает m_pn < rhs.m_pn
```

<a id="sym-1671696"></a>

## boost::interprocess::weak_ptr::_internal_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 214 · function

```
void boost::interprocess::weak_ptr::_internal_assign(const ipcdetail::shared_count<Y,A,D> & pn2)
```

Выполняет присваивание m_pn из pn2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–218

```
217 Записывает в m_pn значение pn2
```

<a id="sym-1671697"></a>

## boost::interprocess::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 230 · function

```
bool boost::interprocess::operator <(weak_ptr<T,A,D> const & a,weak_ptr<U,A2,D2> const & b)
```

Возвращает результат a._internal_less с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–231

```
231 Возвращает a._internal_less(b)
```

<a id="sym-1671698"></a>

## boost::interprocess::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 234 · function

```
void boost::interprocess::swap(weak_ptr<T,A,D> & a,weak_ptr<T,A,D> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 234–235

```
235 Вызывает a.swap(b)
```

<a id="sym-1671699"></a>

## boost::interprocess::make_managed_weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/smart_ptr/weak_ptr.hpp, строка 256 · function

```
managed_weak_ptr<T,ManagedMemory>::type boost::interprocess::make_managed_weak_ptr(T * constructed_object,ManagedMemory & managed_memory)
```

AST с фрагментами · строки 256–263

```
258 Возвращает typename managed_weak_ptr<T, ManagedMemory>::type ( constructed_object , managed_memory.template get_allocator<void>() , managed_memory.template get_deleter<T>() )
```

<a id="sym-1671700"></a>

## boost::interprocess::basic_bufferbuf::basic_bufferbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 78 · function

```
boost::interprocess::basic_bufferbuf::basic_bufferbuf(std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 78–81

```
80 Инициализирует — : basic_streambuf_t(), m_mode(mode), m_buffer(0), m_length(0)
81 Пустое тело функции.
```

<a id="sym-1671701"></a>

## boost::interprocess::basic_bufferbuf::basic_bufferbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 85 · function

```
boost::interprocess::basic_bufferbuf::basic_bufferbuf(CharT * buf,std::size_t length,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 85–89

```
88 Инициализирует — : basic_streambuf_t(), m_mode(mode), m_buffer(buf), m_length(length)
89 Вызывает this->set_pointers()
```

<a id="sym-1671702"></a>

## boost::interprocess::basic_bufferbuf::~basic_bufferbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 91 · function

```
boost::interprocess::basic_bufferbuf::~basic_bufferbuf()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1671703"></a>

## boost::interprocess::basic_bufferbuf::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 96 · function

```
std::pair<CharT *,std::size_t> boost::interprocess::basic_bufferbuf::buffer() const
```

AST · строки 96–97

```
97 Возвращает std::pair<CharT *, std::size_t>(m_buffer, m_length)
```

<a id="sym-1671704"></a>

## boost::interprocess::basic_bufferbuf::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 101 · function

```
void boost::interprocess::basic_bufferbuf::buffer(CharT * buf,std::size_t length)
```

AST · строки 101–102

```
102 Записывает в m_buffer значение buf
102 Записывает в m_length значение length
102 Вызывает this->set_pointers()
```

<a id="sym-1671705"></a>

## boost::interprocess::basic_bufferbuf::set_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 106 · function

```
void boost::interprocess::basic_bufferbuf::set_pointers()
```

AST · строки 106–115

```
109 Если (m_mode & std::ios_base::in)
110   Вызывает this->setg(m_buffer, m_buffer, m_buffer + m_length)
113 Если (m_mode & std::ios_base::out)
114   Вызывает this->setp(m_buffer, m_buffer + m_length)
```

<a id="sym-1671706"></a>

## boost::interprocess::basic_bufferbuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 118 · function

```
int_type boost::interprocess::basic_bufferbuf::underflow()
```

Границы Ctags · строки 118–123

```
121 Возвращает this->gptr() != this->egptr() ? CharTraits::to_int_type(*this->gptr()) : CharTraits::eof()
```

<a id="sym-1671707"></a>

## boost::interprocess::basic_bufferbuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 125 · function

```
int_type boost::interprocess::basic_bufferbuf::pbackfail(int_type c=CharTraits::eof ())
```

AST · строки 125–148

```
127 Если (this->gptr() != this->eback())
128   Если (!CharTraits::eq_int_type(c, CharTraits::eof()))
129     Если (CharTraits::eq(CharTraits::to_char_type(c), this->gptr()[-1]))
130       Вызывает this->gbump(-1)
131       Возвращает c
133     Иначе
133       Если (m_mode & std::ios_base::out)
134         Вызывает this->gbump(-1)
135         Записывает в *this->gptr() значение CharTraits::to_char_type(c)
136         Возвращает c
138       Иначе
139         Возвращает CharTraits::eof()
141   Иначе
142     Вызывает this->gbump(-1)
143     Возвращает CharTraits::not_eof(c)
146 Иначе
147   Возвращает CharTraits::eof()
```

<a id="sym-1671708"></a>

## boost::interprocess::basic_bufferbuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 150 · function

```
int_type boost::interprocess::basic_bufferbuf::overflow(int_type c=CharTraits::eof ())
```

AST · строки 150–180

```
152 Если (m_mode & std::ios_base::out)
153   Если (!CharTraits::eq_int_type(c, CharTraits::eof()))
164     Если (this->pptr() == this->epptr())
166       Возвращает CharTraits::eof()
168     Иначе
169       Записывает в *this->pptr() значение CharTraits::to_char_type(c)
170       Вызывает this->pbump(1)
171       Возвращает c
175   Иначе
176     Возвращает CharTraits::not_eof(c)
178 Иначе
179   Возвращает CharTraits::eof()
```

<a id="sym-1671709"></a>

## boost::interprocess::basic_bufferbuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 182 · function

```
pos_type boost::interprocess::basic_bufferbuf::seekoff(off_type off,std::ios_base::seekdir dir,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 182–246

```
186 Объявляет — bool in = false;
187 Объявляет — bool out = false;
189 Объявляет — const std::ios_base::openmode inout = std::ios_base::in | std::ios_base::out;
192 Если ((mode & inout) == inout)
193   Если (dir == std::ios_base::beg || dir == std::ios_base::end)
194     Записывает в in значение out = true
196 Иначе
196   Если (mode & std::ios_base::in)
197     Записывает в in значение true
198   Иначе
198     Если (mode & std::ios_base::out)
199       Записывает в out значение true
201 Если (!in && !out)
202   Возвращает pos_type(off_type(-1))
203 Иначе
203   Если ((in && (!(m_mode & std::ios_base::in) || (off != 0 && this->gptr() == 0) )) || (out && (!(m_mode & std::ios_base::out) || (off != 0 && this->pptr() == 0))))
205     Возвращает pos_type(off_type(-1))
207 Объявляет — std::streamoff newoff;
208 Выбор ветви — switch(dir)
209   Ветка std::ios_base::beg
210     Записывает в newoff значение 0
211     Выходит из ближайшего цикла или switch — break;
212   Ветка std::ios_base::end
213     Записывает в newoff значение static_cast<std::streamoff>(m_length)
214     Выходит из ближайшего цикла или switch — break;
215   Ветка std::ios_base::cur
216     Записывает в newoff значение in ? static_cast<std::streamoff>(this->gptr() - this->eback()) : static_cast<std::streamoff>(this->pptr() - this->pbase())
218     Выходит из ближайшего цикла или switch — break;
219   Ветка default
220     Возвращает pos_type(off_type(-1))
223 Обновляет off операцией += с newoff
225 Если (in)
226   Объявляет — std::ptrdiff_t n = this->egptr() - this->eback();
228   Если (off < 0 || off > n)
229     Возвращает pos_type(off_type(-1))
230   Иначе
231     Вызывает this->setg(this->eback(), this->eback() + off, this->eback() + n)
234 Если (out)
235   Объявляет — std::ptrdiff_t n = this->epptr() - this->pbase();
237   Если (off < 0 || off > n)
238     Возвращает pos_type(off_type(-1))
239   Иначе
240     Вызывает this->setp(this->pbase(), this->pbase() + n)
241     Вызывает this->pbump(static_cast<int>(off))
245 Возвращает pos_type(off)
```

<a id="sym-1671710"></a>

## boost::interprocess::basic_bufferbuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 248 · function

```
pos_type boost::interprocess::basic_bufferbuf::seekpos(pos_type pos,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 248–250

```
250 Возвращает seekoff(pos - pos_type(off_type(0)), std::ios_base::beg, mode)
```

<a id="sym-1671711"></a>

## boost::interprocess::basic_ibufferstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 281 · function

```
bufferbuf_t & boost::interprocess::basic_ibufferstream::get_buf()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 281–281

```
281 Возвращает *this
```

<a id="sym-1671712"></a>

## boost::interprocess::basic_ibufferstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 282 · function

```
const bufferbuf_t & boost::interprocess::basic_ibufferstream::get_buf() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 282–282

```
282 Возвращает *this
```

<a id="sym-1671713"></a>

## boost::interprocess::basic_ibufferstream::basic_ibufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 288 · function

```
boost::interprocess::basic_ibufferstream::basic_ibufferstream(std::ios_base::openmode mode=std::ios_base::in)
```

AST · строки 288–296

```
289 Инициализирует — : //basic_ios_t() is called first (lefting it uninitialized) as it's a
         //virtual base of basic_istream. The class will be initialized when
         //basic_istream is constructed calling basic_ios_t::init().
         //As bufferbuf_t's constructor does not throw there is no risk of //calling the basic_ios_t's destructor without calling basic_ios_t::init() bufferbuf_t(mode | std::ios_base::in) , basic_streambuf_t(this)
296 Пустое тело функции.
```

<a id="sym-1671714"></a>

## boost::interprocess::basic_ibufferstream::basic_ibufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 300 · function

```
boost::interprocess::basic_ibufferstream::basic_ibufferstream(const CharT * buf,std::size_t length,std::ios_base::openmode mode=std::ios_base::in)
```

AST · строки 300–309

```
302 Инициализирует — : //basic_ios_t() is called first (lefting it uninitialized) as it's a
         //virtual base of basic_istream. The class will be initialized when
         //basic_istream is constructed calling basic_ios_t::init().
         //As bufferbuf_t's constructor does not throw there is no risk of //calling the basic_ios_t's destructor without calling basic_ios_t::init() bufferbuf_t(const_cast<CharT*>(buf), length, mode | std::ios_base::in) , basic_streambuf_t(this)
309 Пустое тело функции.
```

<a id="sym-1671715"></a>

## boost::interprocess::basic_ibufferstream::~basic_ibufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 311 · function

```
boost::interprocess::basic_ibufferstream::~basic_ibufferstream()
```

AST · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-1671716"></a>

## boost::interprocess::basic_ibufferstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 316 · function

```
basic_bufferbuf<CharT,CharTraits> * boost::interprocess::basic_ibufferstream::rdbuf() const
```

AST · строки 316–317

```
317 Возвращает const_cast<basic_bufferbuf<CharT, CharTraits>*>(&get_buf())
```

<a id="sym-1671717"></a>

## boost::interprocess::basic_ibufferstream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 321 · function

```
std::pair<const CharT *,std::size_t> boost::interprocess::basic_ibufferstream::buffer() const
```

AST · строки 321–322

```
322 Возвращает get_buf().buffer()
```

<a id="sym-1671718"></a>

## boost::interprocess::basic_ibufferstream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 326 · function

```
void boost::interprocess::basic_ibufferstream::buffer(const CharT * buf,std::size_t length)
```

AST · строки 326–327

```
327 Вызывает get_buf().buffer(const_cast<CharT*>(buf), length)
```

<a id="sym-1671719"></a>

## boost::interprocess::basic_obufferstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 352 · function

```
bufferbuf_t & boost::interprocess::basic_obufferstream::get_buf()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 352–352

```
352 Возвращает *this
```

<a id="sym-1671720"></a>

## boost::interprocess::basic_obufferstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 353 · function

```
const bufferbuf_t & boost::interprocess::basic_obufferstream::get_buf() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 353–353

```
353 Возвращает *this
```

<a id="sym-1671721"></a>

## boost::interprocess::basic_obufferstream::basic_obufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 359 · function

```
boost::interprocess::basic_obufferstream::basic_obufferstream(std::ios_base::openmode mode=std::ios_base::out)
```

AST · строки 359–367

```
360 Инициализирует — : //basic_ios_t() is called first (lefting it uninitialized) as it's a
         //virtual base of basic_istream. The class will be initialized when
         //basic_istream is constructed calling basic_ios_t::init().
         //As bufferbuf_t's constructor does not throw there is no risk of //calling the basic_ios_t's destructor without calling basic_ios_t::init() bufferbuf_t(mode | std::ios_base::out) , basic_ostream_t(this)
367 Пустое тело функции.
```

<a id="sym-1671722"></a>

## boost::interprocess::basic_obufferstream::basic_obufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 371 · function

```
boost::interprocess::basic_obufferstream::basic_obufferstream(CharT * buf,std::size_t length,std::ios_base::openmode mode=std::ios_base::out)
```

AST · строки 371–380

```
373 Инициализирует — : //basic_ios_t() is called first (lefting it uninitialized) as it's a
         //virtual base of basic_istream. The class will be initialized when
         //basic_istream is constructed calling basic_ios_t::init().
         //As bufferbuf_t's constructor does not throw there is no risk of //calling the basic_ios_t's destructor without calling basic_ios_t::init() bufferbuf_t(buf, length, mode | std::ios_base::out) , basic_ostream_t(this)
380 Пустое тело функции.
```

<a id="sym-1671723"></a>

## boost::interprocess::basic_obufferstream::~basic_obufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 382 · function

```
boost::interprocess::basic_obufferstream::~basic_obufferstream()
```

AST · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-1671724"></a>

## boost::interprocess::basic_obufferstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 387 · function

```
basic_bufferbuf<CharT,CharTraits> * boost::interprocess::basic_obufferstream::rdbuf() const
```

AST · строки 387–388

```
388 Возвращает const_cast<basic_bufferbuf<CharT, CharTraits>*>(&get_buf())
```

<a id="sym-1671725"></a>

## boost::interprocess::basic_obufferstream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 392 · function

```
std::pair<CharT *,std::size_t> boost::interprocess::basic_obufferstream::buffer() const
```

AST · строки 392–393

```
393 Возвращает get_buf().buffer()
```

<a id="sym-1671726"></a>

## boost::interprocess::basic_obufferstream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 397 · function

```
void boost::interprocess::basic_obufferstream::buffer(CharT * buf,std::size_t length)
```

AST · строки 397–398

```
398 Вызывает get_buf().buffer(buf, length)
```

<a id="sym-1671727"></a>

## boost::interprocess::basic_bufferstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 424 · function

```
bufferbuf_t & boost::interprocess::basic_bufferstream::get_buf()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 424–424

```
424 Возвращает *this
```

<a id="sym-1671728"></a>

## boost::interprocess::basic_bufferstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 425 · function

```
const bufferbuf_t & boost::interprocess::basic_bufferstream::get_buf() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 425–425

```
425 Возвращает *this
```

<a id="sym-1671729"></a>

## boost::interprocess::basic_bufferstream::basic_bufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 431 · function

```
boost::interprocess::basic_bufferstream::basic_bufferstream(std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 431–440

```
433 Инициализирует — : //basic_ios_t() is called first (lefting it uninitialized) as it's a
         //virtual base of basic_istream. The class will be initialized when
         //basic_istream is constructed calling basic_ios_t::init().
         //As bufferbuf_t's constructor does not throw there is no risk of //calling the basic_ios_t's destructor without calling basic_ios_t::init() bufferbuf_t(mode) , basic_iostream_t(this)
440 Пустое тело функции.
```

<a id="sym-1671730"></a>

## boost::interprocess::basic_bufferstream::basic_bufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 444 · function

```
boost::interprocess::basic_bufferstream::basic_bufferstream(CharT * buf,std::size_t length,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 444–454

```
447 Инициализирует — : //basic_ios_t() is called first (lefting it uninitialized) as it's a
         //virtual base of basic_istream. The class will be initialized when
         //basic_istream is constructed calling basic_ios_t::init().
         //As bufferbuf_t's constructor does not throw there is no risk of //calling the basic_ios_t's destructor without calling basic_ios_t::init() bufferbuf_t(buf, length, mode) , basic_iostream_t(this)
454 Пустое тело функции.
```

<a id="sym-1671731"></a>

## boost::interprocess::basic_bufferstream::~basic_bufferstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 456 · function

```
boost::interprocess::basic_bufferstream::~basic_bufferstream()
```

AST · строки 456–456

```
456 Пустое тело функции.
```

<a id="sym-1671732"></a>

## boost::interprocess::basic_bufferstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 461 · function

```
basic_bufferbuf<CharT,CharTraits> * boost::interprocess::basic_bufferstream::rdbuf() const
```

AST · строки 461–462

```
462 Возвращает const_cast<basic_bufferbuf<CharT, CharTraits>*>(&get_buf())
```

<a id="sym-1671733"></a>

## boost::interprocess::basic_bufferstream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 466 · function

```
std::pair<CharT *,std::size_t> boost::interprocess::basic_bufferstream::buffer() const
```

AST · строки 466–467

```
467 Возвращает get_buf().buffer()
```

<a id="sym-1671734"></a>

## boost::interprocess::basic_bufferstream::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/bufferstream.hpp, строка 471 · function

```
void boost::interprocess::basic_bufferstream::buffer(CharT * buf,std::size_t length)
```

AST · строки 471–472

```
472 Вызывает get_buf().buffer(buf, length)
```

<a id="sym-1671735"></a>

## boost::interprocess::basic_vectorbuf::basic_vectorbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 83 · prototype

```
boost::interprocess::basic_vectorbuf::basic_vectorbuf(const basic_vectorbuf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671736"></a>

## boost::interprocess::basic_vectorbuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 84 · prototype

```
basic_vectorbuf & boost::interprocess::basic_vectorbuf::operator =(const basic_vectorbuf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671737"></a>

## boost::interprocess::basic_vectorbuf::basic_vectorbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 90 · function

```
boost::interprocess::basic_vectorbuf::basic_vectorbuf(std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 90–93

```
92 Инициализирует — : base_t(), m_mode(mode)
93 Вызывает this->initialize_pointers()
```

<a id="sym-1671738"></a>

## boost::interprocess::basic_vectorbuf::basic_vectorbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 98 · function

```
boost::interprocess::basic_vectorbuf::basic_vectorbuf(const VectorParameter & param,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 98–102

```
101 Инициализирует — : base_t(), m_mode(mode), m_vect(param)
102 Вызывает this->initialize_pointers()
```

<a id="sym-1671739"></a>

## boost::interprocess::basic_vectorbuf::swap_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 109 · function

```
void boost::interprocess::basic_vectorbuf::swap_vector(vector_type & vect)
```

AST · строки 109–124

```
111 Если (this->m_mode & std::ios_base::out)
114   Если (mp_high_water < base_t::pptr())
116     Записывает в mp_high_water значение base_t::pptr()
119   Вызывает m_vect.resize(std::size_t(mp_high_water - (m_vect.size() ? &m_vect[0] : 0)))
122 Вызывает m_vect.swap(vect)
123 Вызывает this->initialize_pointers()
```

<a id="sym-1671740"></a>

## boost::interprocess::basic_vectorbuf::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 128 · function

```
const vector_type & boost::interprocess::basic_vectorbuf::vector() const
```

Границы Ctags · строки 128–148

```
130 Если (this->m_mode & std::ios_base::out)
131   Если (mp_high_water < base_t::pptr())
133     Записывает в mp_high_water значение base_t::pptr()
136   Операция — typedef typename vector_type::size_type size_type;
137   Объявляет — char_type *old_ptr = base_t::pbase();
138   Объявляет — size_type high_pos = size_type(mp_high_water-old_ptr);
139   Если (m_vect.size() > high_pos)
140     Вызывает m_vect.resize(high_pos)
142     Объявляет — off_type old_pos = base_t::pptr() - base_t::pbase();
143     Вызывает const_cast<basic_vectorbuf*>(this)->base_t::setp(old_ptr, old_ptr + high_pos)
144     Вызывает const_cast<basic_vectorbuf*>(this)->pbump(old_pos)
147 Возвращает m_vect
```

<a id="sym-1671741"></a>

## boost::interprocess::basic_vectorbuf::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 153 · function

```
void boost::interprocess::basic_vectorbuf::reserve(typename vector_type::size_type size)
```

AST · строки 153–166

```
155 Если (this->m_mode & std::ios_base::out && size > m_vect.size())
156   Объявляет — off_type write_pos = base_t::pptr() - base_t::pbase();
157   Объявляет — off_type read_pos = base_t::gptr() - base_t::eback();
159   Вызывает m_vect.reserve(size)
160   Вызывает this->initialize_pointers()
161   Вызывает this->pbump(write_pos)
162   Если (this->m_mode & std::ios_base::in)
163     Вызывает base_t::setg(base_t::eback(), base_t::eback() + read_pos, base_t::egptr())
```

<a id="sym-1671742"></a>

## boost::interprocess::basic_vectorbuf::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 170 · function

```
void boost::interprocess::basic_vectorbuf::clear()
```

AST · строки 170–171

```
171 Вызывает m_vect.clear()
171 Вызывает this->initialize_pointers()
```

<a id="sym-1671743"></a>

## boost::interprocess::basic_vectorbuf::initialize_pointers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 178 · function

```
void boost::interprocess::basic_vectorbuf::initialize_pointers()
```

AST · строки 178–215

```
181 Если (!(m_mode & std::ios_base::out))
182   Если (m_vect.empty())
183     Вызывает this->setg(0, 0, 0)
185   Иначе
186     Вызывает this->setg(&m_vect[0], &m_vect[0], &m_vect[0] + m_vect.size())
191 Если (m_mode & std::ios_base::out)
193   Объявляет — off_type real_size = static_cast<off_type>(m_vect.size());
195   Вызывает m_vect.resize(m_vect.capacity())
196   Вызывает BOOST_ASSERT(m_vect.size() == m_vect.capacity())
198   Записывает в mp_high_water значение m_vect.size() ? (&m_vect[0] + real_size) : 0
200   Если (m_vect.empty())
201     Вызывает this->setp(0, 0)
202     Если (m_mode & std::ios_base::in)
203       Вызывает this->setg(0, 0, 0)
205   Иначе
206     Объявляет — char_type *p = &m_vect[0];
207     Вызывает this->setp(p, p + m_vect.size())
208     Если (m_mode & std::ios_base::in)
209       Вызывает this->setg(p, p, p + real_size)
211   Если (m_mode & (std::ios_base::app | std::ios_base::ate))
212     Вызывает this->pbump(real_size)
```

<a id="sym-1671744"></a>

## boost::interprocess::basic_vectorbuf::pbump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 218 · function

```
void boost::interprocess::basic_vectorbuf::pbump(off_type delta)
```

AST · строки 218–225

```
219 Если (delta > INT_MAX)
220   Цикл — for (off_type d = delta / INT_MAX; d > 0; d--)
221     Вызывает base_t::pbump(INT_MAX)
222   Обновляет delta операцией %= с INT_MAX
224 Вызывает base_t::pbump((int)delta)
```

<a id="sym-1671745"></a>

## boost::interprocess::basic_vectorbuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 228 · function

```
int_type boost::interprocess::basic_vectorbuf::underflow()
```

Границы Ctags · строки 228–241

```
230 Если (base_t::gptr() == 0)
231   Возвращает CharTraits::eof()
232 Если (m_mode & std::ios_base::out)
233   Если (mp_high_water < base_t::pptr())
234     Записывает в mp_high_water значение base_t::pptr()
235   Если (base_t::egptr() < mp_high_water)
236     Вызывает base_t::setg(base_t::eback(), base_t::gptr(), mp_high_water)
238 Если (base_t::gptr() < base_t::egptr())
239   Возвращает CharTraits::to_int_type(*base_t::gptr())
240 Возвращает CharTraits::eof()
```

<a id="sym-1671746"></a>

## boost::interprocess::basic_vectorbuf::pbackfail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 243 · function

```
int_type boost::interprocess::basic_vectorbuf::pbackfail(int_type c=CharTraits::eof ())
```

AST · строки 243–266

```
245 Если (this->gptr() != this->eback())
246   Если (!CharTraits::eq_int_type(c, CharTraits::eof()))
247     Если (CharTraits::eq(CharTraits::to_char_type(c), this->gptr()[-1]))
248       Вызывает this->gbump(-1)
249       Возвращает c
251     Иначе
251       Если (m_mode & std::ios_base::out)
252         Вызывает this->gbump(-1)
253         Записывает в *this->gptr() значение CharTraits::to_char_type(c)
254         Возвращает c
256       Иначе
257         Возвращает CharTraits::eof()
259   Иначе
260     Вызывает this->gbump(-1)
261     Возвращает CharTraits::not_eof(c)
264 Иначе
265   Возвращает CharTraits::eof()
```

<a id="sym-1671747"></a>

## boost::interprocess::basic_vectorbuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 268 · function

```
int_type boost::interprocess::basic_vectorbuf::overflow(int_type c=CharTraits::eof ())
```

AST · строки 268–299

```
270 Если (m_mode & std::ios_base::out)
271   Если (!CharTraits::eq_int_type(c, CharTraits::eof()))
272     Операция — typedef typename vector_type::difference_type dif_t;
275     Объявляет — dif_t new_outpos = base_t::pptr() - base_t::pbase() + 1;
277     Объявляет — dif_t hipos = mp_high_water - base_t::pbase();
278     Если (hipos < new_outpos)
279       Записывает в hipos значение new_outpos
281     Вызывает m_vect.push_back(CharTraits::to_char_type(c))
282     Вызывает m_vect.resize(m_vect.capacity())
283     Вызывает BOOST_ASSERT(m_vect.size() == m_vect.capacity())
284     Объявляет — char_type* p = const_cast<char_type*>(&m_vect[0]);
286     Вызывает base_t::setp(p, p + (dif_t)m_vect.size())
287     Записывает в mp_high_water значение p + hipos
288     Если (m_mode & std::ios_base::in)
289       Вызывает base_t::setg(p, p + (base_t::gptr() - base_t::eback()), mp_high_water)
291     Вызывает this->pbump((off_type)new_outpos)
292     Возвращает c
294   Иначе
295     Возвращает CharTraits::not_eof(c)
297 Иначе
298   Возвращает CharTraits::eof()
```

<a id="sym-1671748"></a>

## boost::interprocess::basic_vectorbuf::seekoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 301 · function

```
pos_type boost::interprocess::basic_vectorbuf::seekoff(off_type off,std::ios_base::seekdir dir,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 301–368

```
306 Объявляет — bool in(0 != (mode & std::ios_base::in)), out(0 != (mode & std::ios_base::out));
308 Если (!in & !out)
309   Возвращает pos_type(off_type(-1))
310 Иначе
310   Если ((in && out) && (dir == std::ios_base::cur))
311     Возвращает pos_type(off_type(-1))
312   Иначе
312     Если ((in && (!(m_mode & std::ios_base::in) || (off != 0 && this->gptr() == 0) )) || (out && (!(m_mode & std::ios_base::out) || (off != 0 && this->pptr() == 0))))
314       Возвращает pos_type(off_type(-1))
316 Объявляет — off_type newoff;
320 Объявляет — off_type limit;
321 Если (m_mode & std::ios_base::out)
324   Если (mp_high_water < base_t::pptr())
325     Записывает в mp_high_water значение base_t::pptr()
327   Если (m_mode & std::ios_base::in)
328     Если (base_t::egptr() < mp_high_water)
329       Вызывает base_t::setg(base_t::eback(), base_t::gptr(), mp_high_water)
331   Записывает в limit значение static_cast<off_type>(mp_high_water - base_t::pbase())
333 Иначе
334   Записывает в limit значение static_cast<off_type>(m_vect.size())
337 Выбор ветви — switch(dir)
338   Ветка std::ios_base::beg
339     Записывает в newoff значение 0
340     Выходит из ближайшего цикла или switch — break;
341   Ветка std::ios_base::end
342     Записывает в newoff значение limit
343     Выходит из ближайшего цикла или switch — break;
344   Ветка std::ios_base::cur
345     Записывает в newoff значение in ? static_cast<std::streamoff>(this->gptr() - this->eback()) : static_cast<std::streamoff>(this->pptr() - this->pbase())
347     Выходит из ближайшего цикла или switch — break;
348   Ветка default
349     Возвращает pos_type(off_type(-1))
352 Обновляет newoff операцией += с off
354 Если (newoff < 0 || newoff > limit)
355   Возвращает pos_type(-1)
356 Если (m_mode & std::ios_base::app && mode & std::ios_base::out && newoff != limit)
357   Возвращает pos_type(-1)
361 Если (in)
362   Вызывает base_t::setg(base_t::eback(), base_t::eback() + newoff, base_t::egptr())
363 Если (out)
364   Вызывает base_t::setp(base_t::pbase(), base_t::epptr())
365   Вызывает this->pbump(newoff)
367 Возвращает pos_type(newoff)
```

<a id="sym-1671749"></a>

## boost::interprocess::basic_vectorbuf::seekpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 370 · function

```
pos_type boost::interprocess::basic_vectorbuf::seekpos(pos_type pos,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 370–372

```
372 Возвращает seekoff(pos - pos_type(off_type(0)), std::ios_base::beg, mode)
```

<a id="sym-1671750"></a>

## boost::interprocess::basic_ivectorstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 407 · function

```
vectorbuf_t & boost::interprocess::basic_ivectorstream::get_buf()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 407–407

```
407 Возвращает *this
```

<a id="sym-1671751"></a>

## boost::interprocess::basic_ivectorstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 408 · function

```
const vectorbuf_t & boost::interprocess::basic_ivectorstream::get_buf() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 408–408

```
408 Возвращает *this
```

<a id="sym-1671752"></a>

## boost::interprocess::basic_ivectorstream::basic_ivectorstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 415 · function

```
boost::interprocess::basic_ivectorstream::basic_ivectorstream(std::ios_base::openmode mode=std::ios_base::in)
```

AST · строки 415–420

```
416 Инициализирует — : base_t(0) //Initializes first the base class to safely init the virtual basic_ios base //(via basic_ios::init() call in base_t's constructor) without the risk of a //previous throwing vectorbuf constructor. Set the streambuf after risk has gone. , vectorbuf_t(mode | std::ios_base::in)
420 Вызывает this->base_t::rdbuf(&get_buf())
```

<a id="sym-1671753"></a>

## boost::interprocess::basic_ivectorstream::basic_ivectorstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 425 · function

```
boost::interprocess::basic_ivectorstream::basic_ivectorstream(const VectorParameter & param,std::ios_base::openmode mode=std::ios_base::in)
```

AST · строки 425–431

```
427 Инициализирует — : vectorbuf_t(param, mode | std::ios_base::in) //basic_ios_t() is constructed uninitialized as virtual base //and initialized inside base_t calling basic_ios::init() , base_t(&get_buf())
431 Пустое тело функции.
```

<a id="sym-1671754"></a>

## boost::interprocess::basic_ivectorstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 436 · function

```
basic_vectorbuf<CharVector,CharTraits> * boost::interprocess::basic_ivectorstream::rdbuf() const
```

AST · строки 436–437

```
437 Возвращает const_cast<basic_vectorbuf<CharVector, CharTraits>*>(&get_buf())
```

<a id="sym-1671755"></a>

## boost::interprocess::basic_ivectorstream::swap_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 442 · function

```
void boost::interprocess::basic_ivectorstream::swap_vector(vector_type & vect)
```

AST · строки 442–443

```
443 Вызывает get_buf().swap_vector(vect)
```

<a id="sym-1671756"></a>

## boost::interprocess::basic_ivectorstream::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 447 · function

```
const vector_type & boost::interprocess::basic_ivectorstream::vector() const
```

Границы Ctags · строки 447–448

```
448 Возвращает get_buf().vector()
```

<a id="sym-1671757"></a>

## boost::interprocess::basic_ivectorstream::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 453 · function

```
void boost::interprocess::basic_ivectorstream::reserve(typename vector_type::size_type size)
```

AST · строки 453–454

```
454 Вызывает get_buf().reserve(size)
```

<a id="sym-1671758"></a>

## boost::interprocess::basic_ivectorstream::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 458 · function

```
void boost::interprocess::basic_ivectorstream::clear()
```

AST · строки 458–459

```
459 Вызывает get_buf().clear()
```

<a id="sym-1671759"></a>

## boost::interprocess::basic_ovectorstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 488 · function

```
vectorbuf_t & boost::interprocess::basic_ovectorstream::get_buf()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 488–488

```
488 Возвращает *this
```

<a id="sym-1671760"></a>

## boost::interprocess::basic_ovectorstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 489 · function

```
const vectorbuf_t & boost::interprocess::basic_ovectorstream::get_buf() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 489–489

```
489 Возвращает *this
```

<a id="sym-1671761"></a>

## boost::interprocess::basic_ovectorstream::basic_ovectorstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 495 · function

```
boost::interprocess::basic_ovectorstream::basic_ovectorstream(std::ios_base::openmode mode=std::ios_base::out)
```

AST · строки 495–500

```
496 Инициализирует — : base_t(0) //Initializes first the base class to safely init the virtual basic_ios base //(via basic_ios::init() call in base_t's constructor) without the risk of a //previous throwing vectorbuf constructor. Set the streambuf after risk has gone. , vectorbuf_t(mode | std::ios_base::out)
500 Вызывает this->base_t::rdbuf(&get_buf())
```

<a id="sym-1671762"></a>

## boost::interprocess::basic_ovectorstream::basic_ovectorstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 505 · function

```
boost::interprocess::basic_ovectorstream::basic_ovectorstream(const VectorParameter & param,std::ios_base::openmode mode=std::ios_base::out)
```

AST · строки 505–511

```
507 Инициализирует — : base_t(0) //Initializes first the base class to safely init the virtual basic_ios base //(via basic_ios::init() call in base_t's constructor) without the risk of a //previous throwing vectorbuf constructor. Set the streambuf after risk has gone. , vectorbuf_t(param, mode | std::ios_base::out)
511 Вызывает this->base_t::rdbuf(&get_buf())
```

<a id="sym-1671763"></a>

## boost::interprocess::basic_ovectorstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 516 · function

```
basic_vectorbuf<CharVector,CharTraits> * boost::interprocess::basic_ovectorstream::rdbuf() const
```

AST · строки 516–517

```
517 Возвращает const_cast<basic_vectorbuf<CharVector, CharTraits>*>(&get_buf())
```

<a id="sym-1671764"></a>

## boost::interprocess::basic_ovectorstream::swap_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 522 · function

```
void boost::interprocess::basic_ovectorstream::swap_vector(vector_type & vect)
```

AST · строки 522–523

```
523 Вызывает get_buf().swap_vector(vect)
```

<a id="sym-1671765"></a>

## boost::interprocess::basic_ovectorstream::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 527 · function

```
const vector_type & boost::interprocess::basic_ovectorstream::vector() const
```

Границы Ctags · строки 527–528

```
528 Возвращает get_buf().vector()
```

<a id="sym-1671766"></a>

## boost::interprocess::basic_ovectorstream::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 533 · function

```
void boost::interprocess::basic_ovectorstream::reserve(typename vector_type::size_type size)
```

AST · строки 533–534

```
534 Вызывает get_buf().reserve(size)
```

<a id="sym-1671767"></a>

## boost::interprocess::basic_vectorstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 563 · function

```
vectorbuf_t & boost::interprocess::basic_vectorstream::get_buf()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 563–563

```
563 Возвращает *this
```

<a id="sym-1671768"></a>

## boost::interprocess::basic_vectorstream::get_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 564 · function

```
const vectorbuf_t & boost::interprocess::basic_vectorstream::get_buf() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 564–564

```
564 Возвращает *this
```

<a id="sym-1671769"></a>

## boost::interprocess::basic_vectorstream::basic_vectorstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 570 · function

```
boost::interprocess::basic_vectorstream::basic_vectorstream(std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 570–576

```
572 Инициализирует — : base_t(0) //Initializes first the base class to safely init the virtual basic_ios base //(via basic_ios::init() call in base_t's constructor) without the risk of a //previous throwing vectorbuf constructor. Set the streambuf after risk has gone. , vectorbuf_t(mode)
576 Вызывает this->base_t::rdbuf(&get_buf())
```

<a id="sym-1671770"></a>

## boost::interprocess::basic_vectorstream::basic_vectorstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 581 · function

```
boost::interprocess::basic_vectorstream::basic_vectorstream(const VectorParameter & param,std::ios_base::openmode mode=std::ios_base::in|std::ios_base::out)
```

AST · строки 581–587

```
583 Инициализирует — : base_t(0) //Initializes first the base class to safely init the virtual basic_ios base //(via basic_ios::init() call in base_t's constructor) without the risk of a //previous throwing vectorbuf constructor. Set the streambuf after risk has gone. , vectorbuf_t(param, mode)
587 Вызывает this->base_t::rdbuf(&get_buf())
```

<a id="sym-1671771"></a>

## boost::interprocess::basic_vectorstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 591 · function

```
basic_vectorbuf<CharVector,CharTraits> * boost::interprocess::basic_vectorstream::rdbuf() const
```

AST · строки 591–592

```
592 Возвращает const_cast<basic_vectorbuf<CharVector, CharTraits>*>(&get_buf())
```

<a id="sym-1671772"></a>

## boost::interprocess::basic_vectorstream::swap_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 597 · function

```
void boost::interprocess::basic_vectorstream::swap_vector(vector_type & vect)
```

AST · строки 597–598

```
598 Вызывает get_buf().swap_vector(vect)
```

<a id="sym-1671773"></a>

## boost::interprocess::basic_vectorstream::vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 602 · function

```
const vector_type & boost::interprocess::basic_vectorstream::vector() const
```

Границы Ctags · строки 602–603

```
603 Возвращает get_buf().vector()
```

<a id="sym-1671774"></a>

## boost::interprocess::basic_vectorstream::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 608 · function

```
void boost::interprocess::basic_vectorstream::reserve(typename vector_type::size_type size)
```

AST · строки 608–609

```
609 Вызывает get_buf().reserve(size)
```

<a id="sym-1671775"></a>

## boost::interprocess::basic_vectorstream::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/streams/vectorstream.hpp, строка 613 · function

```
void boost::interprocess::basic_vectorstream::clear()
```

AST · строки 613–614

```
614 Вызывает get_buf().clear()
```

<a id="sym-1671776"></a>

## boost::interprocess::ipcdetail::try_based_timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/common_algorithms.hpp, строка 33 · function

```
bool boost::interprocess::ipcdetail::try_based_timed_lock(MutexType & m,const TimePoint & abs_time)
```

AST · строки 33–57

```
36 Если (is_pos_infinity(abs_time))
37   Вызывает m.lock()
38   Возвращает true
44 Иначе
44   Если (m.try_lock())
45     Возвращает true
47   Иначе
48     Объявляет — spin_wait swait;
49     Цикл с условием — while(microsec_clock<TimePoint>::universal_time() < abs_time)
50       Если (m.try_lock())
51         Возвращает true
53       Вызывает swait.yield()
55     Возвращает false
```

<a id="sym-1671777"></a>

## boost::interprocess::ipcdetail::try_based_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/common_algorithms.hpp, строка 60 · function

```
void boost::interprocess::ipcdetail::try_based_lock(MutexType & m)
```

AST · строки 60–74

```
62 Если (!m.try_lock())
63   Объявляет — spin_wait swait;
64   Тело цикла — do
65     Если (m.try_lock())
66       Выходит из ближайшего цикла или switch — break;
68     Иначе
69       Вызывает swait.yield()
64   Условие продолжения — (1)
```

<a id="sym-1671778"></a>

## boost::interprocess::ipcdetail::timeout_when_locking_aware_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/common_algorithms.hpp, строка 77 · function

```
void boost::interprocess::ipcdetail::timeout_when_locking_aware_lock(MutexType & m)
```

AST · строки 77–90

```
79 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_ENABLE_TIMEOUT_WHEN_LOCKING
80   Если (!m.timed_lock(microsec_clock<ustime>::universal_time() + usduration_from_milliseconds(BOOST_INTERPROCESS_TIMEOUT_WHEN_LOCKING_DURATION_MS)))
83     Выбрасывает исключение — throw interprocess_exception(timeout_when_locking_error , "Interprocess mutex timeout when locking. Possible deadlock: " "owner died without unlocking?");
87   Ветка препроцессора — #else
88     Вызывает m.lock()
```

<a id="sym-1671779"></a>

## boost::interprocess::ipcdetail::condition_algorithm_8a::condition_algorithm_8a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 186 · prototype

```
boost::interprocess::ipcdetail::condition_algorithm_8a::condition_algorithm_8a()
```

Реализация для этой записи пока не установлена.

<a id="sym-1671780"></a>

## boost::interprocess::ipcdetail::condition_algorithm_8a::~condition_algorithm_8a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 187 · prototype

```
boost::interprocess::ipcdetail::condition_algorithm_8a::~condition_algorithm_8a()
```

Реализация для этой записи пока не установлена.

<a id="sym-1671781"></a>

## boost::interprocess::ipcdetail::condition_algorithm_8a::condition_algorithm_8a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 188 · prototype

```
boost::interprocess::ipcdetail::condition_algorithm_8a::condition_algorithm_8a(const condition_algorithm_8a &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671782"></a>

## boost::interprocess::ipcdetail::condition_algorithm_8a::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 189 · prototype

```
condition_algorithm_8a & boost::interprocess::ipcdetail::condition_algorithm_8a::operator =(const condition_algorithm_8a &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671783"></a>

## boost::interprocess::ipcdetail::condition_algorithm_8a::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 197 · function

```
bool boost::interprocess::ipcdetail::condition_algorithm_8a::wait(ConditionMembers & data,Lock & lock,const TimePoint & abs_time)
```

AST · строки 197–257

```
200 Объявляет — integer_type nsignals_was_left = 0;
201 Объявляет — integer_type nwaiters_was_gone = 0;
203 Вызывает data.get_sem_block_lock().wait()
204 Операция — ++data.get_nwaiters_blocked()
205 Вызывает data.get_sem_block_lock().post()
208 Объявляет — lock_inverter<Lock> inverted_lock(lock);
209 Объявляет — scoped_lock<lock_inverter<Lock> > external_unlock(inverted_lock);
211 Объявляет — bool bTimedOut = !do_sem_timed_wait(data.get_sem_block_queue(), abs_time, bool_<TimeoutEnabled>());
214 Объявляет — scoped_lock<mutex_type> locker(data.get_mtx_unblock_lock());
215 Если ( 0 != (nsignals_was_left = data.get_nwaiters_to_unblock()) )
216   Если ( bTimedOut )
217     Если ( 0 != data.get_nwaiters_blocked() )
218       Операция — data.get_nwaiters_blocked()--
220     Иначе
221       Операция — data.get_nwaiters_gone()++
224   Если ( 0 == --data.get_nwaiters_to_unblock() )
225     Если ( 0 != data.get_nwaiters_blocked() )
226       Вызывает data.get_sem_block_lock().post()
227       Записывает в nsignals_was_left значение 0
229     Иначе
229       Если ( 0 != (nwaiters_was_gone = data.get_nwaiters_gone()) )
230         Записывает в data.get_nwaiters_gone() значение 0
234 Иначе
234   Если ( (std::numeric_limits<integer_type>::max)()/2 == ++data.get_nwaiters_gone() )
236     Вызывает data.get_sem_block_lock().wait()
237     Обновляет data.get_nwaiters_blocked() операцией -= с data.get_nwaiters_gone()
238     Вызывает data.get_sem_block_lock().post()
239     Записывает в data.get_nwaiters_gone() значение 0
244 Если ( 1 == nsignals_was_left )
245   Если ( 0 != nwaiters_was_gone )
247     Цикл с условием — while ( nwaiters_was_gone-- )
248       Вызывает data.get_sem_block_queue().wait()
251   Вызывает data.get_sem_block_lock().post()
256 Возвращает ( bTimedOut ) ? false : true
```

<a id="sym-1671784"></a>

## boost::interprocess::ipcdetail::condition_algorithm_8a::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 259 · function

```
void boost::interprocess::ipcdetail::condition_algorithm_8a::signal(ConditionMembers & data,bool broadcast)
```

AST · строки 259–303

```
261 Объявляет — integer_type nsignals_to_issue;
264 Объявляет — scoped_lock<mutex_type> locker(data.get_mtx_unblock_lock());
266 Если ( 0 != data.get_nwaiters_to_unblock() )
267   Если ( 0 == data.get_nwaiters_blocked() )
269     Завершает вызов без значения
271   Если (broadcast)
272     Обновляет data.get_nwaiters_to_unblock() операцией += с nsignals_to_issue = data.get_nwaiters_blocked()
273     Записывает в data.get_nwaiters_blocked() значение 0
275   Иначе
276     Записывает в nsignals_to_issue значение 1
277     Операция — data.get_nwaiters_to_unblock()++
278     Операция — data.get_nwaiters_blocked()--
281 Иначе
281   Если ( data.get_nwaiters_blocked() > data.get_nwaiters_gone() )
282     Вызывает data.get_sem_block_lock().wait()
283     Если ( 0 != data.get_nwaiters_gone() )
284       Обновляет data.get_nwaiters_blocked() операцией -= с data.get_nwaiters_gone()
285       Записывает в data.get_nwaiters_gone() значение 0
287     Если (broadcast)
288       Записывает в nsignals_to_issue значение data.get_nwaiters_to_unblock() = data.get_nwaiters_blocked()
289       Записывает в data.get_nwaiters_blocked() значение 0
291     Иначе
292       Записывает в nsignals_to_issue значение data.get_nwaiters_to_unblock() = 1
293       Операция — data.get_nwaiters_blocked()--
296   Иначе
298     Завершает вызов без значения
302 Вызывает data.get_sem_block_queue().post(nsignals_to_issue)
```

<a id="sym-1671785"></a>

## boost::interprocess::ipcdetail::condition_algorithm_8a::do_sem_timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 307 · function

```
bool boost::interprocess::ipcdetail::condition_algorithm_8a::do_sem_timed_wait(semaphore_type & sem,const TimePoint & abs_time,bool_<true>)
```

Возвращает результат sem.timed_wait с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–308

```
308 Возвращает sem.timed_wait(abs_time)
```

<a id="sym-1671786"></a>

## boost::interprocess::ipcdetail::condition_algorithm_8a::do_sem_timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 311 · function

```
bool boost::interprocess::ipcdetail::condition_algorithm_8a::do_sem_timed_wait(semaphore_type & sem,const TimePoint &,bool_<false>)
```

AST · строки 311–312

```
312 Вызывает sem.wait()
312 Возвращает true
```

<a id="sym-1671787"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::condition_8a_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 319 · prototype

```
boost::interprocess::ipcdetail::condition_8a_wrapper::condition_8a_wrapper(const condition_8a_wrapper &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671788"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 320 · prototype

```
condition_8a_wrapper & boost::interprocess::ipcdetail::condition_8a_wrapper::operator =(const condition_8a_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671789"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::condition_8a_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 327 · function

```
boost::interprocess::ipcdetail::condition_8a_wrapper::condition_8a_wrapper()
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1671790"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::get_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 332 · function

```
ConditionMembers & boost::interprocess::ipcdetail::condition_8a_wrapper::get_members()
```

Границы Ctags · строки 332–333

```
333 Возвращает m_data
```

<a id="sym-1671791"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::get_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 335 · function

```
const ConditionMembers & boost::interprocess::ipcdetail::condition_8a_wrapper::get_members() const
```

Границы Ctags · строки 335–336

```
336 Возвращает m_data
```

<a id="sym-1671792"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 338 · function

```
void boost::interprocess::ipcdetail::condition_8a_wrapper::notify_one()
```

Передаёт управление algo_type::signal с аргументами m_data, false. Сам вызов записан как отдельная инструкция.

AST · строки 338–339

```
339 Вызывает algo_type::signal(m_data, false)
```

<a id="sym-1671793"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 341 · function

```
void boost::interprocess::ipcdetail::condition_8a_wrapper::notify_all()
```

Передаёт управление algo_type::signal с аргументами m_data, true. Сам вызов записан как отдельная инструкция.

AST · строки 341–342

```
342 Вызывает algo_type::signal(m_data, true)
```

<a id="sym-1671794"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 345 · function

```
void boost::interprocess::ipcdetail::condition_8a_wrapper::wait(L & lock)
```

AST · строки 345–350

```
347 Если (!lock)
348   Выбрасывает исключение — throw lock_exception();
349 Вызывает algo_type::template wait<false>(m_data, lock, 0)
```

<a id="sym-1671795"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 353 · function

```
void boost::interprocess::ipcdetail::condition_8a_wrapper::wait(L & lock,Pr pred)
```

AST · строки 353–360

```
355 Если (!lock)
356   Выбрасывает исключение — throw lock_exception();
358 Цикл с условием — while (!pred())
359   Вызывает algo_type::template wait<false>(m_data, lock, 0)
```

<a id="sym-1671796"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 363 · function

```
bool boost::interprocess::ipcdetail::condition_8a_wrapper::timed_wait(L & lock,const TimePoint & abs_time)
```

AST · строки 363–368

```
365 Если (!lock)
366   Выбрасывает исключение — throw lock_exception();
367 Возвращает algo_type::template wait<true>(m_data, lock, abs_time)
```

<a id="sym-1671797"></a>

## boost::interprocess::ipcdetail::condition_8a_wrapper::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_algorithm_8a.hpp, строка 371 · function

```
bool boost::interprocess::ipcdetail::condition_8a_wrapper::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

AST · строки 371–380

```
373 Если (!lock)
374   Выбрасывает исключение — throw lock_exception();
375 Цикл с условием — while (!pred())
376   Если (!algo_type::template wait<true>(m_data, lock, abs_time))
377     Возвращает pred()
379 Возвращает true
```

<a id="sym-1671798"></a>

## boost::interprocess::ipcdetail::condition_any_algorithm::condition_any_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 63 · prototype

```
boost::interprocess::ipcdetail::condition_any_algorithm::condition_any_algorithm()
```

Реализация для этой записи пока не установлена.

<a id="sym-1671799"></a>

## boost::interprocess::ipcdetail::condition_any_algorithm::~condition_any_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 64 · prototype

```
boost::interprocess::ipcdetail::condition_any_algorithm::~condition_any_algorithm()
```

Реализация для этой записи пока не установлена.

<a id="sym-1671800"></a>

## boost::interprocess::ipcdetail::condition_any_algorithm::condition_any_algorithm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 65 · prototype

```
boost::interprocess::ipcdetail::condition_any_algorithm::condition_any_algorithm(const condition_any_algorithm &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671801"></a>

## boost::interprocess::ipcdetail::condition_any_algorithm::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 66 · prototype

```
condition_any_algorithm & boost::interprocess::ipcdetail::condition_any_algorithm::operator =(const condition_any_algorithm &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671802"></a>

## boost::interprocess::ipcdetail::condition_any_algorithm::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 73 · function

```
void boost::interprocess::ipcdetail::condition_any_algorithm::wait(ConditionAnyMembers & data,Lock & lock)
```

AST · строки 73–86

```
76 Объявляет — scoped_lock<mutex_type> internal_lock(data.get_mutex());
78 Объявляет — lock_inverter<Lock> inverted_lock(lock);
79 Объявляет — scoped_lock<lock_inverter<Lock> > external_unlock(inverted_lock);
81 Объявляет — scoped_lock<mutex_type> internal_unlock;
82 Вызывает internal_lock.swap(internal_unlock)
83 Вызывает data.get_condvar().wait(internal_unlock)
```

<a id="sym-1671803"></a>

## boost::interprocess::ipcdetail::condition_any_algorithm::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 89 · function

```
bool boost::interprocess::ipcdetail::condition_any_algorithm::timed_wait(ConditionAnyMembers & data,Lock & lock,const TimePoint & abs_time)
```

AST · строки 89–103

```
92 Объявляет — scoped_lock<mutex_type> internal_lock(data.get_mutex());
95 Объявляет — lock_inverter<Lock> inverted_lock(lock);
96 Объявляет — scoped_lock<lock_inverter<Lock> > external_unlock(inverted_lock);
98 Объявляет — scoped_lock<mutex_type> internal_unlock;
99 Вызывает internal_lock.swap(internal_unlock)
100 Возвращает data.get_condvar().timed_wait(internal_unlock, abs_time)
```

<a id="sym-1671804"></a>

## boost::interprocess::ipcdetail::condition_any_algorithm::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 105 · function

```
void boost::interprocess::ipcdetail::condition_any_algorithm::signal(ConditionAnyMembers & data,bool broadcast)
```

AST · строки 105–114

```
107 Объявляет — scoped_lock<mutex_type> internal_lock(data.get_mutex());
108 Если (broadcast)
109   Вызывает data.get_condvar().notify_all()
111 Иначе
112   Вызывает data.get_condvar().notify_one()
```

<a id="sym-1671805"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::condition_any_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 122 · prototype

```
boost::interprocess::ipcdetail::condition_any_wrapper::condition_any_wrapper(const condition_any_wrapper &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671806"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 123 · prototype

```
condition_any_wrapper & boost::interprocess::ipcdetail::condition_any_wrapper::operator =(const condition_any_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671807"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::condition_any_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 130 · function

```
boost::interprocess::ipcdetail::condition_any_wrapper::condition_any_wrapper()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1671808"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::~condition_any_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 132 · function

```
boost::interprocess::ipcdetail::condition_any_wrapper::~condition_any_wrapper()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1671809"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::get_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 134 · function

```
ConditionAnyMembers & boost::interprocess::ipcdetail::condition_any_wrapper::get_members()
```

Границы Ctags · строки 134–135

```
135 Возвращает m_data
```

<a id="sym-1671810"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::get_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 137 · function

```
const ConditionAnyMembers & boost::interprocess::ipcdetail::condition_any_wrapper::get_members() const
```

Границы Ctags · строки 137–138

```
138 Возвращает m_data
```

<a id="sym-1671811"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 140 · function

```
void boost::interprocess::ipcdetail::condition_any_wrapper::notify_one()
```

Передаёт управление algo_type::signal с аргументами m_data, false. Сам вызов записан как отдельная инструкция.

AST · строки 140–141

```
141 Вызывает algo_type::signal(m_data, false)
```

<a id="sym-1671812"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 143 · function

```
void boost::interprocess::ipcdetail::condition_any_wrapper::notify_all()
```

Передаёт управление algo_type::signal с аргументами m_data, true. Сам вызов записан как отдельная инструкция.

AST · строки 143–144

```
144 Вызывает algo_type::signal(m_data, true)
```

<a id="sym-1671813"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 147 · function

```
void boost::interprocess::ipcdetail::condition_any_wrapper::wait(Lock & lock)
```

AST · строки 147–152

```
149 Если (!lock)
150   Выбрасывает исключение — throw lock_exception();
151 Вызывает algo_type::wait(m_data, lock)
```

<a id="sym-1671814"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 155 · function

```
void boost::interprocess::ipcdetail::condition_any_wrapper::wait(L & lock,Pr pred)
```

AST · строки 155–162

```
157 Если (!lock)
158   Выбрасывает исключение — throw lock_exception();
160 Цикл с условием — while (!pred())
161   Вызывает algo_type::wait(m_data, lock)
```

<a id="sym-1671815"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 165 · function

```
bool boost::interprocess::ipcdetail::condition_any_wrapper::timed_wait(L & lock,const TimePoint & abs_time)
```

AST · строки 165–170

```
167 Если (!lock)
168   Выбрасывает исключение — throw lock_exception();
169 Возвращает algo_type::timed_wait(m_data, lock, abs_time)
```

<a id="sym-1671816"></a>

## boost::interprocess::ipcdetail::condition_any_wrapper::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/condition_any_algorithm.hpp, строка 173 · function

```
bool boost::interprocess::ipcdetail::condition_any_wrapper::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

AST · строки 173–182

```
175 Если (!lock)
176   Выбрасывает исключение — throw lock_exception();
177 Цикл с условием — while (!pred())
178   Если (!algo_type::timed_wait(m_data, lock, abs_time))
179     Возвращает pred()
181 Возвращает true
```

<a id="sym-1671817"></a>

## boost::interprocess::ipcdetail::internal_mutex_lock::internal_mutex_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 38 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::ipcdetail::internal_mutex_lock::internal_mutex_lock(Lock & l)
```

Границы Ctags · строки 38–40

```
40 Пустое тело функции.
```

<a id="sym-1671818"></a>

## boost::interprocess::ipcdetail::internal_mutex_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 42 · function

```
BOOST_INTERPROCESS_FORCEINLINE mutex_type * boost::interprocess::ipcdetail::internal_mutex_lock::mutex() const
```

AST · строки 42–43

```
43 Возвращает l_ ? &l_.mutex()->internal_mutex() : 0
```

<a id="sym-1671819"></a>

## boost::interprocess::ipcdetail::internal_mutex_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 45 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::ipcdetail::internal_mutex_lock::lock()
```

Передаёт управление l_.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает l_.lock()
```

<a id="sym-1671820"></a>

## boost::interprocess::ipcdetail::internal_mutex_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 47 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::ipcdetail::internal_mutex_lock::unlock()
```

Передаёт управление l_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает l_.unlock()
```

<a id="sym-1671821"></a>

## boost::interprocess::ipcdetail::internal_mutex_lock::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 49 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::ipcdetail::internal_mutex_lock::operator unspecified_bool_type() const
```

Границы Ctags · строки 49–50

```
50 Возвращает l_ ? &internal_mutex_lock::lock : 0
```

<a id="sym-1671822"></a>

## boost::interprocess::ipcdetail::lock_inverter::lock_inverter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 61 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::ipcdetail::lock_inverter::lock_inverter(Lock & l)
```

Границы Ctags · строки 61–63

```
63 Пустое тело функции.
```

<a id="sym-1671823"></a>

## boost::interprocess::ipcdetail::lock_inverter::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 65 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::ipcdetail::lock_inverter::lock()
```

Передаёт управление l_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает l_.unlock()
```

<a id="sym-1671824"></a>

## boost::interprocess::ipcdetail::lock_inverter::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 67 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::ipcdetail::lock_inverter::unlock()
```

Передаёт управление l_.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает l_.lock()
```

<a id="sym-1671825"></a>

## boost::interprocess::ipcdetail::lock_to_sharable::lock_to_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 76 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::ipcdetail::lock_to_sharable::lock_to_sharable(Lock & l)
```

Границы Ctags · строки 76–78

```
78 Пустое тело функции.
```

<a id="sym-1671826"></a>

## boost::interprocess::ipcdetail::lock_to_sharable::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 80 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::ipcdetail::lock_to_sharable::lock()
```

Передаёт управление l_.lock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает l_.lock_sharable()
```

<a id="sym-1671827"></a>

## boost::interprocess::ipcdetail::lock_to_sharable::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 82 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::ipcdetail::lock_to_sharable::try_lock()
```

Возвращает результат l_.try_lock_sharable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает l_.try_lock_sharable()
```

<a id="sym-1671828"></a>

## boost::interprocess::ipcdetail::lock_to_sharable::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 84 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::ipcdetail::lock_to_sharable::unlock()
```

Передаёт управление l_.unlock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает l_.unlock_sharable()
```

<a id="sym-1671829"></a>

## boost::interprocess::ipcdetail::lock_to_wait::lock_to_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 93 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::ipcdetail::lock_to_wait::lock_to_wait(Lock & l)
```

Границы Ctags · строки 93–95

```
95 Пустое тело функции.
```

<a id="sym-1671830"></a>

## boost::interprocess::ipcdetail::lock_to_wait::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 96 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::ipcdetail::lock_to_wait::lock()
```

Передаёт управление l_.wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает l_.wait()
```

<a id="sym-1671831"></a>

## boost::interprocess::ipcdetail::lock_to_wait::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 98 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::ipcdetail::lock_to_wait::try_lock()
```

Возвращает результат l_.try_wait без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает l_.try_wait()
```

<a id="sym-1671832"></a>

## boost::interprocess::ipcdetail::lock_to_wait::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/detail/locks.hpp, строка 101 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::ipcdetail::lock_to_wait::timed_lock(const TimePoint & abs_time)
```

Возвращает результат l_.timed_wait с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–102

```
102 Возвращает l_.timed_wait(abs_time)
```

<a id="sym-1671833"></a>

## boost::interprocess::file_lock::file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 54 · function

```
boost::interprocess::file_lock::file_lock()
```

Границы Ctags · строки 54–56

```
56 Пустое тело функции.
```

<a id="sym-1671834"></a>

## boost::interprocess::file_lock::file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 60 · prototype

```
boost::interprocess::file_lock::file_lock(const char * name)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671855)

Комментарий исходника

```
!Opens a file lock. Throws interprocess_exception if the file does not
!exist or there are no operating system resources.
```

<a id="sym-1671835"></a>

## boost::interprocess::file_lock::file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 68 · prototype

```
boost::interprocess::file_lock::file_lock(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671856)

Комментарий исходника

```
!Opens a file lock. Throws interprocess_exception if the file does not
!exist or there are no operating system resources.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1671836"></a>

## boost::interprocess::file_lock::file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 74 · function

```
boost::interprocess::file_lock::file_lock(BOOST_RV_REF (file_lock)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 74–76

```
76 Вызывает this->swap(moved)
```

<a id="sym-1671837"></a>

## boost::interprocess::file_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 81 · function

```
file_lock & boost::interprocess::file_lock::operator =(BOOST_RV_REF (file_lock)moved)
```

Границы Ctags · строки 81–86

```
83 Объявляет — file_lock tmp(boost::move(moved));
84 Вызывает this->swap(tmp)
85 Возвращает *this
```

<a id="sym-1671838"></a>

## boost::interprocess::file_lock::~file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 89 · prototype

```
boost::interprocess::file_lock::~file_lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671857)

Комментарий исходника

```
!Closes a file lock. Does not throw.
```

<a id="sym-1671839"></a>

## boost::interprocess::file_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 93 · function

```
void boost::interprocess::file_lock::swap(file_lock & other)
```

AST · строки 93–98

```
95 Объявляет — file_handle_t tmp = m_file_hnd;
96 Записывает в m_file_hnd значение other.m_file_hnd
97 Записывает в other.m_file_hnd значение tmp
```

<a id="sym-1671840"></a>

## boost::interprocess::file_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 112 · prototype

```
void boost::interprocess::file_lock::lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671858)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain exclusive ownership of the mutex,
!   and if another thread has exclusive, or sharable ownership of
!   the mutex, it waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671841"></a>

## boost::interprocess::file_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 126 · prototype

```
bool boost::interprocess::file_lock::try_lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671859)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   without waiting. If no other thread has exclusive, or sharable
!   ownership of the mutex this succeeds.
!Returns: If it can acquire exclusive ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671842"></a>

## boost::interprocess::file_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 140 · prototype

```
bool boost::interprocess::file_lock::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671860)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   waiting if necessary until no other thread has exclusive, or sharable
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671843"></a>

## boost::interprocess::file_lock::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 144 · function

```
bool boost::interprocess::file_lock::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–145

```
145 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1671844"></a>

## boost::interprocess::file_lock::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 149 · function

```
bool boost::interprocess::file_lock::try_lock_for(const Duration & dur)
```

AST · строки 149–150

```
150 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671845"></a>

## boost::interprocess::file_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 155 · prototype

```
void boost::interprocess::file_lock::unlock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671861)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The calling thread releases the exclusive ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1671846"></a>

## boost::interprocess::file_lock::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 169 · prototype

```
void boost::interprocess::file_lock::lock_sharable()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671862)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain sharable ownership of the mutex,
!   and if another thread has exclusive ownership of the mutex, waits until
!   it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that owns a mutex object calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671847"></a>

## boost::interprocess::file_lock::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 173 · function

```
void boost::interprocess::file_lock::lock_shared()
```

Передаёт управление this->lock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–174

```
174 Вызывает this->lock_sharable()
```

<a id="sym-1671848"></a>

## boost::interprocess::file_lock::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 182 · prototype

```
bool boost::interprocess::file_lock::try_lock_sharable()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671863)

Комментарий исходника

```
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   without waiting. If no other thread has exclusive ownership of the
!   mutex this succeeds.
!Returns: If it can acquire sharable ownership immediately returns true. If it
!   has to wait, returns false.
!Throws: interprocess_exception on error.
```

<a id="sym-1671849"></a>

## boost::interprocess::file_lock::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 186 · function

```
bool boost::interprocess::file_lock::try_lock_shared()
```

Возвращает результат this->try_lock_sharable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–187

```
187 Возвращает this->try_lock_sharable()
```

<a id="sym-1671850"></a>

## boost::interprocess::file_lock::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 195 · prototype

```
bool boost::interprocess::file_lock::timed_lock_sharable(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671864)

Комментарий исходника

```
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   waiting if necessary until no other thread has exclusive ownership of
!   the mutex or abs_time is reached.
!Returns: If acquires sharable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
```

<a id="sym-1671851"></a>

## boost::interprocess::file_lock::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 199 · function

```
bool boost::interprocess::file_lock::try_lock_shared_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock_sharable с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–200

```
200 Возвращает this->timed_lock_sharable(abs_time)
```

<a id="sym-1671852"></a>

## boost::interprocess::file_lock::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 204 · function

```
bool boost::interprocess::file_lock::try_lock_shared_for(const Duration & dur)
```

AST · строки 204–205

```
205 Возвращает this->timed_lock_sharable(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671853"></a>

## boost::interprocess::file_lock::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 210 · prototype

```
void boost::interprocess::file_lock::unlock_sharable()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671865)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The calling thread releases the sharable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1671854"></a>

## boost::interprocess::file_lock::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 214 · function

```
void boost::interprocess::file_lock::unlock_shared()
```

Передаёт управление this->unlock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–215

```
215 Вызывает this->unlock_sharable()
```

<a id="sym-1671855"></a>

## boost::interprocess::file_lock::file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 224 · function

```
boost::interprocess::file_lock::file_lock(const char * name)
```

AST · строки 224–232

```
226 Записывает в m_file_hnd значение ipcdetail::open_existing_file(name, read_write)
228 Если (m_file_hnd == ipcdetail::invalid_file())
229   Объявляет — error_info err(system_error_code());
230   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671856"></a>

## boost::interprocess::file_lock::file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 236 · function

```
boost::interprocess::file_lock::file_lock(const wchar_t * name)
```

AST · строки 236–244

```
238 Записывает в m_file_hnd значение ipcdetail::open_existing_file(name, read_write)
240 Если (m_file_hnd == ipcdetail::invalid_file())
241   Объявляет — error_info err(system_error_code());
242   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671857"></a>

## boost::interprocess::file_lock::~file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 248 · function

```
boost::interprocess::file_lock::~file_lock()
```

AST · строки 248–254

```
250 Если (m_file_hnd != ipcdetail::invalid_file())
251   Вызывает ipcdetail::close_file(m_file_hnd)
252   Записывает в m_file_hnd значение ipcdetail::invalid_file()
```

<a id="sym-1671858"></a>

## boost::interprocess::file_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 256 · function

```
void boost::interprocess::file_lock::lock()
```

AST · строки 256–262

```
258 Если (!ipcdetail::acquire_file_lock(m_file_hnd))
259   Объявляет — error_info err(system_error_code());
260   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671859"></a>

## boost::interprocess::file_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 264 · function

```
bool boost::interprocess::file_lock::try_lock()
```

AST · строки 264–272

```
266 Объявляет — bool result;
267 Если (!ipcdetail::try_acquire_file_lock(m_file_hnd, result))
268   Объявляет — error_info err(system_error_code());
269   Выбрасывает исключение — throw interprocess_exception(err);
271 Возвращает result
```

<a id="sym-1671860"></a>

## boost::interprocess::file_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 275 · function

```
bool boost::interprocess::file_lock::timed_lock(const TimePoint & abs_time)
```

Возвращает результат ipcdetail::try_based_timed_lock с аргументами *this, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–276

```
276 Возвращает ipcdetail::try_based_timed_lock(*this, abs_time)
```

<a id="sym-1671861"></a>

## boost::interprocess::file_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 278 · function

```
void boost::interprocess::file_lock::unlock()
```

AST · строки 278–284

```
280 Если (!ipcdetail::release_file_lock(m_file_hnd))
281   Объявляет — error_info err(system_error_code());
282   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671862"></a>

## boost::interprocess::file_lock::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 286 · function

```
void boost::interprocess::file_lock::lock_sharable()
```

AST · строки 286–292

```
288 Если (!ipcdetail::acquire_file_lock_sharable(m_file_hnd))
289   Объявляет — error_info err(system_error_code());
290   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671863"></a>

## boost::interprocess::file_lock::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 294 · function

```
bool boost::interprocess::file_lock::try_lock_sharable()
```

AST · строки 294–302

```
296 Объявляет — bool result;
297 Если (!ipcdetail::try_acquire_file_lock_sharable(m_file_hnd, result))
298   Объявляет — error_info err(system_error_code());
299   Выбрасывает исключение — throw interprocess_exception(err);
301 Возвращает result
```

<a id="sym-1671864"></a>

## boost::interprocess::file_lock::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 305 · function

```
bool boost::interprocess::file_lock::timed_lock_sharable(const TimePoint & abs_time)
```

AST · строки 305–309

```
307 Объявляет — ipcdetail::lock_to_sharable<file_lock> lsh(*this);
308 Возвращает ipcdetail::try_based_timed_lock(lsh, abs_time)
```

<a id="sym-1671865"></a>

## boost::interprocess::file_lock::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/file_lock.hpp, строка 311 · function

```
void boost::interprocess::file_lock::unlock_sharable()
```

AST · строки 311–317

```
313 Если (!ipcdetail::release_file_lock_sharable(m_file_hnd))
314   Объявляет — error_info err(system_error_code());
315   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1671866"></a>

## boost::interprocess::interprocess_condition::interprocess_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 68 · prototype

```
boost::interprocess::interprocess_condition::interprocess_condition(const interprocess_condition &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671867"></a>

## boost::interprocess::interprocess_condition::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 69 · prototype

```
interprocess_condition & boost::interprocess::interprocess_condition::operator =(const interprocess_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671868"></a>

## boost::interprocess::interprocess_condition::interprocess_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 75 · function

```
boost::interprocess::interprocess_condition::interprocess_condition()
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-1671869"></a>

## boost::interprocess::interprocess_condition::~interprocess_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 80 · function

```
boost::interprocess::interprocess_condition::~interprocess_condition()
```

AST · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-1671870"></a>

## boost::interprocess::interprocess_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 85 · function

```
void boost::interprocess::interprocess_condition::notify_one()
```

Передаёт управление m_condition.notify_one без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–86

```
86 Вызывает m_condition.notify_one()
```

<a id="sym-1671871"></a>

## boost::interprocess::interprocess_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 90 · function

```
void boost::interprocess::interprocess_condition::notify_all()
```

Передаёт управление m_condition.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–91

```
91 Вызывает m_condition.notify_all()
```

<a id="sym-1671872"></a>

## boost::interprocess::interprocess_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 97 · function

```
void boost::interprocess::interprocess_condition::wait(L & lock)
```

AST · строки 97–101

```
99 Объявляет — ipcdetail::internal_mutex_lock<L> internal_lock(lock);
100 Вызывает m_condition.wait(internal_lock)
```

<a id="sym-1671873"></a>

## boost::interprocess::interprocess_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 106 · function

```
void boost::interprocess::interprocess_condition::wait(L & lock,Pr pred)
```

AST · строки 106–110

```
108 Объявляет — ipcdetail::internal_mutex_lock<L> internal_lock(lock);
109 Вызывает m_condition.wait(internal_lock, pred)
```

<a id="sym-1671874"></a>

## boost::interprocess::interprocess_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 118 · function

```
bool boost::interprocess::interprocess_condition::timed_wait(L & lock,const TimePoint & abs_time)
```

AST · строки 118–122

```
120 Объявляет — ipcdetail::internal_mutex_lock<L> internal_lock(lock);
121 Возвращает m_condition.timed_wait(internal_lock, abs_time)
```

<a id="sym-1671875"></a>

## boost::interprocess::interprocess_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 128 · function

```
bool boost::interprocess::interprocess_condition::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

AST · строки 128–132

```
130 Объявляет — ipcdetail::internal_mutex_lock<L> internal_lock(lock);
131 Возвращает m_condition.timed_wait(internal_lock, abs_time, pred)
```

<a id="sym-1671876"></a>

## boost::interprocess::interprocess_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 137 · function

```
cv_status boost::interprocess::interprocess_condition::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 137–138

```
138 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1671877"></a>

## boost::interprocess::interprocess_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 143 · function

```
bool boost::interprocess::interprocess_condition::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–144

```
144 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1671878"></a>

## boost::interprocess::interprocess_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 149 · function

```
cv_status boost::interprocess::interprocess_condition::wait_for(L & lock,const Duration & dur)
```

AST · строки 149–150

```
150 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671879"></a>

## boost::interprocess::interprocess_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition.hpp, строка 155 · function

```
bool boost::interprocess::interprocess_condition::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 155–156

```
156 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur), pred)
```

<a id="sym-1671880"></a>

## boost::interprocess::interprocess_condition_any::interprocess_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 57 · prototype

```
boost::interprocess::interprocess_condition_any::interprocess_condition_any(const interprocess_condition_any &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671881"></a>

## boost::interprocess::interprocess_condition_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 58 · prototype

```
interprocess_condition_any & boost::interprocess::interprocess_condition_any::operator =(const interprocess_condition_any &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671882"></a>

## boost::interprocess::interprocess_condition_any::members::get_condvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 66 · function

```
condvar_type & boost::interprocess::interprocess_condition_any::members::get_condvar()
```

Границы Ctags · строки 66–66

```
66 Возвращает m_cond
```

<a id="sym-1671883"></a>

## boost::interprocess::interprocess_condition_any::members::get_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 67 · function

```
mutex_type & boost::interprocess::interprocess_condition_any::members::get_mutex()
```

Границы Ctags · строки 67–67

```
67 Возвращает m_mut
```

<a id="sym-1671884"></a>

## boost::interprocess::interprocess_condition_any::interprocess_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 79 · function

```
boost::interprocess::interprocess_condition_any::interprocess_condition_any()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1671885"></a>

## boost::interprocess::interprocess_condition_any::~interprocess_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 83 · function

```
boost::interprocess::interprocess_condition_any::~interprocess_condition_any()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1671886"></a>

## boost::interprocess::interprocess_condition_any::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 87 · function

```
void boost::interprocess::interprocess_condition_any::notify_one()
```

Передаёт управление m_cond.notify_one без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–88

```
88 Вызывает m_cond.notify_one()
```

<a id="sym-1671887"></a>

## boost::interprocess::interprocess_condition_any::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 92 · function

```
void boost::interprocess::interprocess_condition_any::notify_all()
```

Передаёт управление m_cond.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–93

```
93 Вызывает m_cond.notify_all()
```

<a id="sym-1671888"></a>

## boost::interprocess::interprocess_condition_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 99 · function

```
void boost::interprocess::interprocess_condition_any::wait(L & lock)
```

Передаёт управление m_cond.wait с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 99–100

```
100 Вызывает m_cond.wait(lock)
```

<a id="sym-1671889"></a>

## boost::interprocess::interprocess_condition_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 105 · function

```
void boost::interprocess::interprocess_condition_any::wait(L & lock,Pr pred)
```

Передаёт управление m_cond.wait с аргументами lock, pred. Сам вызов записан как отдельная инструкция.

AST · строки 105–106

```
106 Вызывает m_cond.wait(lock, pred)
```

<a id="sym-1671890"></a>

## boost::interprocess::interprocess_condition_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 114 · function

```
bool boost::interprocess::interprocess_condition_any::timed_wait(L & lock,const TimePoint & abs_time)
```

Возвращает результат m_cond.timed_wait с аргументами lock, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–115

```
115 Возвращает m_cond.timed_wait(lock, abs_time)
```

<a id="sym-1671891"></a>

## boost::interprocess::interprocess_condition_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 121 · function

```
bool boost::interprocess::interprocess_condition_any::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат m_cond.timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–122

```
122 Возвращает m_cond.timed_wait(lock, abs_time, pred)
```

<a id="sym-1671892"></a>

## boost::interprocess::interprocess_condition_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 127 · function

```
cv_status boost::interprocess::interprocess_condition_any::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 127–128

```
128 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1671893"></a>

## boost::interprocess::interprocess_condition_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 133 · function

```
bool boost::interprocess::interprocess_condition_any::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–134

```
134 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1671894"></a>

## boost::interprocess::interprocess_condition_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 139 · function

```
cv_status boost::interprocess::interprocess_condition_any::wait_for(L & lock,const Duration & dur)
```

AST · строки 139–140

```
140 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671895"></a>

## boost::interprocess::interprocess_condition_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_condition_any.hpp, строка 145 · function

```
bool boost::interprocess::interprocess_condition_any::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 145–146

```
146 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur), pred)
```

<a id="sym-1671896"></a>

## boost::interprocess::interprocess_mutex::interprocess_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 73 · prototype

```
boost::interprocess::interprocess_mutex::interprocess_mutex(const interprocess_mutex &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671897"></a>

## boost::interprocess::interprocess_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 74 · prototype

```
interprocess_mutex & boost::interprocess::interprocess_mutex::operator =(const interprocess_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671898"></a>

## boost::interprocess::interprocess_mutex::interprocess_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 95 · prototype

```
boost::interprocess::interprocess_mutex::interprocess_mutex()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671908)

Комментарий исходника

```
!Constructor.
!Throws interprocess_exception on error.
```

<a id="sym-1671899"></a>

## boost::interprocess::interprocess_mutex::~interprocess_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 99 · prototype

```
boost::interprocess::interprocess_mutex::~interprocess_mutex()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671909)

Комментарий исходника

```
!Destructor. If any process uses the mutex after the destructor is called
!the result is undefined. Does not throw.
```

<a id="sym-1671900"></a>

## boost::interprocess::interprocess_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 112 · prototype

```
void boost::interprocess::interprocess_mutex::lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671910)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain ownership of the mutex, and
!   if another thread has ownership of the mutex, it waits until it can
!   obtain the ownership. If a thread takes ownership of the mutex the
!   mutex must be unlocked by the same mutex.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671901"></a>

## boost::interprocess::interprocess_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 125 · prototype

```
bool boost::interprocess::interprocess_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671911)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain ownership of the mutex, and
!   if another thread has ownership of the mutex returns immediately.
!Returns: If the thread acquires ownership of the mutex, returns true, if
!   the another thread has ownership of the mutex, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671902"></a>

## boost::interprocess::interprocess_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 141 · prototype

```
bool boost::interprocess::interprocess_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671912)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread will try to obtain exclusive ownership of the
!   mutex if it can do so in until the specified time is reached. If the
!   mutex supports recursive locking, the mutex must be unlocked the same
!   number of times it is locked.
!Returns: If the thread acquires ownership of the mutex, returns true, if
!   the timeout expires returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671903"></a>

## boost::interprocess::interprocess_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 145 · function

```
bool boost::interprocess::interprocess_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–146

```
146 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1671904"></a>

## boost::interprocess::interprocess_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 150 · function

```
bool boost::interprocess::interprocess_mutex::try_lock_for(const Duration & dur)
```

AST · строки 150–151

```
151 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671905"></a>

## boost::interprocess::interprocess_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 155 · prototype

```
void boost::interprocess::interprocess_mutex::unlock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671913)

Комментарий исходника

```
!Effects: The calling thread releases the exclusive ownership of the mutex.
!Throws: interprocess_exception on error.
```

<a id="sym-1671906"></a>

## boost::interprocess::interprocess_mutex::internal_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 158 · function

```
internal_mutex_type & boost::interprocess::interprocess_mutex::internal_mutex()
```

Границы Ctags · строки 158–159

```
159 Возвращает m_mutex
```

<a id="sym-1671907"></a>

## boost::interprocess::interprocess_mutex::internal_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 161 · function

```
const internal_mutex_type & boost::interprocess::interprocess_mutex::internal_mutex() const
```

Границы Ctags · строки 161–162

```
162 Возвращает m_mutex
```

<a id="sym-1671908"></a>

## boost::interprocess::interprocess_mutex::interprocess_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 176 · function

```
boost::interprocess::interprocess_mutex::interprocess_mutex()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1671909"></a>

## boost::interprocess::interprocess_mutex::~interprocess_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 178 · function

```
boost::interprocess::interprocess_mutex::~interprocess_mutex()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1671910"></a>

## boost::interprocess::interprocess_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 180 · function

```
void boost::interprocess::interprocess_mutex::lock()
```

Передаёт управление ipcdetail::timeout_when_locking_aware_lock с аргументами m_mutex. Сам вызов записан как отдельная инструкция.

AST · строки 180–181

```
181 Вызывает ipcdetail::timeout_when_locking_aware_lock(m_mutex)
```

<a id="sym-1671911"></a>

## boost::interprocess::interprocess_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 183 · function

```
bool boost::interprocess::interprocess_mutex::try_lock()
```

Возвращает результат m_mutex.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–184

```
184 Возвращает m_mutex.try_lock()
```

<a id="sym-1671912"></a>

## boost::interprocess::interprocess_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 187 · function

```
bool boost::interprocess::interprocess_mutex::timed_lock(const TimePoint & abs_time)
```

Возвращает результат m_mutex.timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–188

```
188 Возвращает m_mutex.timed_lock(abs_time)
```

<a id="sym-1671913"></a>

## boost::interprocess::interprocess_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_mutex.hpp, строка 190 · function

```
void boost::interprocess::interprocess_mutex::unlock()
```

Передаёт управление m_mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–191

```
191 Вызывает m_mutex.unlock()
```

<a id="sym-1671914"></a>

## boost::interprocess::interprocess_recursive_mutex::interprocess_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 84 · prototype

```
boost::interprocess::interprocess_recursive_mutex::interprocess_recursive_mutex(const interprocess_recursive_mutex &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671915"></a>

## boost::interprocess::interprocess_recursive_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 85 · prototype

```
interprocess_recursive_mutex & boost::interprocess::interprocess_recursive_mutex::operator =(const interprocess_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671916"></a>

## boost::interprocess::interprocess_recursive_mutex::interprocess_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 90 · prototype

```
boost::interprocess::interprocess_recursive_mutex::interprocess_recursive_mutex()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671924)

Комментарий исходника

```
!Constructor.
!Throws interprocess_exception on error.
```

<a id="sym-1671917"></a>

## boost::interprocess::interprocess_recursive_mutex::~interprocess_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 94 · prototype

```
boost::interprocess::interprocess_recursive_mutex::~interprocess_recursive_mutex()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671925)

Комментарий исходника

```
!Destructor. If any process uses the mutex after the destructor is called
!the result is undefined. Does not throw.
```

<a id="sym-1671918"></a>

## boost::interprocess::interprocess_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 105 · prototype

```
void boost::interprocess::interprocess_recursive_mutex::lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671926)

Комментарий исходника

```
!Effects: The calling thread tries to obtain ownership of the mutex, and
!   if another thread has ownership of the mutex, it waits until it can
!   obtain the ownership. If a thread takes ownership of the mutex the
!   mutex must be unlocked by the same mutex. The mutex must be unlocked
!   the same number of times it is locked.
!Throws: interprocess_exception on error.
!
!Note: A program shall not deadlock if the thread that has ownership calls
!   this function.
```

<a id="sym-1671919"></a>

## boost::interprocess::interprocess_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 114 · prototype

```
bool boost::interprocess::interprocess_recursive_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671927)

Комментарий исходника

```
!Tries to lock the interprocess_mutex, returns false when interprocess_mutex
!is already locked, returns true when success. The mutex must be unlocked
!the same number of times it is locked.
!Throws: interprocess_exception if a severe error is found
!
!Note: A program shall not deadlock if the thread that has ownership calls
!   this function.
```

<a id="sym-1671920"></a>

## boost::interprocess::interprocess_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 124 · prototype

```
bool boost::interprocess::interprocess_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671928)

Комментарий исходника

```
!Tries to lock the interprocess_mutex, if interprocess_mutex can't be locked before
!abs_time time, returns false. The mutex must be unlocked
!   the same number of times it is locked.
!Throws: interprocess_exception if a severe error is found
!
!Note: A program shall not deadlock if the thread that has ownership calls
!   this function.
```

<a id="sym-1671921"></a>

## boost::interprocess::interprocess_recursive_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 128 · function

```
bool boost::interprocess::interprocess_recursive_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–129

```
129 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1671922"></a>

## boost::interprocess::interprocess_recursive_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 133 · function

```
bool boost::interprocess::interprocess_recursive_mutex::try_lock_for(const Duration & dur)
```

AST · строки 133–134

```
134 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671923"></a>

## boost::interprocess::interprocess_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 140 · prototype

```
void boost::interprocess::interprocess_recursive_mutex::unlock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671929)

Комментарий исходника

```
!Effects: The calling thread releases the exclusive ownership of the mutex.
!   If the mutex supports recursive locking, the mutex must be unlocked the
!   same number of times it is locked.
!Throws: interprocess_exception on error.
```

<a id="sym-1671924"></a>

## boost::interprocess::interprocess_recursive_mutex::interprocess_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 162 · function

```
boost::interprocess::interprocess_recursive_mutex::interprocess_recursive_mutex()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1671925"></a>

## boost::interprocess::interprocess_recursive_mutex::~interprocess_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 164 · function

```
boost::interprocess::interprocess_recursive_mutex::~interprocess_recursive_mutex()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1671926"></a>

## boost::interprocess::interprocess_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 166 · function

```
void boost::interprocess::interprocess_recursive_mutex::lock()
```

Передаёт управление ipcdetail::timeout_when_locking_aware_lock с аргументами mutex. Сам вызов записан как отдельная инструкция.

AST · строки 166–167

```
167 Вызывает ipcdetail::timeout_when_locking_aware_lock(mutex)
```

<a id="sym-1671927"></a>

## boost::interprocess::interprocess_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 169 · function

```
bool boost::interprocess::interprocess_recursive_mutex::try_lock()
```

Возвращает результат mutex.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–170

```
170 Возвращает mutex.try_lock()
```

<a id="sym-1671928"></a>

## boost::interprocess::interprocess_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 173 · function

```
bool boost::interprocess::interprocess_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

Возвращает результат mutex.timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–174

```
174 Возвращает mutex.timed_lock(abs_time)
```

<a id="sym-1671929"></a>

## boost::interprocess::interprocess_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_recursive_mutex.hpp, строка 176 · function

```
void boost::interprocess::interprocess_recursive_mutex::unlock()
```

Передаёт управление mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–177

```
177 Вызывает mutex.unlock()
```

<a id="sym-1671930"></a>

## boost::interprocess::interprocess_semaphore::interprocess_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 60 · prototype

```
boost::interprocess::interprocess_semaphore::interprocess_semaphore(const interprocess_semaphore &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671931"></a>

## boost::interprocess::interprocess_semaphore::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 61 · prototype

```
interprocess_semaphore & boost::interprocess::interprocess_semaphore::operator =(const interprocess_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671932"></a>

## boost::interprocess::interprocess_semaphore::interprocess_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 66 · prototype

```
boost::interprocess::interprocess_semaphore::interprocess_semaphore(unsigned int initialCount)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671938)

Комментарий исходника

```


(C) Copyright Ion Gaztanaga 2005-2012. Distributed under the Boost
Software License, Version 1.0. (See accompanying file
LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)

See http://www.boost.org/libs/interprocess for documentation.



#ifndef BOOST_INTERPROCESS_SEMAPHORE_HPP
#define BOOST_INTERPROCESS_SEMAPHORE_HPP

#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)

#ifndef BOOST_CONFIG_HPP
#  include <boost/config.hpp>
#endif
#
#if defined(BOOST_HAS_PRAGMA_ONCE)
#  pragma once
#endif

#include <boost/interprocess/detail/config_begin.hpp>
#include <boost/interprocess/detail/workaround.hpp>

#include <boost/interprocess/creation_tags.hpp>
#include <boost/interprocess/exceptions.hpp>
#include <boost/interprocess/sync/detail/locks.hpp>
#include <boost/interprocess/sync/detail/common_algorithms.hpp>

#if   !defined(BOOST_INTERPROCESS_FORCE_GENERIC_EMULATION) && \
defined(BOOST_INTERPROCESS_POSIX_PROCESS_SHARED)    && \
defined(BOOST_INTERPROCESS_POSIX_UNNAMED_SEMAPHORES)
#include <boost/interprocess/sync/posix/semaphore.hpp>
#define BOOST_INTERPROCESS_SEMAPHORE_USE_POSIX
#elif !defined(BOOST_INTERPROCESS_FORCE_GENERIC_EMULATION) && defined (BOOST_INTERPROCESS_WINDOWS)
Experimental...
#include <boost/interprocess/sync/windows/semaphore.hpp>
#define BOOST_INTERPROCESS_SEMAPHORE_USE_WINAPI
#else
spin_semaphore is used
#include <boost/interprocess/sync/spin/semaphore.hpp>
#endif

#endif   //#ifndef BOOST_INTERPROCESS_DOXYGEN_INVOKED

!\file
!Describes a interprocess_semaphore class for inter-process synchronization

namespace boost {
namespace interprocess {

!Wraps a interprocess_semaphore that can be placed in shared memory and can be
!shared between processes. Allows timed lock tries
class interprocess_semaphore
{
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
Non-copyable
interprocess_semaphore(const interprocess_semaphore &);
interprocess_semaphore &operator=(const interprocess_semaphore &);
#endif   //#ifndef BOOST_INTERPROCESS_DOXYGEN_INVOKED
public:
!Creates a interprocess_semaphore with the given initial count.
!interprocess_exception if there is an error.*/
```

<a id="sym-1671933"></a>

## boost::interprocess::interprocess_semaphore::~interprocess_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 70 · prototype

```
boost::interprocess::interprocess_semaphore::~interprocess_semaphore()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671939)

Комментарий исходника

```
!Destroys the interprocess_semaphore.
!Does not throw
```

<a id="sym-1671934"></a>

## boost::interprocess::interprocess_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 75 · prototype

```
void boost::interprocess::interprocess_semaphore::post()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671943)

Комментарий исходника

```
!Increments the interprocess_semaphore count. If there are processes/threads blocked waiting
!for the interprocess_semaphore, then one of these processes will return successfully from
!its wait function. If there is an error an interprocess_exception exception is thrown.
```

<a id="sym-1671935"></a>

## boost::interprocess::interprocess_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 80 · prototype

```
void boost::interprocess::interprocess_semaphore::wait()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671940)

Комментарий исходника

```
!Decrements the interprocess_semaphore. If the interprocess_semaphore value is not greater than zero,
!then the calling process/thread blocks until it can decrement the counter.
!If there is an error an interprocess_exception exception is thrown.
```

<a id="sym-1671936"></a>

## boost::interprocess::interprocess_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 85 · prototype

```
bool boost::interprocess::interprocess_semaphore::try_wait()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671941)

Комментарий исходника

```
!Decrements the interprocess_semaphore if the interprocess_semaphore's value is greater than zero
!and returns true. If the value is not greater than zero returns false.
!If there is an error an interprocess_exception exception is thrown.
```

<a id="sym-1671937"></a>

## boost::interprocess::interprocess_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 93 · prototype

```
bool boost::interprocess::interprocess_semaphore::timed_wait(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671942)

Комментарий исходника

```
!Decrements the interprocess_semaphore if the interprocess_semaphore's value is greater
!than zero and returns true. Otherwise, waits for the interprocess_semaphore
!to the posted or the timeout expires. If the timeout expires, the
!function returns false. If the interprocess_semaphore is posted the function
!returns true. If there is an error throws sem_exception
```

<a id="sym-1671938"></a>

## boost::interprocess::interprocess_semaphore::interprocess_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 116 · function

```
boost::interprocess::interprocess_semaphore::interprocess_semaphore(unsigned int initialCount)
```

AST · строки 116–118

```
117 Инициализирует — : m_sem(initialCount)
118 Пустое тело функции.
```

<a id="sym-1671939"></a>

## boost::interprocess::interprocess_semaphore::~interprocess_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 120 · function

```
boost::interprocess::interprocess_semaphore::~interprocess_semaphore()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1671940"></a>

## boost::interprocess::interprocess_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 122 · function

```
void boost::interprocess::interprocess_semaphore::wait()
```

AST · строки 122–126

```
124 Объявляет — ipcdetail::lock_to_wait<internal_sem_t> ltw(m_sem);
125 Вызывает timeout_when_locking_aware_lock(ltw)
```

<a id="sym-1671941"></a>

## boost::interprocess::interprocess_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 128 · function

```
bool boost::interprocess::interprocess_semaphore::try_wait()
```

Возвращает результат m_sem.try_wait без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–129

```
129 Возвращает m_sem.try_wait()
```

<a id="sym-1671942"></a>

## boost::interprocess::interprocess_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 132 · function

```
bool boost::interprocess::interprocess_semaphore::timed_wait(const TimePoint & abs_time)
```

Возвращает результат m_sem.timed_wait с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–133

```
133 Возвращает m_sem.timed_wait(abs_time)
```

<a id="sym-1671943"></a>

## boost::interprocess::interprocess_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_semaphore.hpp, строка 135 · function

```
void boost::interprocess::interprocess_semaphore::post()
```

Передаёт управление m_sem.post без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–136

```
136 Вызывает m_sem.post()
```

<a id="sym-1671944"></a>

## boost::interprocess::interprocess_sharable_mutex::interprocess_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 46 · prototype

```
boost::interprocess::interprocess_sharable_mutex::interprocess_sharable_mutex(const interprocess_sharable_mutex &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671945"></a>

## boost::interprocess::interprocess_sharable_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 47 · prototype

```
interprocess_sharable_mutex & boost::interprocess::interprocess_sharable_mutex::operator =(const interprocess_sharable_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671946"></a>

## boost::interprocess::interprocess_sharable_mutex::interprocess_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 54 · prototype

```
boost::interprocess::interprocess_sharable_mutex::interprocess_sharable_mutex()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671966)

Комментарий исходника

```
!Constructs the sharable lock.
!Throws interprocess_exception on error.
```

<a id="sym-1671947"></a>

## boost::interprocess::interprocess_sharable_mutex::~interprocess_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 58 · prototype

```
boost::interprocess::interprocess_sharable_mutex::~interprocess_sharable_mutex()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671967)

Комментарий исходника

```
!Destroys the sharable lock.
!Does not throw.
```

<a id="sym-1671948"></a>

## boost::interprocess::interprocess_sharable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 72 · prototype

```
void boost::interprocess::interprocess_sharable_mutex::lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671968)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain exclusive ownership of the mutex,
!   and if another thread has exclusive or sharable ownership of
!   the mutex, it waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671949"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 86 · prototype

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671969)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   without waiting. If no other thread has exclusive or sharable
!   ownership of the mutex this succeeds.
!Returns: If it can acquire exclusive ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671950"></a>

## boost::interprocess::interprocess_sharable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 100 · prototype

```
bool boost::interprocess::interprocess_sharable_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671970)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   waiting if necessary until no other thread has exclusive or sharable
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671951"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 104 · function

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–105

```
105 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1671952"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 109 · function

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock_for(const Duration & dur)
```

AST · строки 109–110

```
110 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671953"></a>

## boost::interprocess::interprocess_sharable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 115 · prototype

```
void boost::interprocess::interprocess_sharable_mutex::unlock()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671971)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The calling thread releases the exclusive ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1671954"></a>

## boost::interprocess::interprocess_sharable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 129 · prototype

```
void boost::interprocess::interprocess_sharable_mutex::lock_sharable()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671972)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain sharable ownership of the mutex,
!   and if another thread has exclusive ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671955"></a>

## boost::interprocess::interprocess_sharable_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 133 · function

```
void boost::interprocess::interprocess_sharable_mutex::lock_shared()
```

Передаёт управление this->lock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–134

```
134 Вызывает this->lock_sharable()
```

<a id="sym-1671956"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 148 · prototype

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock_sharable()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671973)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   without waiting. If no other thread has exclusive ownership
!   of the mutex this succeeds.
!Returns: If it can acquire sharable ownership immediately returns true. If it
!   has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671957"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 152 · function

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock_shared()
```

Возвращает результат this->try_lock_sharable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–153

```
153 Возвращает this->try_lock_sharable()
```

<a id="sym-1671958"></a>

## boost::interprocess::interprocess_sharable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 167 · prototype

```
bool boost::interprocess::interprocess_sharable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671974)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   waiting if necessary until no other thread has exclusive
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires sharable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671959"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 171 · function

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock_shared_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock_sharable с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–172

```
172 Возвращает this->timed_lock_sharable(abs_time)
```

<a id="sym-1671960"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 176 · function

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock_shared_for(const Duration & dur)
```

AST · строки 176–177

```
177 Возвращает this->timed_lock_sharable(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671961"></a>

## boost::interprocess::interprocess_sharable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 182 · prototype

```
void boost::interprocess::interprocess_sharable_mutex::unlock_sharable()
```

[Разбор связанной реализации](symbols-1672.md#sym-1671975)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The calling thread releases the sharable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1671962"></a>

## boost::interprocess::interprocess_sharable_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 186 · function

```
void boost::interprocess::interprocess_sharable_mutex::unlock_shared()
```

Передаёт управление this->unlock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–187

```
187 Вызывает this->unlock_sharable()
```

<a id="sym-1671963"></a>

## boost::interprocess::interprocess_sharable_mutex::exclusive_rollback::exclusive_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 209 · function

```
boost::interprocess::interprocess_sharable_mutex::exclusive_rollback::exclusive_rollback(control_word_t & ctrl,interprocess_condition & first_gate)
```

AST · строки 209–212

```
211 Инициализирует — : mp_ctrl(&ctrl), m_first_gate(first_gate)
212 Пустое тело функции.
```

<a id="sym-1671964"></a>

## boost::interprocess::interprocess_sharable_mutex::exclusive_rollback::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 214 · function

```
void boost::interprocess::interprocess_sharable_mutex::exclusive_rollback::release()
```

Выполняет присваивание mp_ctrl из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–215

```
215 Записывает в mp_ctrl значение 0
```

<a id="sym-1671965"></a>

## boost::interprocess::interprocess_sharable_mutex::exclusive_rollback::~exclusive_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 217 · function

```
boost::interprocess::interprocess_sharable_mutex::exclusive_rollback::~exclusive_rollback()
```

AST · строки 217–223

```
219 Если (mp_ctrl)
220   Записывает в mp_ctrl->exclusive_in значение 0
221   Вызывает m_first_gate.notify_all()
```

<a id="sym-1671966"></a>

## boost::interprocess::interprocess_sharable_mutex::interprocess_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 243 · function

```
boost::interprocess::interprocess_sharable_mutex::interprocess_sharable_mutex()
```

AST · строки 243–247

```
245 Записывает в this->m_ctrl.exclusive_in значение 0
246 Записывает в this->m_ctrl.num_shared значение 0
```

<a id="sym-1671967"></a>

## boost::interprocess::interprocess_sharable_mutex::~interprocess_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 249 · function

```
boost::interprocess::interprocess_sharable_mutex::~interprocess_sharable_mutex()
```

AST · строки 249–250

```
250 Пустое тело функции.
```

<a id="sym-1671968"></a>

## boost::interprocess::interprocess_sharable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 252 · function

```
void boost::interprocess::interprocess_sharable_mutex::lock()
```

AST · строки 252–273

```
254 Объявляет — scoped_lock_t lck(m_mut);
258 Цикл с условием — while (this->m_ctrl.exclusive_in)
259   Вызывает this->m_first_gate.wait(lck)
263 Записывает в this->m_ctrl.exclusive_in значение 1
266 Объявляет — exclusive_rollback rollback(this->m_ctrl, this->m_first_gate);
269 Цикл с условием — while (this->m_ctrl.num_shared)
270   Вызывает this->m_second_gate.wait(lck)
272 Вызывает rollback.release()
```

<a id="sym-1671969"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 275 · function

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock()
```

AST · строки 275–288

```
277 Объявляет — scoped_lock_t lck(m_mut, try_to_lock);
281 Если (!lck.owns() || this->m_ctrl.exclusive_in || this->m_ctrl.num_shared)
284   Возвращает false
286 Записывает в this->m_ctrl.exclusive_in значение 1
287 Возвращает true
```

<a id="sym-1671970"></a>

## boost::interprocess::interprocess_sharable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 291 · function

```
bool boost::interprocess::interprocess_sharable_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 291–329

```
294 Объявляет — scoped_lock_t lck(m_mut, abs_time);
295 Если (!lck.owns())
295   Возвращает false
299 Цикл с условием — while (this->m_ctrl.exclusive_in)
302   Если (!this->m_first_gate.timed_wait(lck, abs_time))
303     Если (this->m_ctrl.exclusive_in)
304       Возвращает false
306     Выходит из ближайшего цикла или switch — break;
311 Записывает в this->m_ctrl.exclusive_in значение 1
314 Объявляет — exclusive_rollback rollback(this->m_ctrl, this->m_first_gate);
317 Цикл с условием — while (this->m_ctrl.num_shared)
320   Если (!this->m_second_gate.timed_wait(lck, abs_time))
321     Если (this->m_ctrl.num_shared)
322       Возвращает false
324     Выходит из ближайшего цикла или switch — break;
327 Вызывает rollback.release()
328 Возвращает true
```

<a id="sym-1671971"></a>

## boost::interprocess::interprocess_sharable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 331 · function

```
void boost::interprocess::interprocess_sharable_mutex::unlock()
```

AST · строки 331–336

```
333 Объявляет — scoped_lock_t lck(m_mut);
334 Записывает в this->m_ctrl.exclusive_in значение 0
335 Вызывает this->m_first_gate.notify_all()
```

<a id="sym-1671972"></a>

## boost::interprocess::interprocess_sharable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 340 · function

```
void boost::interprocess::interprocess_sharable_mutex::lock_sharable()
```

AST · строки 340–354

```
342 Объявляет — scoped_lock_t lck(m_mut);
347 Цикл с условием — while(this->m_ctrl.exclusive_in || this->m_ctrl.num_shared == constants::max_readers)
349   Вызывает this->m_first_gate.wait(lck)
353 Операция — ++this->m_ctrl.num_shared
```

<a id="sym-1671973"></a>

## boost::interprocess::interprocess_sharable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 356 · function

```
bool boost::interprocess::interprocess_sharable_mutex::try_lock_sharable()
```

AST · строки 356–372

```
358 Объявляет — scoped_lock_t lck(m_mut, try_to_lock);
363 Если (!lck.owns() || this->m_ctrl.exclusive_in || this->m_ctrl.num_shared == constants::max_readers)
366   Возвращает false
370 Операция — ++this->m_ctrl.num_shared
371 Возвращает true
```

<a id="sym-1671974"></a>

## boost::interprocess::interprocess_sharable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 375 · function

```
bool boost::interprocess::interprocess_sharable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

AST · строки 375–400

```
378 Объявляет — scoped_lock_t lck(m_mut, abs_time);
379 Если (!lck.owns())
379   Возвращает false
384 Цикл с условием — while (this->m_ctrl.exclusive_in || this->m_ctrl.num_shared == constants::max_readers)
388   Если (!this->m_first_gate.timed_wait(lck, abs_time))
389     Если (this->m_ctrl.exclusive_in || this->m_ctrl.num_shared == constants::max_readers)
391       Возвращает false
393     Выходит из ближайшего цикла или switch — break;
398 Операция — ++this->m_ctrl.num_shared
399 Возвращает true
```

<a id="sym-1671975"></a>

## boost::interprocess::interprocess_sharable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_sharable_mutex.hpp, строка 402 · function

```
void boost::interprocess::interprocess_sharable_mutex::unlock_sharable()
```

AST · строки 402–415

```
404 Объявляет — scoped_lock_t lck(m_mut);
406 Операция — --this->m_ctrl.num_shared
407 Если (this->m_ctrl.num_shared == 0)
408   Вызывает this->m_second_gate.notify_one()
412 Иначе
412   Если (this->m_ctrl.num_shared == (constants::max_readers-1))
413     Вызывает this->m_first_gate.notify_all()
```

<a id="sym-1671976"></a>

## boost::interprocess::interprocess_upgradable_mutex::interprocess_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 44 · prototype

```
boost::interprocess::interprocess_upgradable_mutex::interprocess_upgradable_mutex(const interprocess_upgradable_mutex &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1671977"></a>

## boost::interprocess::interprocess_upgradable_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 45 · prototype

```
interprocess_upgradable_mutex & boost::interprocess::interprocess_upgradable_mutex::operator =(const interprocess_upgradable_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1671978"></a>

## boost::interprocess::interprocess_upgradable_mutex::interprocess_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 52 · prototype

```
boost::interprocess::interprocess_upgradable_mutex::interprocess_upgradable_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672013)

Комментарий исходника

```
!Constructs the upgradable lock.
!Throws interprocess_exception on error.
```

<a id="sym-1671979"></a>

## boost::interprocess::interprocess_upgradable_mutex::~interprocess_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 56 · prototype

```
boost::interprocess::interprocess_upgradable_mutex::~interprocess_upgradable_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672014)

Комментарий исходника

```
!Destroys the upgradable lock.
!Does not throw.
```

<a id="sym-1671980"></a>

## boost::interprocess::interprocess_upgradable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 70 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672015)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain exclusive ownership of the mutex,
!   and if another thread has exclusive, sharable or upgradable ownership of
!   the mutex, it waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671981"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 84 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672016)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   without waiting. If no other thread has exclusive, sharable or upgradable
!   ownership of the mutex this succeeds.
!Returns: If it can acquire exclusive ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671982"></a>

## boost::interprocess::interprocess_upgradable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 98 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672017)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   waiting if necessary until no other thread has exclusive, sharable or
!   upgradable ownership of the mutex or abs_time is reached.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671983"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 102 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–103

```
103 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1671984"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 107 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_for(const Duration & dur)
```

AST · строки 107–108

```
108 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671985"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 114 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672018)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The calling thread releases the exclusive ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1671986"></a>

## boost::interprocess::interprocess_upgradable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 128 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::lock_sharable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672023)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain sharable ownership of the mutex,
!   and if another thread has exclusive ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671987"></a>

## boost::interprocess::interprocess_upgradable_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 132 · function

```
void boost::interprocess::interprocess_upgradable_mutex::lock_shared()
```

Передаёт управление this->lock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–133

```
133 Вызывает this->lock_sharable()
```

<a id="sym-1671988"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 147 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_sharable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672024)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   without waiting. If no other thread has exclusive ownership
!   of the mutex this succeeds.
!Returns: If it can acquire sharable ownership immediately returns true. If it
!   has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671989"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 151 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_shared()
```

Возвращает результат this->try_lock_sharable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–152

```
152 Возвращает this->try_lock_sharable()
```

<a id="sym-1671990"></a>

## boost::interprocess::interprocess_upgradable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 166 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672025)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   waiting if necessary until no other thread has exclusive
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires sharable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671991"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 170 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_shared_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock_sharable с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–171

```
171 Возвращает this->timed_lock_sharable(abs_time)
```

<a id="sym-1671992"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 175 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_shared_for(const Duration & dur)
```

AST · строки 175–176

```
176 Возвращает this->timed_lock_sharable(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1671993"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 181 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_sharable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672026)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The calling thread releases the sharable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1671994"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 185 · function

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_shared()
```

Передаёт управление this->unlock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–186

```
186 Вызывает this->unlock_sharable()
```

<a id="sym-1671995"></a>

## boost::interprocess::interprocess_upgradable_mutex::lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 200 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::lock_upgradable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672019)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain upgradable ownership of the mutex,
!   and if another thread has exclusive or upgradable ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671996"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 214 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_upgradable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672020)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire upgradable ownership of the mutex
!   without waiting. If no other thread has exclusive or upgradable ownership
!   of the mutex this succeeds.
!Returns: If it can acquire upgradable ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671997"></a>

## boost::interprocess::interprocess_upgradable_mutex::timed_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 228 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::timed_lock_upgradable(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672021)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire upgradable ownership of the mutex
!   waiting if necessary until no other thread has exclusive or upgradable
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires upgradable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1671998"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 233 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672022)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The calling thread releases the upgradable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1671999"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 241 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_and_lock_upgradable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672027)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The thread atomically releases exclusive ownership and acquires
!   upgradable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672000"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 247 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_and_lock_sharable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672028)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The thread atomically releases exclusive ownership and acquires
!   sharable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

