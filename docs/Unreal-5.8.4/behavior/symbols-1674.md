# Записи 1673001–1674000

[По модулям](README.md) · [Предыдущий том](symbols-1673.md) · [Следующий том](symbols-1675.md)

<a id="sym-1673001"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 64 · prototype

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::timed_wait(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673025)

<a id="sym-1673002"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 66 · prototype

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::remove(const char * name)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673026)

<a id="sym-1673003"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 67 · prototype

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673027)

<a id="sym-1673004"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 72 · prototype

```
void boost::interprocess::ipcdetail::winapi_named_semaphore::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673015)

<a id="sym-1673005"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::named_sem_callbacks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 80 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::named_sem_callbacks(winapi_semaphore_wrapper & sem_wrapper,sem_count_t sem_cnt)
```

AST · строки 80–82

```
81 Инициализирует — : m_sem_wrapper(sem_wrapper), m_sem_count(sem_cnt)
82 Пустое тело функции.
```

<a id="sym-1673006"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::get_data_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 84 · function

```
std::size_t boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::get_data_size() const
```

Возвращает результат sizeof с аргументами sem_count_t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–85

```
85 Возвращает sizeof(sem_count_t)
```

<a id="sym-1673007"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::buffer_with_final_data_to_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 87 · function

```
const void * boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::buffer_with_final_data_to_file()
```

Применяет унарный оператор & к m_sem_count и возвращает результат.

AST · строки 87–88

```
88 Возвращает &m_sem_count
```

<a id="sym-1673008"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::buffer_with_init_data_to_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 90 · function

```
const void * boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::buffer_with_init_data_to_file()
```

Применяет унарный оператор & к m_sem_count и возвращает результат.

AST · строки 90–91

```
91 Возвращает &m_sem_count
```

<a id="sym-1673009"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::buffer_to_store_init_data_from_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 93 · function

```
void * boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::buffer_to_store_init_data_from_file()
```

Применяет унарный оператор & к m_sem_count и возвращает результат.

AST · строки 93–94

```
94 Возвращает &m_sem_count
```

<a id="sym-1673010"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 96 · function

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::open(create_enum_t,const char * id_name)
```

AST · строки 96–107

```
98 Объявляет — std::string aux_str = "Global\\bipc.sem.";
99 Обновляет aux_str операцией += с id_name
101 Объявляет — permissions sem_perm;
102 Вызывает sem_perm.set_unrestricted()
103 Объявляет — bool created;
104 Возвращает m_sem_wrapper.open_or_create ( aux_str.c_str(), static_cast<long>(m_sem_count) , winapi_semaphore_wrapper::MaxCount, sem_perm, created)
```

<a id="sym-1673011"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 109 · function

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::open(create_enum_t,const wchar_t * id_name)
```

AST · строки 109–120

```
111 Объявляет — std::wstring aux_str = L"Global\\bipc.sem.";
112 Обновляет aux_str операцией += с id_name
114 Объявляет — permissions sem_perm;
115 Вызывает sem_perm.set_unrestricted()
116 Объявляет — bool created;
117 Возвращает m_sem_wrapper.open_or_create ( aux_str.c_str(), static_cast<long>(m_sem_count) , winapi_semaphore_wrapper::MaxCount, sem_perm, created)
```

<a id="sym-1673012"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 122 · function

```
void boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::close()
```

Передаёт управление m_sem_wrapper.close без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 122–125

```
124 Вызывает m_sem_wrapper.close()
```

<a id="sym-1673013"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::~named_sem_callbacks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 127 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::named_sem_callbacks::~named_sem_callbacks()
```

AST · строки 127–128

```
128 Пустое тело функции.
```

<a id="sym-1673014"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::~winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 138 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::~winapi_named_semaphore()
```

AST · строки 138–142

```
140 Объявляет — named_sem_callbacks callbacks(m_sem_wrapper, m_sem_wrapper.value());
141 Вызывает m_named_sync.close(callbacks)
```

<a id="sym-1673015"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 144 · function

```
void boost::interprocess::ipcdetail::winapi_named_semaphore::dont_close_on_destruction()
```

AST · строки 144–145

```
145 Пустое тело функции.
```

<a id="sym-1673016"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 147 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(create_only_t,const char * name,unsigned int initial_count,const permissions & perm)
```

AST · строки 147–153

```
149 Инициализирует — : m_sem_wrapper()
151 Объявляет — named_sem_callbacks callbacks(m_sem_wrapper, initial_count);
152 Вызывает m_named_sync.open_or_create(DoCreate, name, perm, callbacks)
```

<a id="sym-1673017"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 155 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(open_or_create_t,const char * name,unsigned int initial_count,const permissions & perm)
```

AST · строки 155–161

```
157 Инициализирует — : m_sem_wrapper()
159 Объявляет — named_sem_callbacks callbacks(m_sem_wrapper, initial_count);
160 Вызывает m_named_sync.open_or_create(DoOpenOrCreate, name, perm, callbacks)
```

<a id="sym-1673018"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 163 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(open_only_t,const char * name)
```

AST · строки 163–168

```
164 Инициализирует — : m_sem_wrapper()
166 Объявляет — named_sem_callbacks callbacks(m_sem_wrapper, 0);
167 Вызывает m_named_sync.open_or_create(DoOpen, name, permissions(), callbacks)
```

<a id="sym-1673019"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 170 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(create_only_t,const wchar_t * name,unsigned int initial_count,const permissions & perm)
```

AST · строки 170–176

```
172 Инициализирует — : m_sem_wrapper()
174 Объявляет — named_sem_callbacks callbacks(m_sem_wrapper, initial_count);
175 Вызывает m_named_sync.open_or_create(DoCreate, name, perm, callbacks)
```

<a id="sym-1673020"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 178 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(open_or_create_t,const wchar_t * name,unsigned int initial_count,const permissions & perm)
```

AST · строки 178–184

```
180 Инициализирует — : m_sem_wrapper()
182 Объявляет — named_sem_callbacks callbacks(m_sem_wrapper, initial_count);
183 Вызывает m_named_sync.open_or_create(DoOpenOrCreate, name, perm, callbacks)
```

<a id="sym-1673021"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 186 · function

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(open_only_t,const wchar_t * name)
```

AST · строки 186–191

```
187 Инициализирует — : m_sem_wrapper()
189 Объявляет — named_sem_callbacks callbacks(m_sem_wrapper, 0);
190 Вызывает m_named_sync.open_or_create(DoOpen, name, permissions(), callbacks)
```

<a id="sym-1673022"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 193 · function

```
void boost::interprocess::ipcdetail::winapi_named_semaphore::post()
```

Передаёт управление m_sem_wrapper.post без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает m_sem_wrapper.post()
```

<a id="sym-1673023"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 198 · function

```
void boost::interprocess::ipcdetail::winapi_named_semaphore::wait()
```

Передаёт управление m_sem_wrapper.wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает m_sem_wrapper.wait()
```

<a id="sym-1673024"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 203 · function

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::try_wait()
```

Возвращает результат m_sem_wrapper.try_wait без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает m_sem_wrapper.try_wait()
```

<a id="sym-1673025"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 209 · function

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::timed_wait(const TimePoint & abs_time)
```

Возвращает результат m_sem_wrapper.timed_wait с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает m_sem_wrapper.timed_wait(abs_time)
```

<a id="sym-1673026"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 214 · function

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::remove(const char * name)
```

Возвращает результат windows_named_sync::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает windows_named_sync::remove(name)
```

<a id="sym-1673027"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 219 · function

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::remove(const wchar_t * name)
```

Возвращает результат windows_named_sync::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает windows_named_sync::remove(name)
```

<a id="sym-1673028"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::get_data_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 40 · prototype

```
std::size_t boost::interprocess::ipcdetail::windows_named_sync_interface::get_data_size() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1673029"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::buffer_with_final_data_to_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 41 · prototype

```
const void * boost::interprocess::ipcdetail::windows_named_sync_interface::buffer_with_final_data_to_file()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1673030"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::buffer_with_init_data_to_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 42 · prototype

```
const void * boost::interprocess::ipcdetail::windows_named_sync_interface::buffer_with_init_data_to_file()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1673031"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::buffer_to_store_init_data_from_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 43 · prototype

```
void * boost::interprocess::ipcdetail::windows_named_sync_interface::buffer_to_store_init_data_from_file()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1673032"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 44 · prototype

```
bool boost::interprocess::ipcdetail::windows_named_sync_interface::open(create_enum_t creation_type,const char * id_name)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1673033"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 45 · prototype

```
bool boost::interprocess::ipcdetail::windows_named_sync_interface::open(create_enum_t creation_type,const wchar_t * id_name)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1673034"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 46 · prototype

```
void boost::interprocess::ipcdetail::windows_named_sync_interface::close()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1673035"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::~windows_named_sync_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 47 · prototype

```
boost::interprocess::ipcdetail::windows_named_sync_interface::~windows_named_sync_interface()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673036)

<a id="sym-1673036"></a>

## boost::interprocess::ipcdetail::windows_named_sync_interface::~windows_named_sync_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 50 · function

```
boost::interprocess::ipcdetail::windows_named_sync_interface::~windows_named_sync_interface()
```

AST · строки 50–51

```
51 Пустое тело функции.
```

<a id="sym-1673037"></a>

## boost::interprocess::ipcdetail::windows_named_sync::windows_named_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 58 · prototype

```
boost::interprocess::ipcdetail::windows_named_sync::windows_named_sync(const windows_named_sync &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1673038"></a>

## boost::interprocess::ipcdetail::windows_named_sync::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 59 · prototype

```
windows_named_sync & boost::interprocess::ipcdetail::windows_named_sync::operator =(const windows_named_sync &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673039"></a>

## boost::interprocess::ipcdetail::windows_named_sync::windows_named_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 63 · prototype

```
boost::interprocess::ipcdetail::windows_named_sync::windows_named_sync()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673044)

<a id="sym-1673040"></a>

## boost::interprocess::ipcdetail::windows_named_sync::open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 65 · prototype

```
void boost::interprocess::ipcdetail::windows_named_sync::open_or_create(create_enum_t creation_type,const CharT * name,const permissions & perm,windows_named_sync_interface & sync_interface)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673046)

<a id="sym-1673041"></a>

## boost::interprocess::ipcdetail::windows_named_sync::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 66 · prototype

```
void boost::interprocess::ipcdetail::windows_named_sync::close(windows_named_sync_interface & sync_interface)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673045)

<a id="sym-1673042"></a>

## boost::interprocess::ipcdetail::windows_named_sync::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 68 · prototype

```
bool boost::interprocess::ipcdetail::windows_named_sync::remove(const char * name)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673047)

<a id="sym-1673043"></a>

## boost::interprocess::ipcdetail::windows_named_sync::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 69 · prototype

```
bool boost::interprocess::ipcdetail::windows_named_sync::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673048)

<a id="sym-1673044"></a>

## boost::interprocess::ipcdetail::windows_named_sync::windows_named_sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 78 · function

```
boost::interprocess::ipcdetail::windows_named_sync::windows_named_sync()
```

AST · строки 78–80

```
79 Инициализирует — : m_file_hnd(winapi::invalid_handle_value)
80 Пустое тело функции.
```

<a id="sym-1673045"></a>

## boost::interprocess::ipcdetail::windows_named_sync::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 82 · function

```
void boost::interprocess::ipcdetail::windows_named_sync::close(windows_named_sync_interface & sync_interface)
```

AST · строки 82–103

```
84 Объявляет — const unsigned long buflen = static_cast<unsigned long>(sync_interface.get_data_size());
85 Объявляет — winapi::interprocess_overlapped overlapped;
86 Если (winapi::lock_file_ex (m_file_hnd, winapi::lockfile_exclusive_lock, 0, 1, 0, &overlapped))
88   Если (winapi::set_file_pointer(m_file_hnd, sizeof(sync_id::internal_type), 0, winapi::file_begin))
89     Объявляет — const void *buf = sync_interface.buffer_with_final_data_to_file();
91     Объявляет — unsigned long written_or_read = 0;
92     Если (winapi::write_file(m_file_hnd, buf, buflen, &written_or_read, 0))
97 Вызывает sync_interface.close()
99 Если (m_file_hnd != winapi::invalid_handle_value)
100   Вызывает winapi::close_handle(m_file_hnd)
101   Записывает в m_file_hnd значение winapi::invalid_handle_value
```

<a id="sym-1673046"></a>

## boost::interprocess::ipcdetail::windows_named_sync::open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 106 · function

```
void boost::interprocess::ipcdetail::windows_named_sync::open_or_create(create_enum_t creation_type,const CharT * name,const permissions & perm,windows_named_sync_interface & sync_interface)
```

AST · строки 106–203

```
112 Объявляет — std::basic_string<CharT> aux_str(name);
113 Записывает в m_file_hnd значение winapi::invalid_handle_value
117 Вызывает create_shared_dir_cleaning_old_and_get_filepath(name, aux_str)
119 Записывает в m_file_hnd значение winapi::create_file ( aux_str.c_str() , winapi::generic_read | winapi::generic_write , creation_type == DoOpen ? winapi::open_existing : (creation_type == DoCreate ? winapi::create_new : winapi::open_always) , 0 , (winapi::interprocess_security_attributes*)perm.get_permissions())
128 Объявляет — error_info err;
129 Объявляет — bool success = false;
130 Если (m_file_hnd != winapi::invalid_handle_value)
132   Объявляет — const unsigned long buflen = static_cast<unsigned long>(sync_interface.get_data_size());
133   Операция — typedef __int64 unique_id_type;
134   Объявляет — const std::size_t sizeof_file_info = sizeof(unique_id_type) + buflen;
135   Объявляет — winapi::interprocess_overlapped overlapped;
136   Если (winapi::lock_file_ex (m_file_hnd, winapi::lockfile_exclusive_lock, 0, 1, 0, &overlapped))
138     Объявляет — __int64 filesize = 0;
141     Если (winapi::get_file_size(m_file_hnd, filesize))
142       Объявляет — unsigned long written_or_read = 0;
143       Объявляет — unique_id_type unique_id_val;
144       Если (static_cast<std::size_t>(filesize) != sizeof_file_info)
145         Вызывает winapi::set_end_of_file(m_file_hnd)
146         Вызывает winapi::query_performance_counter(&unique_id_val)
147         Объявляет — const void *buf = sync_interface.buffer_with_init_data_to_file();
149         Если (winapi::write_file(m_file_hnd, &unique_id_val, sizeof(unique_id_val), &written_or_read, 0) && written_or_read == sizeof(unique_id_val) && winapi::write_file(m_file_hnd, buf, buflen, &written_or_read, 0) && written_or_read == buflen )
153           Записывает в success значение true
155         Вызывает winapi::get_file_size(m_file_hnd, filesize)
156         Вызывает BOOST_ASSERT(std::size_t(filesize) == sizeof_file_info)
158       Иначе
159         Объявляет — void *buf = sync_interface.buffer_to_store_init_data_from_file();
160         Если (winapi::read_file(m_file_hnd, &unique_id_val, sizeof(unique_id_val), &written_or_read, 0) && written_or_read == sizeof(unique_id_val) && winapi::read_file(m_file_hnd, buf, buflen, &written_or_read, 0) && written_or_read == buflen )
164           Записывает в success значение true
167       Если (success)
169         Объявляет — CharT unique_id_name[sizeof(unique_id_val)*2+1];
170         Объявляет — std::size_t name_suffix_length = sizeof(unique_id_name);
171         Вызывает bytes_to_str(&unique_id_val, sizeof(unique_id_val), &unique_id_name[0], name_suffix_length)
172         Записывает в success значение sync_interface.open(creation_type, unique_id_name)
177     Если (!success)
178       Записывает в err значение system_error_code()
181     Если (!winapi::unlock_file_ex(m_file_hnd, 0, 1, 0, &overlapped))
182       Записывает в err значение system_error_code()
185   Иначе
187     Записывает в err значение system_error_code()
190 Иначе
191   Записывает в err значение system_error_code()
194 Если (!success)
195   Если (m_file_hnd != winapi::invalid_handle_value)
196     Вызывает winapi::close_handle(m_file_hnd)
197     Записывает в m_file_hnd значение winapi::invalid_handle_value
200   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1673047"></a>

## boost::interprocess::ipcdetail::windows_named_sync::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 205 · function

```
bool boost::interprocess::ipcdetail::windows_named_sync::remove(const char * name)
```

AST с фрагментами · строки 205–216

```
207 Операция — BOOST_INTERPROCESS_TRY{ //Make sure a temporary path is created for shared memory std::string semfile; ipcdetail::shared_filepath(name, semfile)
211 Возвращает winapi::unlink_file(semfile.c_str())
```

<a id="sym-1673048"></a>

## boost::interprocess::ipcdetail::windows_named_sync::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_sync.hpp, строка 218 · function

```
bool boost::interprocess::ipcdetail::windows_named_sync::remove(const wchar_t * name)
```

AST с фрагментами · строки 218–229

```
220 Операция — BOOST_INTERPROCESS_TRY{ //Make sure a temporary path is created for shared memory std::wstring semfile; ipcdetail::shared_filepath(name, semfile)
224 Возвращает winapi::unlink_file(semfile.c_str())
```

<a id="sym-1673049"></a>

## boost::interprocess::ipcdetail::winapi_recursive_mutex::winapi_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/recursive_mutex.hpp, строка 34 · prototype

```
boost::interprocess::ipcdetail::winapi_recursive_mutex::winapi_recursive_mutex(const winapi_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673050"></a>

## boost::interprocess::ipcdetail::winapi_recursive_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/recursive_mutex.hpp, строка 35 · prototype

```
winapi_recursive_mutex & boost::interprocess::ipcdetail::winapi_recursive_mutex::operator =(const winapi_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673051"></a>

## boost::interprocess::ipcdetail::winapi_recursive_mutex::winapi_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/recursive_mutex.hpp, строка 37 · function

```
boost::interprocess::ipcdetail::winapi_recursive_mutex::winapi_recursive_mutex()
```

AST · строки 37–37

```
37 Инициализирует — : winapi_mutex()
37 Пустое тело функции.
```

<a id="sym-1673052"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::winapi_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 38 · prototype

```
boost::interprocess::ipcdetail::winapi_semaphore::winapi_semaphore(const winapi_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673053"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 39 · prototype

```
winapi_semaphore & boost::interprocess::ipcdetail::winapi_semaphore::operator =(const winapi_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673054"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::winapi_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 42 · prototype

```
boost::interprocess::ipcdetail::winapi_semaphore::winapi_semaphore(unsigned int initialCount)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673060)

<a id="sym-1673055"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::~winapi_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 43 · prototype

```
boost::interprocess::ipcdetail::winapi_semaphore::~winapi_semaphore()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673061)

<a id="sym-1673056"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 45 · prototype

```
void boost::interprocess::ipcdetail::winapi_semaphore::post(unsigned int release_count=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673057"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 46 · prototype

```
void boost::interprocess::ipcdetail::winapi_semaphore::wait()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673062)

<a id="sym-1673058"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 47 · prototype

```
bool boost::interprocess::ipcdetail::winapi_semaphore::try_wait()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673063)

<a id="sym-1673059"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 48 · prototype

```
bool boost::interprocess::ipcdetail::winapi_semaphore::timed_wait(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673064)

<a id="sym-1673060"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::winapi_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 55 · function

```
boost::interprocess::ipcdetail::winapi_semaphore::winapi_semaphore(unsigned int initialCount)
```

AST · строки 55–67

```
56 Инициализирует — : id_(), initial_count_(initialCount)
58 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
61 Объявляет — bool open_or_created;
62 Вызывает handles.obtain_semaphore(this->id_, this, initialCount, &open_or_created)
64 Вызывает BOOST_ASSERT(open_or_created)
65 Вызывает BOOST_ASSERT(open_or_created && winapi::get_last_error() != winapi::error_already_exists)
66 Операция — (void)open_or_created
```

<a id="sym-1673061"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::~winapi_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 69 · function

```
boost::interprocess::ipcdetail::winapi_semaphore::~winapi_semaphore()
```

AST · строки 69–74

```
71 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
73 Вызывает handles.destroy_handle(this->id_, this)
```

<a id="sym-1673062"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 76 · function

```
void boost::interprocess::ipcdetail::winapi_semaphore::wait()
```

AST · строки 76–83

```
78 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
81 Объявляет — winapi_semaphore_functions sem(handles.obtain_semaphore(this->id_, this, initial_count_));
82 Вызывает sem.wait()
```

<a id="sym-1673063"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 85 · function

```
bool boost::interprocess::ipcdetail::winapi_semaphore::try_wait()
```

AST · строки 85–92

```
87 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
90 Объявляет — winapi_semaphore_functions sem(handles.obtain_semaphore(this->id_, this, initial_count_));
91 Возвращает sem.try_wait()
```

<a id="sym-1673064"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 95 · function

```
bool boost::interprocess::ipcdetail::winapi_semaphore::timed_wait(const TimePoint & abs_time)
```

AST · строки 95–102

```
97 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
100 Объявляет — winapi_semaphore_functions sem(handles.obtain_semaphore(this->id_, this, initial_count_));
101 Возвращает sem.timed_wait(abs_time)
```

<a id="sym-1673065"></a>

## boost::interprocess::ipcdetail::winapi_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/semaphore.hpp, строка 104 · function

```
void boost::interprocess::ipcdetail::winapi_semaphore::post(unsigned release_count)
```

AST · строки 104–110

```
106 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
108 Объявляет — winapi_semaphore_functions sem(handles.obtain_semaphore(this->id_, this, initial_count_));
109 Вызывает sem.post(static_cast<long>(release_count))
```

<a id="sym-1673066"></a>

## boost::interprocess::ipcdetail::bytes_to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 43 · function

```
bool boost::interprocess::ipcdetail::bytes_to_str(const void * mem,const std::size_t mem_length,char * out_str,std::size_t & out_length)
```

AST · строки 43–63

```
45 Объявляет — const std::size_t need_mem = mem_length*2+1;
46 Если (out_length < need_mem)
47   Записывает в out_length значение need_mem
48   Возвращает false
51 Объявляет — const char Characters [] = { '0', '1', '2', '3', '4', '5', '6', '7' , '8', '9', 'A', 'B', 'C', 'D', 'E', 'F' };
55 Объявляет — std::size_t char_counter = 0;
56 Объявляет — const char *buf = (const char *)mem;
57 Цикл — for(std::size_t i = 0; i != mem_length; ++i)
58   Записывает в out_str[char_counter++] значение Characters[(buf[i]&0xF0)>>4]
59   Записывает в out_str[char_counter++] значение Characters[(buf[i]&0x0F)]
61 Записывает в out_str[char_counter] значение 0
62 Возвращает true
```

<a id="sym-1673067"></a>

## boost::interprocess::ipcdetail::bytes_to_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 65 · function

```
bool boost::interprocess::ipcdetail::bytes_to_str(const void * mem,const std::size_t mem_length,wchar_t * out_str,std::size_t & out_length)
```

AST · строки 65–85

```
67 Объявляет — const std::size_t need_mem = mem_length*2+1;
68 Если (out_length < need_mem)
69   Записывает в out_length значение need_mem
70   Возвращает false
73 Объявляет — const wchar_t Characters [] = { L'0', L'1', L'2', L'3', L'4', L'5', L'6', L'7' , L'8', L'9', L'A', L'B', L'C', L'D', L'E', L'F' };
77 Объявляет — std::size_t char_counter = 0;
78 Объявляет — const char *buf = (const char *)mem;
79 Цикл — for(std::size_t i = 0; i != mem_length; ++i)
80   Записывает в out_str[char_counter++] значение Characters[(buf[i]&0xF0)>>4]
81   Записывает в out_str[char_counter++] значение Characters[(buf[i]&0x0F)]
83 Записывает в out_str[char_counter] значение 0
84 Возвращает true
```

<a id="sym-1673068"></a>

## boost::interprocess::ipcdetail::sync_id::sync_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 91 · function

```
boost::interprocess::ipcdetail::sync_id::sync_id()
```

Передаёт управление winapi::query_performance_counter с аргументами &rand_. Сам вызов записан как отдельная инструкция.

AST · строки 91–92

```
92 Вызывает winapi::query_performance_counter(&rand_)
```

<a id="sym-1673069"></a>

## boost::interprocess::ipcdetail::sync_id::sync_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 94 · function

```
boost::interprocess::ipcdetail::sync_id::sync_id(internal_type val)
```

Выполняет присваивание rand_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–95

```
95 Записывает в rand_ значение val
```

<a id="sym-1673070"></a>

## boost::interprocess::ipcdetail::sync_id::internal_pod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 97 · function

```
const internal_type & boost::interprocess::ipcdetail::sync_id::internal_pod() const
```

Границы Ctags · строки 97–98

```
98 Возвращает rand_
```

<a id="sym-1673071"></a>

## boost::interprocess::ipcdetail::sync_id::internal_pod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 100 · function

```
internal_type & boost::interprocess::ipcdetail::sync_id::internal_pod()
```

Границы Ctags · строки 100–101

```
101 Возвращает rand_
```

<a id="sym-1673072"></a>

## boost::interprocess::ipcdetail::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 103 · function

```
std::size_t boost::interprocess::ipcdetail::hash_value(const sync_id & m)
```

Границы Ctags · строки 103–104

```
104 Возвращает static_cast<std::size_t>(m.rand_)
```

<a id="sym-1673073"></a>

## boost::interprocess::ipcdetail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 106 · function

```
bool boost::interprocess::ipcdetail::operator ==(const sync_id & l,const sync_id & r)
```

Результат определяет оператор == для левого операнда l.rand_ и правого операнда r.rand_.

AST · строки 106–107

```
107 Возвращает l.rand_ == r.rand_
```

<a id="sym-1673074"></a>

## boost::interprocess::ipcdetail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 109 · function

```
bool boost::interprocess::ipcdetail::operator <(const sync_id & l,const sync_id & r)
```

Результат определяет оператор < для левого операнда l.rand_ и правого операнда r.rand_.

AST · строки 109–110

```
110 Возвращает l.rand_ < r.rand_
```

<a id="sym-1673075"></a>

## boost::interprocess::ipcdetail::sync_handles::fill_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 132 · function

```
void boost::interprocess::ipcdetail::sync_handles::fill_name(NameBuf & name,const sync_id & id)
```

AST · строки 132–142

```
134 Объявляет — const char *n = "Global\\boost.ipc";
135 Объявляет — std::size_t i = 0;
136 Тело цикла — do
137   Записывает в name[i] значение n[i]
138   Операция — ++i
136 Условие продолжения — (n[i])
140 Объявляет — std::size_t len = sizeof(NameBuf) - LengthOfGlobal;
141 Вызывает bytes_to_str(&id.internal_pod(), sizeof(id.internal_pod()), &name[LengthOfGlobal], len)
```

<a id="sym-1673076"></a>

## boost::interprocess::ipcdetail::sync_handles::throw_if_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 144 · function

```
void boost::interprocess::ipcdetail::sync_handles::throw_if_error(void * hnd_val)
```

AST · строки 144–150

```
146 Если (!hnd_val)
147   Объявляет — error_info err(static_cast<int>(winapi::get_last_error()));
148   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1673077"></a>

## boost::interprocess::ipcdetail::sync_handles::open_or_create_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 152 · function

```
void * boost::interprocess::ipcdetail::sync_handles::open_or_create_semaphore(const sync_id & id,unsigned int initial_count)
```

AST · строки 152–164

```
154 Объявляет — NameBuf name;
155 Вызывает fill_name(name, id)
156 Объявляет — permissions unrestricted_security;
157 Вызывает unrestricted_security.set_unrestricted()
158 Объявляет — winapi_semaphore_wrapper sem_wrapper;
159 Объявляет — bool created;
160 Вызывает sem_wrapper.open_or_create (name, (long)initial_count, winapi_semaphore_wrapper::MaxCount, unrestricted_security, created)
162 Вызывает throw_if_error(sem_wrapper.handle())
163 Возвращает sem_wrapper.release()
```

<a id="sym-1673078"></a>

## boost::interprocess::ipcdetail::sync_handles::open_or_create_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 166 · function

```
void * boost::interprocess::ipcdetail::sync_handles::open_or_create_mutex(const sync_id & id)
```

AST · строки 166–176

```
168 Объявляет — NameBuf name;
169 Вызывает fill_name(name, id)
170 Объявляет — permissions unrestricted_security;
171 Вызывает unrestricted_security.set_unrestricted()
172 Объявляет — winapi_mutex_wrapper mtx_wrapper;
173 Вызывает mtx_wrapper.open_or_create(name, unrestricted_security)
174 Вызывает throw_if_error(mtx_wrapper.handle())
175 Возвращает mtx_wrapper.release()
```

<a id="sym-1673079"></a>

## boost::interprocess::ipcdetail::sync_handles::sync_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 179 · function

```
boost::interprocess::ipcdetail::sync_handles::sync_handles()
```

AST · строки 179–181

```
180 Инициализирует — : num_handles_()
181 Пустое тело функции.
```

<a id="sym-1673080"></a>

## boost::interprocess::ipcdetail::sync_handles::~sync_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 183 · function

```
boost::interprocess::ipcdetail::sync_handles::~sync_handles()
```

Передаёт управление BOOST_ASSERT с аргументами num_handles_ == 0. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает BOOST_ASSERT(num_handles_ == 0)
```

<a id="sym-1673081"></a>

## boost::interprocess::ipcdetail::sync_handles::obtain_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 188 · function

```
void * boost::interprocess::ipcdetail::sync_handles::obtain_mutex(const sync_id & id,const void * mapping_address,bool * popen_created=0)
```

AST · строки 188–207

```
190 Объявляет — id_map_type::value_type v(id, (void*)0);
191 Объявляет — scoped_lock<spin_mutex> lock(mtx_);
192 Объявляет — id_map_type::iterator it = umap_.insert(v).first;
193 Объявляет — void *&hnd_val = it->second;
194 Если (!hnd_val)
195   Вызывает BOOST_ASSERT(map_.find(mapping_address) == map_.end())
196   Записывает в map_[mapping_address] значение id
197   Записывает в hnd_val значение open_or_create_mutex(id)
198   Если (popen_created)
198     Записывает в *popen_created значение true
199   Операция — ++num_handles_
201 Иначе
201   Если (popen_created)
202     Вызывает BOOST_ASSERT(map_.find(mapping_address) != map_.end())
203     Записывает в *popen_created значение false
206 Возвращает hnd_val
```

<a id="sym-1673082"></a>

## boost::interprocess::ipcdetail::sync_handles::obtain_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 209 · function

```
void * boost::interprocess::ipcdetail::sync_handles::obtain_semaphore(const sync_id & id,const void * mapping_address,unsigned int initial_count,bool * popen_created=0)
```

AST · строки 209–227

```
211 Объявляет — id_map_type::value_type v(id, (void*)0);
212 Объявляет — scoped_lock<spin_mutex> lock(mtx_);
213 Объявляет — id_map_type::iterator it = umap_.insert(v).first;
214 Объявляет — void *&hnd_val = it->second;
215 Если (!hnd_val)
216   Вызывает BOOST_ASSERT(map_.find(mapping_address) == map_.end())
217   Записывает в map_[mapping_address] значение id
218   Записывает в hnd_val значение open_or_create_semaphore(id, initial_count)
219   Если (popen_created)
219     Записывает в *popen_created значение true
220   Операция — ++num_handles_
222 Иначе
222   Если (popen_created)
223     Вызывает BOOST_ASSERT(map_.find(mapping_address) != map_.end())
224     Записывает в *popen_created значение false
226 Возвращает hnd_val
```

<a id="sym-1673083"></a>

## boost::interprocess::ipcdetail::sync_handles::destroy_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 229 · function

```
void boost::interprocess::ipcdetail::sync_handles::destroy_handle(const sync_id & id,const void * mapping_address)
```

AST · строки 229–243

```
231 Объявляет — scoped_lock<spin_mutex> lock(mtx_);
232 Объявляет — id_map_type::iterator it = umap_.find(id);
233 Объявляет — id_map_type::iterator itend = umap_.end();
235 Если (it != itend)
236   Вызывает winapi::close_handle(it->second)
237   Операция — --num_handles_
238   Объявляет — std::size_t i = map_.erase(mapping_address);
239   Операция — (void)i
240   Вызывает BOOST_ASSERT(i == 1)
241   Вызывает umap_.erase(it)
```

<a id="sym-1673084"></a>

## boost::interprocess::ipcdetail::sync_handles::destroy_syncs_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/sync_utils.hpp, строка 245 · function

```
void boost::interprocess::ipcdetail::sync_handles::destroy_syncs_in_range(const void * addr,std::size_t size)
```

AST с фрагментами · строки 245–265

```
247 Объявляет — const void *low_id(addr);
248 Объявляет — const void *hig_id(static_cast<const char*>(addr)+size);
249 Объявляет — scoped_lock<spin_mutex> lock(mtx_);
250 Объявляет — addr_map_type::iterator itlow(map_.lower_bound(low_id)), ithig(map_.lower_bound(hig_id)), it(itlow);
253 Цикл — for (; it != ithig; ++it)
254   Объявляет — sync_id ukey = it->second;
255   Объявляет — id_map_type::iterator uit = umap_.find(ukey);
256   Вызывает BOOST_ASSERT(uit != umap_.end())
257   Объявляет — void * const hnd = uit->second;
258   Вызывает umap_.erase(ukey)
259   Объявляет — int ret = winapi::close_handle(hnd);
260   Операция — --num_handles_
261   Вызывает BOOST_ASSERT(ret != 0)
261   Операция — (void)ret
264 Вызывает map_.erase(itlow, ithig)
```

<a id="sym-1673085"></a>

## boost::interprocess::ipcdetail::winapi_mutex_functions::winapi_mutex_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 41 · prototype

```
boost::interprocess::ipcdetail::winapi_mutex_functions::winapi_mutex_functions(const winapi_mutex_functions &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1673086"></a>

## boost::interprocess::ipcdetail::winapi_mutex_functions::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 42 · prototype

```
winapi_mutex_functions & boost::interprocess::ipcdetail::winapi_mutex_functions::operator =(const winapi_mutex_functions &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673087"></a>

## boost::interprocess::ipcdetail::winapi_mutex_functions::winapi_mutex_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 46 · function

```
boost::interprocess::ipcdetail::winapi_mutex_functions::winapi_mutex_functions(void * mtx_hnd)
```

AST · строки 46–48

```
47 Инициализирует — : m_mtx_hnd(mtx_hnd)
48 Пустое тело функции.
```

<a id="sym-1673088"></a>

## boost::interprocess::ipcdetail::winapi_mutex_functions::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 50 · function

```
void boost::interprocess::ipcdetail::winapi_mutex_functions::unlock()
```

Передаёт управление winapi::release_mutex с аргументами m_mtx_hnd. Сам вызов записан как отдельная инструкция.

AST · строки 50–51

```
51 Вызывает winapi::release_mutex(m_mtx_hnd)
```

<a id="sym-1673089"></a>

## boost::interprocess::ipcdetail::winapi_mutex_functions::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 53 · function

```
void boost::interprocess::ipcdetail::winapi_mutex_functions::lock()
```

Возвращает результат winapi_wrapper_wait_for_single_object с аргументами m_mtx_hnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–54

```
54 Возвращает winapi_wrapper_wait_for_single_object(m_mtx_hnd)
```

<a id="sym-1673090"></a>

## boost::interprocess::ipcdetail::winapi_mutex_functions::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 56 · function

```
bool boost::interprocess::ipcdetail::winapi_mutex_functions::try_lock()
```

Возвращает результат winapi_wrapper_try_wait_for_single_object с аргументами m_mtx_hnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–57

```
57 Возвращает winapi_wrapper_try_wait_for_single_object(m_mtx_hnd)
```

<a id="sym-1673091"></a>

## boost::interprocess::ipcdetail::winapi_mutex_functions::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 60 · function

```
bool boost::interprocess::ipcdetail::winapi_mutex_functions::timed_lock(const TimePoint & abs_time)
```

Возвращает результат winapi_wrapper_timed_wait_for_single_object с аргументами m_mtx_hnd, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–61

```
61 Возвращает winapi_wrapper_timed_wait_for_single_object(m_mtx_hnd, abs_time)
```

<a id="sym-1673092"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::winapi_mutex_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 76 · prototype

```
boost::interprocess::ipcdetail::winapi_mutex_wrapper::winapi_mutex_wrapper(const winapi_mutex_wrapper &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1673093"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 77 · prototype

```
winapi_mutex_wrapper & boost::interprocess::ipcdetail::winapi_mutex_wrapper::operator =(const winapi_mutex_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673094"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::winapi_mutex_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 84 · function

```
boost::interprocess::ipcdetail::winapi_mutex_wrapper::winapi_mutex_wrapper(void * mtx_hnd=0)
```

AST · строки 84–86

```
85 Инициализирует — : winapi_mutex_functions(mtx_hnd)
86 Пустое тело функции.
```

<a id="sym-1673095"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::~winapi_mutex_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 88 · function

```
boost::interprocess::ipcdetail::winapi_mutex_wrapper::~winapi_mutex_wrapper()
```

Передаёт управление this->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–89

```
89 Вызывает this->close()
```

<a id="sym-1673096"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 91 · function

```
void * boost::interprocess::ipcdetail::winapi_mutex_wrapper::release()
```

AST · строки 91–96

```
93 Объявляет — void *hnd = m_mtx_hnd;
94 Записывает в m_mtx_hnd значение 0
95 Возвращает hnd
```

<a id="sym-1673097"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 98 · function

```
void * boost::interprocess::ipcdetail::winapi_mutex_wrapper::handle() const
```

AST · строки 98–99

```
99 Возвращает m_mtx_hnd
```

<a id="sym-1673098"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 102 · function

```
bool boost::interprocess::ipcdetail::winapi_mutex_wrapper::open_or_create(const CharT * name,const permissions & perm)
```

AST · строки 102–115

```
104 Если (m_mtx_hnd == 0)
105   Записывает в m_mtx_hnd значение winapi::open_or_create_mutex ( name , false , (winapi::interprocess_security_attributes*)perm.get_permissions() )
110   Возвращает m_mtx_hnd != 0
112 Иначе
113   Возвращает false
```

<a id="sym-1673099"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 117 · function

```
void boost::interprocess::ipcdetail::winapi_mutex_wrapper::close()
```

AST · строки 117–123

```
119 Если (m_mtx_hnd != 0)
120   Вызывает winapi::close_handle(m_mtx_hnd)
121   Записывает в m_mtx_hnd значение 0
```

<a id="sym-1673100"></a>

## boost::interprocess::ipcdetail::winapi_mutex_wrapper::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_mutex_wrapper.hpp, строка 125 · function

```
void boost::interprocess::ipcdetail::winapi_mutex_wrapper::swap(winapi_mutex_wrapper & other)
```

AST · строки 125–126

```
126 Объявляет — void *tmp = m_mtx_hnd;
126 Записывает в m_mtx_hnd значение other.m_mtx_hnd
126 Записывает в other.m_mtx_hnd значение tmp
```

<a id="sym-1673101"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::winapi_semaphore_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 41 · prototype

```
boost::interprocess::ipcdetail::winapi_semaphore_functions::winapi_semaphore_functions(const winapi_semaphore_functions &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1673102"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 42 · prototype

```
winapi_semaphore_functions & boost::interprocess::ipcdetail::winapi_semaphore_functions::operator =(const winapi_semaphore_functions &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673103"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::winapi_semaphore_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 46 · function

```
boost::interprocess::ipcdetail::winapi_semaphore_functions::winapi_semaphore_functions(void * hnd)
```

AST · строки 46–48

```
47 Инициализирует — : m_sem_hnd(hnd)
48 Пустое тело функции.
```

<a id="sym-1673104"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 50 · function

```
void boost::interprocess::ipcdetail::winapi_semaphore_functions::post(long count=1)
```

AST · строки 50–54

```
52 Объявляет — long prev_count;
53 Вызывает winapi::release_semaphore(m_sem_hnd, count, &prev_count)
```

<a id="sym-1673105"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 56 · function

```
void boost::interprocess::ipcdetail::winapi_semaphore_functions::wait()
```

Возвращает результат winapi_wrapper_wait_for_single_object с аргументами m_sem_hnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–57

```
57 Возвращает winapi_wrapper_wait_for_single_object(m_sem_hnd)
```

<a id="sym-1673106"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 59 · function

```
bool boost::interprocess::ipcdetail::winapi_semaphore_functions::try_wait()
```

Возвращает результат winapi_wrapper_try_wait_for_single_object с аргументами m_sem_hnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–60

```
60 Возвращает winapi_wrapper_try_wait_for_single_object(m_sem_hnd)
```

<a id="sym-1673107"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 63 · function

```
bool boost::interprocess::ipcdetail::winapi_semaphore_functions::timed_wait(const TimePoint & abs_time)
```

Возвращает результат winapi_wrapper_timed_wait_for_single_object с аргументами m_sem_hnd, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–64

```
64 Возвращает winapi_wrapper_timed_wait_for_single_object(m_sem_hnd, abs_time)
```

<a id="sym-1673108"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 66 · function

```
long boost::interprocess::ipcdetail::winapi_semaphore_functions::value() const
```

AST · строки 66–72

```
68 Объявляет — long l_count, l_limit;
69 Если (!winapi::get_semaphore_info(m_sem_hnd, l_count, l_limit))
70   Возвращает 0
71 Возвращает l_count
```

<a id="sym-1673109"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_functions::limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 74 · function

```
long boost::interprocess::ipcdetail::winapi_semaphore_functions::limit() const
```

AST · строки 74–80

```
76 Объявляет — long l_count, l_limit;
77 Если (!winapi::get_semaphore_info(m_sem_hnd, l_count, l_limit))
78   Возвращает 0
79 Возвращает l_limit
```

<a id="sym-1673110"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::winapi_semaphore_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 93 · prototype

```
boost::interprocess::ipcdetail::winapi_semaphore_wrapper::winapi_semaphore_wrapper(const winapi_semaphore_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673111"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 94 · prototype

```
winapi_semaphore_wrapper & boost::interprocess::ipcdetail::winapi_semaphore_wrapper::operator =(const winapi_semaphore_wrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673112"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::winapi_semaphore_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 101 · function

```
boost::interprocess::ipcdetail::winapi_semaphore_wrapper::winapi_semaphore_wrapper(void * hnd=winapi::invalid_handle_value)
```

AST · строки 101–103

```
102 Инициализирует — : winapi_semaphore_functions(hnd)
103 Пустое тело функции.
```

<a id="sym-1673113"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::~winapi_semaphore_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 105 · function

```
boost::interprocess::ipcdetail::winapi_semaphore_wrapper::~winapi_semaphore_wrapper()
```

Передаёт управление this->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–106

```
106 Вызывает this->close()
```

<a id="sym-1673114"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 108 · function

```
void * boost::interprocess::ipcdetail::winapi_semaphore_wrapper::release()
```

AST · строки 108–113

```
110 Объявляет — void *hnd = m_sem_hnd;
111 Записывает в m_sem_hnd значение winapi::invalid_handle_value
112 Возвращает hnd
```

<a id="sym-1673115"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 115 · function

```
void * boost::interprocess::ipcdetail::winapi_semaphore_wrapper::handle() const
```

AST · строки 115–116

```
116 Возвращает m_sem_hnd
```

<a id="sym-1673116"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 119 · function

```
bool boost::interprocess::ipcdetail::winapi_semaphore_wrapper::open_or_create(const CharT * name,long sem_count,long max_count,const permissions & perm,bool & created)
```

AST · строки 119–138

```
125 Если (m_sem_hnd == winapi::invalid_handle_value)
126   Записывает в m_sem_hnd значение winapi::open_or_create_semaphore ( name , sem_count , max_count , (winapi::interprocess_security_attributes*)perm.get_permissions() )
132   Записывает в created значение winapi::get_last_error() != winapi::error_already_exists
133   Возвращает m_sem_hnd != winapi::invalid_handle_value
135 Иначе
136   Возвращает false
```

<a id="sym-1673117"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::open_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 140 · function

```
bool boost::interprocess::ipcdetail::winapi_semaphore_wrapper::open_semaphore(const char * name)
```

AST · строки 140–149

```
142 Если (m_sem_hnd == winapi::invalid_handle_value)
143   Записывает в m_sem_hnd значение winapi::open_semaphore(name)
144   Возвращает m_sem_hnd != winapi::invalid_handle_value
146 Иначе
147   Возвращает false
```

<a id="sym-1673118"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 151 · function

```
void boost::interprocess::ipcdetail::winapi_semaphore_wrapper::close()
```

AST · строки 151–157

```
153 Если (m_sem_hnd != winapi::invalid_handle_value)
154   Вызывает winapi::close_handle(m_sem_hnd)
155   Записывает в m_sem_hnd значение winapi::invalid_handle_value
```

<a id="sym-1673119"></a>

## boost::interprocess::ipcdetail::winapi_semaphore_wrapper::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_semaphore_wrapper.hpp, строка 159 · function

```
void boost::interprocess::ipcdetail::winapi_semaphore_wrapper::swap(winapi_semaphore_wrapper & other)
```

AST · строки 159–160

```
160 Объявляет — void *tmp = m_sem_hnd;
160 Записывает в m_sem_hnd значение other.m_sem_hnd
160 Записывает в other.m_sem_hnd значение tmp
```

<a id="sym-1673120"></a>

## boost::interprocess::ipcdetail::do_winapi_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_wrapper_common.hpp, строка 34 · function

```
bool boost::interprocess::ipcdetail::do_winapi_wait(void * handle,unsigned long dwMilliseconds)
```

AST · строки 34–51

```
36 Объявляет — unsigned long ret = winapi::wait_for_single_object(handle, dwMilliseconds);
37 Если (ret == winapi::wait_object_0)
38   Возвращает true
40 Иначе
40   Если (ret == winapi::wait_timeout)
41     Возвращает false
43   Иначе
43     Если (ret == winapi::wait_abandoned)
44       Вызывает winapi::release_mutex(handle)
45       Выбрасывает исключение — throw interprocess_exception(owner_dead_error);
47     Иначе
48       Объявляет — error_info err = system_error_code();
49       Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1673121"></a>

## boost::interprocess::ipcdetail::winapi_wrapper_timed_wait_for_single_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_wrapper_common.hpp, строка 54 · function

```
bool boost::interprocess::ipcdetail::winapi_wrapper_timed_wait_for_single_object(void * handle,const TimePoint & abs_time)
```

AST · строки 54–70

```
58 Объявляет — unsigned long time_ms = 0u;
59 Если (ipcdetail::is_pos_infinity(abs_time))
60   Записывает в time_ms значение winapi::infinite_time
62 Иначе
63   Операция — typedef typename microsec_clock<TimePoint>::time_point time_point;
64   Объявляет — const time_point cur_time = microsec_clock<TimePoint>::universal_time();
65   Если (abs_time > cur_time)
66     Записывает в time_ms значение static_cast<unsigned long>(duration_to_milliseconds(abs_time - cur_time))
69 Возвращает do_winapi_wait(handle, time_ms)
```

<a id="sym-1673122"></a>

## boost::interprocess::ipcdetail::winapi_wrapper_wait_for_single_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_wrapper_common.hpp, строка 72 · function

```
void boost::interprocess::ipcdetail::winapi_wrapper_wait_for_single_object(void * handle)
```

AST · строки 72–75

```
74 Операция — (void)do_winapi_wait(handle, winapi::infinite_time)
```

<a id="sym-1673123"></a>

## boost::interprocess::ipcdetail::winapi_wrapper_try_wait_for_single_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/winapi_wrapper_common.hpp, строка 77 · function

```
bool boost::interprocess::ipcdetail::winapi_wrapper_try_wait_for_single_object(void * handle)
```

Возвращает результат do_winapi_wait с аргументами handle, 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает do_winapi_wait(handle, 0u)
```

<a id="sym-1673124"></a>

## boost::interprocess::usduration::usduration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 50 · function

```
boost::interprocess::usduration::usduration(boost::uint64_t microsecs=0u)
```

AST · строки 50–52

```
51 Инициализирует — : m_microsecs(microsecs)
52 Пустое тело функции.
```

<a id="sym-1673125"></a>

## boost::interprocess::usduration::get_microsecs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 56 · function

```
boost::uint64_t boost::interprocess::usduration::get_microsecs() const
```

AST · строки 56–57

```
57 Возвращает m_microsecs
```

<a id="sym-1673126"></a>

## boost::interprocess::usduration::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 59 · function

```
bool boost::interprocess::usduration::operator <(const usduration & other) const
```

Результат определяет оператор < для левого операнда m_microsecs и правого операнда other.m_microsecs.

AST · строки 59–60

```
60 Возвращает m_microsecs < other.m_microsecs
```

<a id="sym-1673127"></a>

## boost::interprocess::usduration::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 62 · function

```
bool boost::interprocess::usduration::operator >(const usduration & other) const
```

Результат определяет оператор > для левого операнда m_microsecs и правого операнда other.m_microsecs.

AST · строки 62–63

```
63 Возвращает m_microsecs > other.m_microsecs
```

<a id="sym-1673128"></a>

## boost::interprocess::usduration::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 65 · function

```
bool boost::interprocess::usduration::operator <=(const usduration & other) const
```

Результат определяет оператор <= для левого операнда m_microsecs и правого операнда other.m_microsecs.

AST · строки 65–66

```
66 Возвращает m_microsecs <= other.m_microsecs
```

<a id="sym-1673129"></a>

## boost::interprocess::usduration::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 68 · function

```
bool boost::interprocess::usduration::operator >=(const usduration & other) const
```

Результат определяет оператор >= для левого операнда m_microsecs и правого операнда other.m_microsecs.

AST · строки 68–69

```
69 Возвращает m_microsecs >= other.m_microsecs
```

<a id="sym-1673130"></a>

## boost::interprocess::ustime::ustime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 80 · function

```
boost::interprocess::ustime::ustime(boost::uint64_t microsecs=0u)
```

AST · строки 80–82

```
81 Инициализирует — : m_microsecs(microsecs)
82 Пустое тело функции.
```

<a id="sym-1673131"></a>

## boost::interprocess::ustime::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 84 · function

```
ustime & boost::interprocess::ustime::operator +=(const usduration & other)
```

Границы Ctags · строки 84–85

```
85 Обновляет m_microsecs операцией += с other.m_microsecs
85 Возвращает *this
```

<a id="sym-1673132"></a>

## boost::interprocess::ustime::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 87 · function

```
ustime boost::interprocess::ustime::operator +(const usduration & other)
```

AST · строки 87–88

```
88 Объявляет — ustime r(*this);
88 Обновляет r операцией += с other
88 Возвращает r
```

<a id="sym-1673133"></a>

## boost::interprocess::ustime::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 90 · function

```
ustime & boost::interprocess::ustime::operator -=(const usduration & other)
```

Границы Ctags · строки 90–91

```
91 Обновляет m_microsecs операцией -= с other.m_microsecs
91 Возвращает *this
```

<a id="sym-1673134"></a>

## boost::interprocess::ustime::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 93 · function

```
ustime boost::interprocess::ustime::operator -(const usduration & other)
```

AST · строки 93–94

```
94 Объявляет — ustime r(*this);
94 Обновляет r операцией -= с other
94 Возвращает r
```

<a id="sym-1673135"></a>

## boost::interprocess::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 96 · function

```
usduration boost::interprocess::operator -(const ustime & l,const ustime & r)
```

Возвращает результат usduration с аргументами l.m_microsecs - r.m_microsecs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–97

```
97 Возвращает usduration(l.m_microsecs - r.m_microsecs)
```

<a id="sym-1673136"></a>

## boost::interprocess::ustime::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 99 · function

```
bool boost::interprocess::ustime::operator <(const ustime & other) const
```

Результат определяет оператор < для левого операнда m_microsecs и правого операнда other.m_microsecs.

AST · строки 99–100

```
100 Возвращает m_microsecs < other.m_microsecs
```

<a id="sym-1673137"></a>

## boost::interprocess::ustime::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 102 · function

```
bool boost::interprocess::ustime::operator >(const ustime & other) const
```

Результат определяет оператор > для левого операнда m_microsecs и правого операнда other.m_microsecs.

AST · строки 102–103

```
103 Возвращает m_microsecs > other.m_microsecs
```

<a id="sym-1673138"></a>

## boost::interprocess::ustime::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 105 · function

```
bool boost::interprocess::ustime::operator <=(const ustime & other) const
```

Результат определяет оператор <= для левого операнда m_microsecs и правого операнда other.m_microsecs.

AST · строки 105–106

```
106 Возвращает m_microsecs <= other.m_microsecs
```

<a id="sym-1673139"></a>

## boost::interprocess::ustime::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 108 · function

```
bool boost::interprocess::ustime::operator >=(const ustime & other) const
```

Результат определяет оператор >= для левого операнда m_microsecs и правого операнда other.m_microsecs.

AST · строки 108–109

```
109 Возвращает m_microsecs >= other.m_microsecs
```

<a id="sym-1673140"></a>

## boost::interprocess::ustime::get_microsecs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 113 · function

```
boost::uint64_t boost::interprocess::ustime::get_microsecs() const
```

AST · строки 113–114

```
114 Возвращает m_microsecs
```

<a id="sym-1673141"></a>

## boost::interprocess::usduration_from_seconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 122 · function

```
usduration boost::interprocess::usduration_from_seconds(boost::uint64_t sec)
```

AST · строки 122–123

```
123 Возвращает usduration(sec*uint64_t(1000000u))
```

<a id="sym-1673142"></a>

## boost::interprocess::usduration_from_milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 127 · function

```
usduration boost::interprocess::usduration_from_milliseconds(boost::uint64_t millisec)
```

Возвращает результат usduration с аргументами millisec*1000u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–128

```
128 Возвращает usduration(millisec*1000u)
```

<a id="sym-1673143"></a>

## boost::interprocess::ustime_delay_milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 132 · function

```
ustime boost::interprocess::ustime_delay_milliseconds(unsigned msecs)
```

AST · строки 132–135

```
134 Возвращает ustime(ipcdetail::universal_time_u64_us()) + usduration(msecs*1000u)
```

<a id="sym-1673144"></a>

## boost::interprocess::ipcdetail::microsec_clock::universal_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 147 · function

```
ustime boost::interprocess::ipcdetail::microsec_clock::universal_time()
```

AST · строки 147–148

```
148 Возвращает ustime(universal_time_u64_us())
```

<a id="sym-1673145"></a>

## boost::interprocess::ipcdetail::duration_to_usduration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 154 · function

```
usduration boost::interprocess::ipcdetail::duration_to_usduration(const Duration & d,typename enable_if_ptime_duration<Duration>::type * =0)
```

AST · строки 154–157

```
156 Возвращает usduration(static_cast<boost::uint64_t>(d.total_microseconds()))
```

<a id="sym-1673146"></a>

## boost::interprocess::ipcdetail::duration_to_usduration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 160 · function

```
usduration boost::interprocess::ipcdetail::duration_to_usduration(const Duration & d,typename enable_if_duration<Duration>::type * =0)
```

AST · строки 160–164

```
162 Объявляет — const double factor = double(Duration::period::num)*1000000.0/double(Duration::period::den);
163 Возвращает usduration(static_cast<boost::uint64_t>(double(d.count())*factor))
```

<a id="sym-1673147"></a>

## boost::interprocess::ipcdetail::duration_to_usduration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 166 · function

```
usduration boost::interprocess::ipcdetail::duration_to_usduration(const usduration & d)
```

AST · строки 166–169

```
168 Возвращает d
```

<a id="sym-1673148"></a>

## boost::interprocess::ipcdetail::duration_to_ustime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/timed_utils.hpp, строка 174 · function

```
ustime boost::interprocess::ipcdetail::duration_to_ustime(const Duration & d)
```

AST · строки 174–177

```
176 Возвращает microsec_clock<ustime>::universal_time() + (duration_to_usduration)(d)
```

<a id="sym-1673149"></a>

## boost::interprocess::windows_shared_memory::windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 76 · function

```
boost::interprocess::windows_shared_memory::windows_shared_memory(create_only_t,const char * name,mode_t mode,std::size_t size,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoCreate, name, mode, size, perm. Сам вызов записан как отдельная инструкция.

AST · строки 76–77

```
77 Вызывает this->priv_open_or_create(ipcdetail::DoCreate, name, mode, size, perm)
```

<a id="sym-1673150"></a>

## boost::interprocess::windows_shared_memory::windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 82 · function

```
boost::interprocess::windows_shared_memory::windows_shared_memory(open_or_create_t,const char * name,mode_t mode,std::size_t size,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoOpenOrCreate, name, mode, size, perm. Сам вызов записан как отдельная инструкция.

AST · строки 82–83

```
83 Вызывает this->priv_open_or_create(ipcdetail::DoOpenOrCreate, name, mode, size, perm)
```

<a id="sym-1673151"></a>

## boost::interprocess::windows_shared_memory::windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 87 · function

```
boost::interprocess::windows_shared_memory::windows_shared_memory(open_only_t,const char * name,mode_t mode)
```

AST · строки 87–88

```
88 Вызывает this->priv_open_or_create(ipcdetail::DoOpen, name, mode, 0, permissions())
```

<a id="sym-1673152"></a>

## boost::interprocess::windows_shared_memory::windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 93 · function

```
boost::interprocess::windows_shared_memory::windows_shared_memory(create_only_t,const wchar_t * name,mode_t mode,std::size_t size,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoCreate, name, mode, size, perm. Сам вызов записан как отдельная инструкция.

AST · строки 93–94

```
94 Вызывает this->priv_open_or_create(ipcdetail::DoCreate, name, mode, size, perm)
```

<a id="sym-1673153"></a>

## boost::interprocess::windows_shared_memory::windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 99 · function

```
boost::interprocess::windows_shared_memory::windows_shared_memory(open_or_create_t,const wchar_t * name,mode_t mode,std::size_t size,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoOpenOrCreate, name, mode, size, perm. Сам вызов записан как отдельная инструкция.

AST · строки 99–100

```
100 Вызывает this->priv_open_or_create(ipcdetail::DoOpenOrCreate, name, mode, size, perm)
```

<a id="sym-1673154"></a>

## boost::interprocess::windows_shared_memory::windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 104 · function

```
boost::interprocess::windows_shared_memory::windows_shared_memory(open_only_t,const wchar_t * name,mode_t mode)
```

AST · строки 104–105

```
105 Вызывает this->priv_open_or_create(ipcdetail::DoOpen, name, mode, 0, permissions())
```

<a id="sym-1673155"></a>

## boost::interprocess::windows_shared_memory::windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 110 · function

```
boost::interprocess::windows_shared_memory::windows_shared_memory(BOOST_RV_REF (windows_shared_memory)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 110–112

```
112 Вызывает this->swap(moved)
```

<a id="sym-1673156"></a>

## boost::interprocess::windows_shared_memory::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 117 · function

```
windows_shared_memory & boost::interprocess::windows_shared_memory::operator =(BOOST_RV_REF (windows_shared_memory)moved)
```

Границы Ctags · строки 117–122

```
119 Объявляет — windows_shared_memory tmp(boost::move(moved));
120 Вызывает this->swap(tmp)
121 Возвращает *this
```

<a id="sym-1673157"></a>

## boost::interprocess::windows_shared_memory::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 125 · prototype

```
void boost::interprocess::windows_shared_memory::swap(windows_shared_memory & other)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673168)

Комментарий исходника

```
!Swaps to shared_memory_objects. Does not throw
```

<a id="sym-1673158"></a>

## boost::interprocess::windows_shared_memory::~windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 131 · prototype

```
boost::interprocess::windows_shared_memory::~windows_shared_memory()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673166)

Комментарий исходника

```
!Destroys *this. All mapped regions are still valid after
!destruction. When all mapped regions and windows_shared_memory
!objects referring the shared memory are destroyed, the
!operating system will destroy the shared memory.
```

<a id="sym-1673159"></a>

## boost::interprocess::windows_shared_memory::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 134 · prototype

```
const char * boost::interprocess::windows_shared_memory::get_name() const
```

[Разбор связанной реализации](symbols-1674.md#sym-1673167)

Комментарий исходника

```
!Returns the name of the shared memory.
```

<a id="sym-1673160"></a>

## boost::interprocess::windows_shared_memory::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 137 · prototype

```
mode_t boost::interprocess::windows_shared_memory::get_mode() const
```

[Разбор связанной реализации](symbols-1674.md#sym-1673170)

Комментарий исходника

```
!Returns access mode
```

<a id="sym-1673161"></a>

## boost::interprocess::windows_shared_memory::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 140 · prototype

```
mapping_handle_t boost::interprocess::windows_shared_memory::get_mapping_handle() const
```

[Разбор связанной реализации](symbols-1674.md#sym-1673169)

Комментарий исходника

```
!Returns the mapping handle. Never throws
```

<a id="sym-1673162"></a>

## boost::interprocess::windows_shared_memory::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 144 · prototype

```
offset_t boost::interprocess::windows_shared_memory::get_size() const
```

[Разбор связанной реализации](symbols-1674.md#sym-1673171)

Комментарий исходника

```
!Returns the size of the windows shared memory. It will be a 4K rounded
!size of the "size" passed in the constructor.
```

<a id="sym-1673163"></a>

## boost::interprocess::windows_shared_memory::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 150 · prototype

```
void boost::interprocess::windows_shared_memory::priv_close()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673173)

Комментарий исходника

```
!Closes a previously opened file mapping. Never throws.
```

<a id="sym-1673164"></a>

## boost::interprocess::windows_shared_memory::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 154 · prototype

```
bool boost::interprocess::windows_shared_memory::priv_open_or_create(ipcdetail::create_enum_t type,const CharT * filename,mode_t mode,std::size_t size,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1674.md#sym-1673172)

Комментарий исходника

```
!Closes a previously opened file mapping. Never throws.
```

<a id="sym-1673165"></a>

## boost::interprocess::windows_shared_memory::windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 164 · function

```
boost::interprocess::windows_shared_memory::windows_shared_memory()
```

AST · строки 164–166

```
165 Инициализирует — : m_handle(0), m_mode(), m_name()
166 Пустое тело функции.
```

<a id="sym-1673166"></a>

## boost::interprocess::windows_shared_memory::~windows_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 168 · function

```
boost::interprocess::windows_shared_memory::~windows_shared_memory()
```

Передаёт управление this->priv_close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–169

```
169 Вызывает this->priv_close()
```

<a id="sym-1673167"></a>

## boost::interprocess::windows_shared_memory::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 171 · function

```
const char * boost::interprocess::windows_shared_memory::get_name() const
```

Возвращает результат m_name.getn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–172

```
172 Возвращает m_name.getn()
```

<a id="sym-1673168"></a>

## boost::interprocess::windows_shared_memory::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 174 · function

```
void boost::interprocess::windows_shared_memory::swap(windows_shared_memory & other)
```

AST · строки 174–179

```
176 Вызывает (simple_swap)(m_handle, other.m_handle)
177 Вызывает (simple_swap)(m_mode, other.m_mode)
178 Вызывает m_name.swap(other.m_name)
```

<a id="sym-1673169"></a>

## boost::interprocess::windows_shared_memory::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 181 · function

```
mapping_handle_t boost::interprocess::windows_shared_memory::get_mapping_handle() const
```

AST · строки 181–182

```
182 Объявляет — mapping_handle_t mhnd = { m_handle, true};
182 Возвращает mhnd
```

<a id="sym-1673170"></a>

## boost::interprocess::windows_shared_memory::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 184 · function

```
mode_t boost::interprocess::windows_shared_memory::get_mode() const
```

AST · строки 184–185

```
185 Возвращает m_mode
```

<a id="sym-1673171"></a>

## boost::interprocess::windows_shared_memory::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 187 · function

```
offset_t boost::interprocess::windows_shared_memory::get_size() const
```

AST · строки 187–191

```
189 Объявляет — offset_t size;
190 Возвращает (m_handle && winapi::get_file_mapping_size(m_handle, size)) ? size : 0
```

<a id="sym-1673172"></a>

## boost::interprocess::windows_shared_memory::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 194 · function

```
bool boost::interprocess::windows_shared_memory::priv_open_or_create(ipcdetail::create_enum_t type,const CharT * filename,mode_t mode,std::size_t size,const permissions & perm)
```

AST · строки 194–260

```
197 Если (filename)
198   Записывает в m_name значение filename
200 Иначе
201   Записывает в m_name значение ""
204 Объявляет — unsigned long protection = 0;
205 Объявляет — unsigned long map_access = 0;
207 Выбор ветви — switch(mode)
213   Ветка read_only
214     Обновляет protection операцией |= с winapi::page_readonly
215     Обновляет map_access операцией |= с winapi::file_map_read | winapi::section_query
216     Выходит из ближайшего цикла или switch — break;
217   Ветка read_write
218     Обновляет protection операцией |= с winapi::page_readwrite
219     Обновляет map_access операцией |= с winapi::file_map_write | winapi::section_query
220     Выходит из ближайшего цикла или switch — break;
221   Ветка copy_on_write
222     Обновляет protection операцией |= с winapi::page_writecopy
223     Обновляет map_access операцией |= с winapi::file_map_copy
224     Выходит из ближайшего цикла или switch — break;
225   Ветка default
227     Объявляет — error_info err(mode_error);
228     Выбрасывает исключение — throw interprocess_exception(err);
230     Выходит из ближайшего цикла или switch — break;
233 Выбор ветви — switch(type)
234   Ветка ipcdetail::DoOpen
235     Записывает в m_handle значение winapi::open_file_mapping(map_access, filename)
236     Выходит из ближайшего цикла или switch — break;
237   Ветка ipcdetail::DoCreate
238   Ветка ipcdetail::DoOpenOrCreate
240     Записывает в m_handle значение winapi::create_file_mapping ( winapi::invalid_handle_value, protection, size, filename , (winapi::interprocess_security_attributes*)perm.get_permissions())
244     Выходит из ближайшего цикла или switch — break;
245   Ветка default
247     Объявляет — error_info err = other_error;
248     Выбрасывает исключение — throw interprocess_exception(err);
252 Если (!m_handle || (type == ipcdetail::DoCreate && winapi::get_last_error() == winapi::error_already_exists))
253   Объявляет — error_info err = system_error_code();
254   Вызывает this->priv_close()
255   Выбрасывает исключение — throw interprocess_exception(err);
258 Записывает в m_mode значение mode
259 Возвращает true
```

<a id="sym-1673173"></a>

## boost::interprocess::windows_shared_memory::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/windows_shared_memory.hpp, строка 262 · function

```
void boost::interprocess::windows_shared_memory::priv_close()
```

AST · строки 262–268

```
264 Если (m_handle)
265   Вызывает winapi::close_handle(m_handle)
266   Записывает в m_handle значение 0
```

<a id="sym-1673174"></a>

## boost::interprocess::xsi_key::xsi_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_key.hpp, строка 58 · function

```
boost::interprocess::xsi_key::xsi_key()
```

AST · строки 58–60

```
59 Инициализирует — : m_key(IPC_PRIVATE)
60 Пустое тело функции.
```

<a id="sym-1673175"></a>

## boost::interprocess::xsi_key::xsi_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_key.hpp, строка 63 · function

```
boost::interprocess::xsi_key::xsi_key(key_t key)
```

AST · строки 63–65

```
64 Инициализирует — : m_key(key)
65 Пустое тело функции.
```

<a id="sym-1673176"></a>

## boost::interprocess::xsi_key::xsi_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_key.hpp, строка 70 · function

```
boost::interprocess::xsi_key::xsi_key(const char * path,boost::uint8_t id)
```

AST · строки 70–84

```
72 Объявляет — key_t key;
73 Если (path)
74   Записывает в key значение ::ftok(path, id)
75   Если (((key_t)-1) == key)
76     Объявляет — error_info err = system_error_code();
77     Выбрасывает исключение — throw interprocess_exception(err);
80 Иначе
81   Записывает в key значение IPC_PRIVATE
83 Записывает в m_key значение key
```

<a id="sym-1673177"></a>

## boost::interprocess::xsi_key::get_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_key.hpp, строка 87 · function

```
key_t boost::interprocess::xsi_key::get_key() const
```

AST · строки 87–88

```
88 Возвращает m_key
```

<a id="sym-1673178"></a>

## boost::interprocess::xsi_shared_memory::xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 76 · function

```
boost::interprocess::xsi_shared_memory::xsi_shared_memory(open_only_t,int shmid)
```

AST · строки 76–78

```
77 Инициализирует — : m_shmid (shmid)
78 Пустое тело функции.
```

<a id="sym-1673179"></a>

## boost::interprocess::xsi_shared_memory::xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 82 · function

```
boost::interprocess::xsi_shared_memory::xsi_shared_memory(create_only_t,const xsi_key & key,std::size_t size,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoCreate, key, perm, size. Сам вызов записан как отдельная инструкция.

AST · строки 82–83

```
83 Вызывает this->priv_open_or_create(ipcdetail::DoCreate, key, perm, size)
```

<a id="sym-1673180"></a>

## boost::interprocess::xsi_shared_memory::xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 87 · function

```
boost::interprocess::xsi_shared_memory::xsi_shared_memory(open_or_create_t,const xsi_key & key,std::size_t size,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoOpenOrCreate, key, perm, size. Сам вызов записан как отдельная инструкция.

AST · строки 87–88

```
88 Вызывает this->priv_open_or_create(ipcdetail::DoOpenOrCreate, key, perm, size)
```

<a id="sym-1673181"></a>

## boost::interprocess::xsi_shared_memory::xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 92 · function

```
boost::interprocess::xsi_shared_memory::xsi_shared_memory(open_only_t,const xsi_key & key)
```

AST · строки 92–93

```
93 Вызывает this->priv_open_or_create(ipcdetail::DoOpen, key, permissions(), 0)
```

<a id="sym-1673182"></a>

## boost::interprocess::xsi_shared_memory::xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 98 · function

```
boost::interprocess::xsi_shared_memory::xsi_shared_memory(BOOST_RV_REF (xsi_shared_memory)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 98–100

```
100 Вызывает this->swap(moved)
```

<a id="sym-1673183"></a>

## boost::interprocess::xsi_shared_memory::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 105 · function

```
xsi_shared_memory & boost::interprocess::xsi_shared_memory::operator =(BOOST_RV_REF (xsi_shared_memory)moved)
```

Границы Ctags · строки 105–110

```
107 Объявляет — xsi_shared_memory tmp(boost::move(moved));
108 Вызывает this->swap(tmp)
109 Возвращает *this
```

<a id="sym-1673184"></a>

## boost::interprocess::xsi_shared_memory::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 113 · prototype

```
void boost::interprocess::xsi_shared_memory::swap(xsi_shared_memory & other)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673193)

Комментарий исходника

```
!Swaps two xsi_shared_memorys. Does not throw
```

<a id="sym-1673185"></a>

## boost::interprocess::xsi_shared_memory::~xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 117 · prototype

```
boost::interprocess::xsi_shared_memory::~xsi_shared_memory()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673191)

Комментарий исходника

```
!Destroys *this. The shared memory won't be destroyed, just
!this connection to it. Use remove() to destroy the shared memory.
```

<a id="sym-1673186"></a>

## boost::interprocess::xsi_shared_memory::get_shmid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 121 · prototype

```
int boost::interprocess::xsi_shared_memory::get_shmid() const
```

[Разбор связанной реализации](symbols-1674.md#sym-1673192)

Комментарий исходника

```
!Returns the shared memory ID that
!identifies the shared memory
```

<a id="sym-1673187"></a>

## boost::interprocess::xsi_shared_memory::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 125 · prototype

```
mapping_handle_t boost::interprocess::xsi_shared_memory::get_mapping_handle() const
```

[Разбор связанной реализации](symbols-1674.md#sym-1673194)

Комментарий исходника

```
!Returns the mapping handle.
!Never throws
```

<a id="sym-1673188"></a>

## boost::interprocess::xsi_shared_memory::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 130 · prototype

```
bool boost::interprocess::xsi_shared_memory::remove(int shmid)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673196)

Комментарий исходника

```
!Erases the XSI shared memory object identified by shmid
!from the system.
!Returns false on error. Never throws
```

<a id="sym-1673189"></a>

## boost::interprocess::xsi_shared_memory::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 136 · prototype

```
bool boost::interprocess::xsi_shared_memory::priv_open_or_create(ipcdetail::create_enum_t type,const xsi_key & key,const permissions & perm,std::size_t size)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673195)

Комментарий исходника

```
!Closes a previously opened file mapping. Never throws.
```

<a id="sym-1673190"></a>

## boost::interprocess::xsi_shared_memory::xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 146 · function

```
boost::interprocess::xsi_shared_memory::xsi_shared_memory()
```

AST · строки 146–148

```
147 Инициализирует — : m_shmid(-1)
148 Пустое тело функции.
```

<a id="sym-1673191"></a>

## boost::interprocess::xsi_shared_memory::~xsi_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 150 · function

```
boost::interprocess::xsi_shared_memory::~xsi_shared_memory()
```

AST · строки 150–151

```
151 Пустое тело функции.
```

<a id="sym-1673192"></a>

## boost::interprocess::xsi_shared_memory::get_shmid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 153 · function

```
int boost::interprocess::xsi_shared_memory::get_shmid() const
```

AST · строки 153–154

```
154 Возвращает m_shmid
```

<a id="sym-1673193"></a>

## boost::interprocess::xsi_shared_memory::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 156 · function

```
void boost::interprocess::xsi_shared_memory::swap(xsi_shared_memory & other)
```

AST · строки 156–159

```
158 Вызывает (simple_swap)(m_shmid, other.m_shmid)
```

<a id="sym-1673194"></a>

## boost::interprocess::xsi_shared_memory::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 161 · function

```
mapping_handle_t boost::interprocess::xsi_shared_memory::get_mapping_handle() const
```

AST · строки 161–162

```
162 Объявляет — mapping_handle_t mhnd = { m_shmid, true};
162 Возвращает mhnd
```

<a id="sym-1673195"></a>

## boost::interprocess::xsi_shared_memory::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 164 · function

```
bool boost::interprocess::xsi_shared_memory::priv_open_or_create(ipcdetail::create_enum_t type,const xsi_key & key,const permissions & permissions,std::size_t size)
```

AST · строки 164–203

```
167 Объявляет — int perm = (int)permissions.get_permissions();
168 Обновляет perm операцией &= с 0x01FF
169 Объявляет — int shmflg = perm;
171 Выбор ветви — switch(type)
172   Ветка ipcdetail::DoOpen
173     Обновляет shmflg операцией |= с 0
174     Выходит из ближайшего цикла или switch — break;
175   Ветка ipcdetail::DoCreate
176     Обновляет shmflg операцией |= с IPC_CREAT | IPC_EXCL
177     Выходит из ближайшего цикла или switch — break;
178   Ветка ipcdetail::DoOpenOrCreate
179     Обновляет shmflg операцией |= с IPC_CREAT
180     Выходит из ближайшего цикла или switch — break;
181   Ветка default
183     Объявляет — error_info err = other_error;
184     Выбрасывает исключение — throw interprocess_exception(err);
188 Объявляет — int ret = ::shmget(key.get_key(), size, shmflg);
189 Объявляет — int shmid = ret;
190 Если ((type == ipcdetail::DoOpen) && (-1 != ret))
192   Объявляет — ::shmid_ds xsi_ds;
193   Записывает в ret значение ::shmctl(ret, IPC_STAT, &xsi_ds)
194   Записывает в size значение xsi_ds.shm_segsz
196 Если (-1 == ret)
197   Объявляет — error_info err = system_error_code();
198   Выбрасывает исключение — throw interprocess_exception(err);
201 Записывает в m_shmid значение shmid
202 Возвращает true
```

<a id="sym-1673196"></a>

## boost::interprocess::xsi_shared_memory::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/xsi_shared_memory.hpp, строка 205 · function

```
bool boost::interprocess::xsi_shared_memory::remove(int shmid)
```

AST · строки 205–206

```
206 Возвращает -1 != ::shmctl(shmid, IPC_RMID, 0)
```

<a id="sym-1673197"></a>

## boost::intrusive::any_base_hook::any_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/any_hook.hpp, строка 96 · prototype

```
boost::intrusive::any_base_hook::any_base_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is or \c safe_link
!   initializes the node to an unlinked state.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673198"></a>

## boost::intrusive::any_base_hook::any_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/any_hook.hpp, строка 107 · prototype

```
boost::intrusive::any_base_hook::any_base_hook(const any_base_hook &)
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is or \c safe_link
!   initializes the node to an unlinked state. The argument is ignored.
!
! <b>Throws</b>: Nothing.
!
! <b>Rationale</b>: Providing a copy-constructor
!   makes classes using the hook STL-compliant without forcing the
!   user to do some additional work. \c swap can be used to emulate
!   move-semantics.
```

<a id="sym-1673199"></a>

## boost::intrusive::any_base_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/any_hook.hpp, строка 117 · prototype

```
any_base_hook & boost::intrusive::any_base_hook::operator =(const any_base_hook &)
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

<a id="sym-1673200"></a>

## boost::intrusive::any_base_hook::~any_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/any_hook.hpp, строка 124 · prototype

```
boost::intrusive::any_base_hook::~any_base_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c normal_link, the destructor does
!   nothing (ie. no code is generated). If link_mode is \c safe_link and the
!   object is stored in a container an assertion is raised.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673201"></a>

## boost::intrusive::any_base_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/any_hook.hpp, строка 133 · prototype

```
bool boost::intrusive::any_base_hook::is_linked() const
```

Комментарий исходника

```
! <b>Precondition</b>: link_mode must be \c safe_link.
!
! <b>Returns</b>: true, if the node belongs to a container, false
!   otherwise. This function can be used to test whether \c container::iterator_to
!   will return a valid iterator.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1673202"></a>

## boost::intrusive::any_member_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/any_hook.hpp, строка 218 · prototype

```
any_member_hook & boost::intrusive::any_member_hook::operator =(const any_member_hook &)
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

<a id="sym-1673203"></a>

## boost::intrusive::any_member_hook::~any_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/any_hook.hpp, строка 225 · prototype

```
boost::intrusive::any_member_hook::~any_member_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c normal_link, the destructor does
!   nothing (ie. no code is generated). If link_mode is \c safe_link and the
!   object is stored in a container an assertion is raised.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673204"></a>

## boost::intrusive::any_member_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/any_hook.hpp, строка 234 · prototype

```
bool boost::intrusive::any_member_hook::is_linked() const
```

Комментарий исходника

```
! <b>Precondition</b>: link_mode must be \c safe_link.
!
! <b>Returns</b>: true, if the node belongs to a container, false
!   otherwise. This function can be used to test whether \c container::iterator_to
!   will return a valid iterator.
!
! <b>Complexity</b>: Constant
```

<a id="sym-1673205"></a>

## boost::intrusive::avl_set_impl::avl_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 90 · function

```
boost::intrusive::avl_set_impl::avl_set_impl()
```

AST · строки 90–92

```
91 Инициализирует — : tree_type()
92 Пустое тело функции.
```

<a id="sym-1673206"></a>

## boost::intrusive::avl_set_impl::avl_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 95 · function

```
boost::intrusive::avl_set_impl::avl_set_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 95–97

```
96 Инициализирует — : tree_type(cmp, v_traits)
97 Пустое тело функции.
```

<a id="sym-1673207"></a>

## boost::intrusive::avl_set_impl::avl_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 101 · function

```
boost::intrusive::avl_set_impl::avl_set_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 101–105

```
104 Инициализирует — : tree_type(true, b, e, cmp, v_traits)
105 Пустое тело функции.
```

<a id="sym-1673208"></a>

## boost::intrusive::avl_set_impl::avl_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 108 · function

```
boost::intrusive::avl_set_impl::avl_set_impl(BOOST_RV_REF (avl_set_impl)x)
```

Границы Ctags · строки 108–110

```
110 Пустое тело функции.
```

<a id="sym-1673209"></a>

## boost::intrusive::avl_set_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 113 · function

```
avl_set_impl & boost::intrusive::avl_set_impl::operator =(BOOST_RV_REF (avl_set_impl)x)
```

Границы Ctags · строки 113–114

```
114 Возвращает static_cast<avl_set_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1673210"></a>

## boost::intrusive::avl_set_impl::~avl_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 119 · prototype

```
boost::intrusive::avl_set_impl::~avl_set_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::~avltree()
```

<a id="sym-1673211"></a>

## boost::intrusive::avl_set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 122 · prototype

```
iterator boost::intrusive::avl_set_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::begin()
```

<a id="sym-1673212"></a>

## boost::intrusive::avl_set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 125 · prototype

```
const_iterator boost::intrusive::avl_set_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::begin()const
```

<a id="sym-1673213"></a>

## boost::intrusive::avl_set_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 128 · prototype

```
const_iterator boost::intrusive::avl_set_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::cbegin()const
```

<a id="sym-1673214"></a>

## boost::intrusive::avl_set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 131 · prototype

```
iterator boost::intrusive::avl_set_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::end()
```

<a id="sym-1673215"></a>

## boost::intrusive::avl_set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 134 · prototype

```
const_iterator boost::intrusive::avl_set_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::end()const
```

<a id="sym-1673216"></a>

## boost::intrusive::avl_set_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 137 · prototype

```
const_iterator boost::intrusive::avl_set_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::cend()const
```

<a id="sym-1673217"></a>

## boost::intrusive::avl_set_impl::avlegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 140 · prototype

```
reverse_iterator boost::intrusive::avl_set_impl::avlegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::begin()
```

<a id="sym-1673218"></a>

## boost::intrusive::avl_set_impl::avlegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 143 · prototype

```
const_reverse_iterator boost::intrusive::avl_set_impl::avlegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::begin()const
```

<a id="sym-1673219"></a>

## boost::intrusive::avl_set_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 146 · prototype

```
const_reverse_iterator boost::intrusive::avl_set_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::crbegin()const
```

<a id="sym-1673220"></a>

## boost::intrusive::avl_set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 149 · prototype

```
reverse_iterator boost::intrusive::avl_set_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::rend()
```

<a id="sym-1673221"></a>

## boost::intrusive::avl_set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 152 · prototype

```
const_reverse_iterator boost::intrusive::avl_set_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::rend()const
```

<a id="sym-1673222"></a>

## boost::intrusive::avl_set_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 155 · prototype

```
const_reverse_iterator boost::intrusive::avl_set_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::crend()const
```

<a id="sym-1673223"></a>

## boost::intrusive::avl_set_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 158 · prototype

```
iterator boost::intrusive::avl_set_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::root()
```

<a id="sym-1673224"></a>

## boost::intrusive::avl_set_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 161 · prototype

```
const_iterator boost::intrusive::avl_set_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::root()const
```

<a id="sym-1673225"></a>

## boost::intrusive::avl_set_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 164 · prototype

```
const_iterator boost::intrusive::avl_set_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::croot()const
```

<a id="sym-1673226"></a>

## boost::intrusive::avl_set_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 167 · prototype

```
avl_set_impl & boost::intrusive::avl_set_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::container_from_end_iterator(iterator)
```

<a id="sym-1673227"></a>

## boost::intrusive::avl_set_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 170 · prototype

```
const avl_set_impl & boost::intrusive::avl_set_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::container_from_end_iterator(const_iterator)
```

<a id="sym-1673228"></a>

## boost::intrusive::avl_set_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 173 · prototype

```
avl_set_impl & boost::intrusive::avl_set_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::container_from_iterator(iterator)
```

<a id="sym-1673229"></a>

## boost::intrusive::avl_set_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 176 · prototype

```
const avl_set_impl & boost::intrusive::avl_set_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::container_from_iterator(const_iterator)
```

<a id="sym-1673230"></a>

## boost::intrusive::avl_set_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 179 · prototype

```
key_compare boost::intrusive::avl_set_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::key_comp()const
```

<a id="sym-1673231"></a>

## boost::intrusive::avl_set_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 182 · prototype

```
value_compare boost::intrusive::avl_set_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::value_comp()const
```

<a id="sym-1673232"></a>

## boost::intrusive::avl_set_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 185 · prototype

```
bool boost::intrusive::avl_set_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::empty()const
```

<a id="sym-1673233"></a>

## boost::intrusive::avl_set_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 188 · prototype

```
size_type boost::intrusive::avl_set_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::size()const
```

<a id="sym-1673234"></a>

## boost::intrusive::avl_set_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 191 · prototype

```
void boost::intrusive::avl_set_impl::swap(avl_set_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::swap
```

<a id="sym-1673235"></a>

## boost::intrusive::avl_set_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 195 · prototype

```
void boost::intrusive::avl_set_impl::clone_from(const avl_set_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::clone_from(const avltree&,Cloner,Disposer)
```

<a id="sym-1673236"></a>

## boost::intrusive::avl_set_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 205 · function

```
void boost::intrusive::avl_set_impl::clone_from(BOOST_RV_REF (avl_set_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 205–206

```
206 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1673237"></a>

## boost::intrusive::avl_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 209 · function

```
std::pair<iterator,bool> boost::intrusive::avl_set_impl::insert(reference value)
```

Возвращает результат tree_type::insert_unique с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–210

```
210 Возвращает tree_type::insert_unique(value)
```

<a id="sym-1673238"></a>

## boost::intrusive::avl_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 213 · function

```
iterator boost::intrusive::avl_set_impl::insert(const_iterator hint,reference value)
```

Возвращает результат tree_type::insert_unique с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–214

```
214 Возвращает tree_type::insert_unique(hint, value)
```

<a id="sym-1673239"></a>

## boost::intrusive::avl_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 217 · function

```
std::pair<iterator,bool> boost::intrusive::avl_set_impl::insert_check(const key_type & key,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами key, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
219 Возвращает tree_type::insert_unique_check(key, commit_data)
```

<a id="sym-1673240"></a>

## boost::intrusive::avl_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 222 · function

```
std::pair<iterator,bool> boost::intrusive::avl_set_impl::insert_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами hint, key, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
225 Возвращает tree_type::insert_unique_check(hint, key, commit_data)
```

<a id="sym-1673241"></a>

## boost::intrusive::avl_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 229 · function

```
std::pair<iterator,bool> boost::intrusive::avl_set_impl::insert_check(const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами key, comp, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–231

```
231 Возвращает tree_type::insert_unique_check(key, comp, commit_data)
```

<a id="sym-1673242"></a>

## boost::intrusive::avl_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 235 · function

```
std::pair<iterator,bool> boost::intrusive::avl_set_impl::insert_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами hint, key, comp, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
238 Возвращает tree_type::insert_unique_check(hint, key, comp, commit_data)
```

<a id="sym-1673243"></a>

## boost::intrusive::avl_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 242 · function

```
void boost::intrusive::avl_set_impl::insert(Iterator b,Iterator e)
```

Передаёт управление tree_type::insert_unique с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 242–243

```
243 Вызывает tree_type::insert_unique(b, e)
```

<a id="sym-1673244"></a>

## boost::intrusive::avl_set_impl::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 246 · function

```
iterator boost::intrusive::avl_set_impl::insert_commit(reference value,const insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_commit с аргументами value, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–247

```
247 Возвращает tree_type::insert_unique_commit(value, commit_data)
```

<a id="sym-1673245"></a>

## boost::intrusive::avl_set_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 251 · prototype

```
iterator boost::intrusive::avl_set_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::insert_before
```

<a id="sym-1673246"></a>

## boost::intrusive::avl_set_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 254 · prototype

```
void boost::intrusive::avl_set_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::push_back
```

<a id="sym-1673247"></a>

## boost::intrusive::avl_set_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 257 · prototype

```
void boost::intrusive::avl_set_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::push_front
```

<a id="sym-1673248"></a>

## boost::intrusive::avl_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 260 · prototype

```
iterator boost::intrusive::avl_set_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase(const_iterator)
```

<a id="sym-1673249"></a>

## boost::intrusive::avl_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 263 · prototype

```
iterator boost::intrusive::avl_set_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase(const_iterator,const_iterator)
```

<a id="sym-1673250"></a>

## boost::intrusive::avl_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 266 · prototype

```
size_type boost::intrusive::avl_set_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase(const key_type &key)
```

<a id="sym-1673251"></a>

## boost::intrusive::avl_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 270 · prototype

```
size_type boost::intrusive::avl_set_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673252"></a>

## boost::intrusive::avl_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 274 · prototype

```
iterator boost::intrusive::avl_set_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1673253"></a>

## boost::intrusive::avl_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 278 · prototype

```
iterator boost::intrusive::avl_set_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1673254"></a>

## boost::intrusive::avl_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 282 · prototype

```
size_type boost::intrusive::avl_set_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1673255"></a>

## boost::intrusive::avl_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 286 · prototype

```
size_type boost::intrusive::avl_set_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1673256"></a>

## boost::intrusive::avl_set_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 289 · prototype

```
void boost::intrusive::avl_set_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::clear
```

<a id="sym-1673257"></a>

## boost::intrusive::avl_set_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 293 · prototype

```
void boost::intrusive::avl_set_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::clear_and_dispose
```

<a id="sym-1673258"></a>

## boost::intrusive::avl_set_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 298 · function

```
size_type boost::intrusive::avl_set_impl::count(const key_type & key) const
```

AST · строки 298–299

```
299 Возвращает static_cast<size_type>(this->tree_type::find(key) != this->tree_type::cend())
```

<a id="sym-1673259"></a>

## boost::intrusive::avl_set_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 303 · function

```
size_type boost::intrusive::avl_set_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 303–304

```
304 Возвращает static_cast<size_type>(this->tree_type::find(key, comp) != this->tree_type::cend())
```

<a id="sym-1673260"></a>

## boost::intrusive::avl_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 309 · prototype

```
iterator boost::intrusive::avl_set_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::lower_bound(const key_type &)
```

<a id="sym-1673261"></a>

## boost::intrusive::avl_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 313 · prototype

```
iterator boost::intrusive::avl_set_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673262"></a>

## boost::intrusive::avl_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 316 · prototype

```
const_iterator boost::intrusive::avl_set_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::lower_bound(const key_type &)const
```

<a id="sym-1673263"></a>

## boost::intrusive::avl_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 320 · prototype

```
const_iterator boost::intrusive::avl_set_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673264"></a>

## boost::intrusive::avl_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 323 · prototype

```
iterator boost::intrusive::avl_set_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::upper_bound(const key_type &)
```

<a id="sym-1673265"></a>

## boost::intrusive::avl_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 327 · prototype

```
iterator boost::intrusive::avl_set_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673266"></a>

## boost::intrusive::avl_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 330 · prototype

```
const_iterator boost::intrusive::avl_set_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::upper_bound(const key_type &)const
```

<a id="sym-1673267"></a>

## boost::intrusive::avl_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 334 · prototype

```
const_iterator boost::intrusive::avl_set_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673268"></a>

## boost::intrusive::avl_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 337 · prototype

```
iterator boost::intrusive::avl_set_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::find(const key_type &)
```

<a id="sym-1673269"></a>

## boost::intrusive::avl_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 341 · prototype

```
iterator boost::intrusive::avl_set_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673270"></a>

## boost::intrusive::avl_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 344 · prototype

```
const_iterator boost::intrusive::avl_set_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::find(const key_type &)const
```

<a id="sym-1673271"></a>

## boost::intrusive::avl_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 348 · prototype

```
const_iterator boost::intrusive::avl_set_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673272"></a>

## boost::intrusive::avl_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 353 · function

```
std::pair<iterator,iterator> boost::intrusive::avl_set_impl::equal_range(const key_type & key)
```

Возвращает результат this->tree_type::lower_bound_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–354

```
354 Возвращает this->tree_type::lower_bound_range(key)
```

<a id="sym-1673273"></a>

## boost::intrusive::avl_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 358 · function

```
std::pair<iterator,iterator> boost::intrusive::avl_set_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Возвращает результат this->tree_type::equal_range с аргументами key, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–359

```
359 Возвращает this->tree_type::equal_range(key, comp)
```

<a id="sym-1673274"></a>

## boost::intrusive::avl_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 363 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::avl_set_impl::equal_range(const key_type & key) const
```

Возвращает результат this->tree_type::lower_bound_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–364

```
364 Возвращает this->tree_type::lower_bound_range(key)
```

<a id="sym-1673275"></a>

## boost::intrusive::avl_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 369 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::avl_set_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Возвращает результат this->tree_type::equal_range с аргументами key, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–370

```
370 Возвращает this->tree_type::equal_range(key, comp)
```

<a id="sym-1673276"></a>

## boost::intrusive::avl_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 375 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avl_set_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1673277"></a>

## boost::intrusive::avl_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 380 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avl_set_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1673278"></a>

## boost::intrusive::avl_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 385 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avl_set_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673279"></a>

## boost::intrusive::avl_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 389 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avl_set_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1673280"></a>

## boost::intrusive::avl_set_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 393 · prototype

```
iterator boost::intrusive::avl_set_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::s_iterator_to(reference)
```

<a id="sym-1673281"></a>

## boost::intrusive::avl_set_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 396 · prototype

```
const_iterator boost::intrusive::avl_set_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::s_iterator_to(const_reference)
```

<a id="sym-1673282"></a>

## boost::intrusive::avl_set_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 399 · prototype

```
iterator boost::intrusive::avl_set_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::iterator_to(reference)
```

<a id="sym-1673283"></a>

## boost::intrusive::avl_set_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 402 · prototype

```
const_iterator boost::intrusive::avl_set_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::iterator_to(const_reference)const
```

<a id="sym-1673284"></a>

## boost::intrusive::avl_set_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 405 · prototype

```
void boost::intrusive::avl_set_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::init_node(reference)
```

<a id="sym-1673285"></a>

## boost::intrusive::avl_set_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 408 · prototype

```
pointer boost::intrusive::avl_set_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::unlink_leftmost_without_rebalance
```

<a id="sym-1673286"></a>

## boost::intrusive::avl_set_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 411 · prototype

```
void boost::intrusive::avl_set_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::replace_node
```

<a id="sym-1673287"></a>

## boost::intrusive::avl_set_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 414 · prototype

```
void boost::intrusive::avl_set_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::remove_node
```

<a id="sym-1673288"></a>

## boost::intrusive::avl_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 418 · prototype

```
void boost::intrusive::avl_set_impl::merge(avl_set<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::merge_unique
```

<a id="sym-1673289"></a>

## boost::intrusive::avl_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 422 · prototype

```
void boost::intrusive::avl_set_impl::merge(avl_multiset<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::merge_unique
```

<a id="sym-1673290"></a>

## boost::intrusive::avl_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 427 · function

```
void boost::intrusive::avl_set_impl::merge(avl_set_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_unique с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–428

```
428 Возвращает tree_type::merge_unique(source)
```

<a id="sym-1673291"></a>

## boost::intrusive::avl_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 432 · function

```
void boost::intrusive::avl_set_impl::merge(avl_multiset_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_unique с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–433

```
433 Возвращает tree_type::merge_unique(source)
```

<a id="sym-1673292"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 441 · prototype

```
bool boost::intrusive::operator !=(const avl_set_impl<T,Options...> & x,const avl_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673293"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 444 · prototype

```
bool boost::intrusive::operator >(const avl_set_impl<T,Options...> & x,const avl_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673294"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 447 · prototype

```
bool boost::intrusive::operator <=(const avl_set_impl<T,Options...> & x,const avl_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673295"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 450 · prototype

```
bool boost::intrusive::operator >=(const avl_set_impl<T,Options...> & x,const avl_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673296"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 453 · prototype

```
void boost::intrusive::swap(avl_set_impl<T,Options...> & x,avl_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673297"></a>

## boost::intrusive::avl_set::avl_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 527 · function

```
boost::intrusive::avl_set::avl_set()
```

AST · строки 527–529

```
528 Инициализирует — : Base()
529 Пустое тело функции.
```

<a id="sym-1673298"></a>

## boost::intrusive::avl_set::avl_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 531 · function

```
boost::intrusive::avl_set::avl_set(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 531–533

```
532 Инициализирует — : Base(cmp, v_traits)
533 Пустое тело функции.
```

<a id="sym-1673299"></a>

## boost::intrusive::avl_set::avl_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 536 · function

```
boost::intrusive::avl_set::avl_set(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 536–540

```
539 Инициализирует — : Base(b, e, cmp, v_traits)
540 Пустое тело функции.
```

<a id="sym-1673300"></a>

## boost::intrusive::avl_set::avl_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 542 · function

```
boost::intrusive::avl_set::avl_set(BOOST_RV_REF (avl_set)x)
```

AST · строки 542–544

```
543 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
544 Пустое тело функции.
```

<a id="sym-1673301"></a>

## boost::intrusive::avl_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 546 · function

```
avl_set & boost::intrusive::avl_set::operator =(BOOST_RV_REF (avl_set)x)
```

Границы Ctags с фрагментами · строки 546–547

```
547 Возвращает static_cast<avl_set &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1673302"></a>

## boost::intrusive::avl_set::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 550 · function

```
void boost::intrusive::avl_set::clone_from(const avl_set & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 550–551

```
551 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1673303"></a>

## boost::intrusive::avl_set::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 554 · function

```
void boost::intrusive::avl_set::clone_from(BOOST_RV_REF (avl_set)src,Cloner cloner,Disposer disposer)
```

AST · строки 554–555

```
555 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1673304"></a>

## boost::intrusive::avl_set::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 558 · function

```
BOOST_INTRUSIVE_NO_DANGLING avl_set & boost::intrusive::avl_set::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 558–559

```
559 Возвращает static_cast<avl_set &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673305"></a>

## boost::intrusive::avl_set::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 562 · function

```
BOOST_INTRUSIVE_NO_DANGLING const avl_set & boost::intrusive::avl_set::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 562–563

```
563 Возвращает static_cast<const avl_set &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673306"></a>

## boost::intrusive::avl_set::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 566 · function

```
BOOST_INTRUSIVE_NO_DANGLING avl_set & boost::intrusive::avl_set::container_from_iterator(iterator it)
```

Границы Ctags · строки 566–567

```
567 Возвращает static_cast<avl_set &>(Base::container_from_iterator(it))
```

<a id="sym-1673307"></a>

## boost::intrusive::avl_set::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 570 · function

```
BOOST_INTRUSIVE_NO_DANGLING const avl_set & boost::intrusive::avl_set::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 570–571

```
571 Возвращает static_cast<const avl_set &>(Base::container_from_iterator(it))
```

<a id="sym-1673308"></a>

## boost::intrusive::avl_multiset_impl::avl_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 632 · function

```
boost::intrusive::avl_multiset_impl::avl_multiset_impl()
```

AST · строки 632–634

```
633 Инициализирует — : tree_type()
634 Пустое тело функции.
```

<a id="sym-1673309"></a>

## boost::intrusive::avl_multiset_impl::avl_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 637 · function

```
boost::intrusive::avl_multiset_impl::avl_multiset_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 637–639

```
638 Инициализирует — : tree_type(cmp, v_traits)
639 Пустое тело функции.
```

<a id="sym-1673310"></a>

## boost::intrusive::avl_multiset_impl::avl_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 643 · function

```
boost::intrusive::avl_multiset_impl::avl_multiset_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 643–647

```
646 Инициализирует — : tree_type(false, b, e, cmp, v_traits)
647 Пустое тело функции.
```

<a id="sym-1673311"></a>

## boost::intrusive::avl_multiset_impl::avl_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 650 · function

```
boost::intrusive::avl_multiset_impl::avl_multiset_impl(BOOST_RV_REF (avl_multiset_impl)x)
```

Границы Ctags · строки 650–652

```
652 Пустое тело функции.
```

<a id="sym-1673312"></a>

## boost::intrusive::avl_multiset_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 655 · function

```
avl_multiset_impl & boost::intrusive::avl_multiset_impl::operator =(BOOST_RV_REF (avl_multiset_impl)x)
```

Границы Ctags · строки 655–656

```
656 Возвращает static_cast<avl_multiset_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1673313"></a>

## boost::intrusive::avl_multiset_impl::~avl_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 660 · prototype

```
boost::intrusive::avl_multiset_impl::~avl_multiset_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::~avltree()
```

<a id="sym-1673314"></a>

## boost::intrusive::avl_multiset_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 663 · prototype

```
iterator boost::intrusive::avl_multiset_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::begin()
```

<a id="sym-1673315"></a>

## boost::intrusive::avl_multiset_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 666 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::begin()const
```

<a id="sym-1673316"></a>

## boost::intrusive::avl_multiset_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 669 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::cbegin()const
```

<a id="sym-1673317"></a>

## boost::intrusive::avl_multiset_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 672 · prototype

```
iterator boost::intrusive::avl_multiset_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::end()
```

<a id="sym-1673318"></a>

## boost::intrusive::avl_multiset_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 675 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::end()const
```

<a id="sym-1673319"></a>

## boost::intrusive::avl_multiset_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 678 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::cend()const
```

<a id="sym-1673320"></a>

## boost::intrusive::avl_multiset_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 681 · prototype

```
reverse_iterator boost::intrusive::avl_multiset_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::rbegin()
```

<a id="sym-1673321"></a>

## boost::intrusive::avl_multiset_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 684 · prototype

```
const_reverse_iterator boost::intrusive::avl_multiset_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::rbegin()const
```

<a id="sym-1673322"></a>

## boost::intrusive::avl_multiset_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 687 · prototype

```
const_reverse_iterator boost::intrusive::avl_multiset_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::crbegin()const
```

<a id="sym-1673323"></a>

## boost::intrusive::avl_multiset_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 690 · prototype

```
reverse_iterator boost::intrusive::avl_multiset_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::rend()
```

<a id="sym-1673324"></a>

## boost::intrusive::avl_multiset_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 693 · prototype

```
const_reverse_iterator boost::intrusive::avl_multiset_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::rend()const
```

<a id="sym-1673325"></a>

## boost::intrusive::avl_multiset_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 696 · prototype

```
const_reverse_iterator boost::intrusive::avl_multiset_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::crend()const
```

<a id="sym-1673326"></a>

## boost::intrusive::avl_multiset_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 699 · prototype

```
iterator boost::intrusive::avl_multiset_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::root()
```

<a id="sym-1673327"></a>

## boost::intrusive::avl_multiset_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 702 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::root()const
```

<a id="sym-1673328"></a>

## boost::intrusive::avl_multiset_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 705 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::croot()const
```

<a id="sym-1673329"></a>

## boost::intrusive::avl_multiset_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 708 · prototype

```
avl_multiset_impl & boost::intrusive::avl_multiset_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::container_from_end_iterator(iterator)
```

<a id="sym-1673330"></a>

## boost::intrusive::avl_multiset_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 711 · prototype

```
const avl_multiset_impl & boost::intrusive::avl_multiset_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::container_from_end_iterator(const_iterator)
```

<a id="sym-1673331"></a>

## boost::intrusive::avl_multiset_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 714 · prototype

```
avl_multiset_impl & boost::intrusive::avl_multiset_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::container_from_iterator(iterator)
```

<a id="sym-1673332"></a>

## boost::intrusive::avl_multiset_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 717 · prototype

```
const avl_multiset_impl & boost::intrusive::avl_multiset_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::container_from_iterator(const_iterator)
```

<a id="sym-1673333"></a>

## boost::intrusive::avl_multiset_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 720 · prototype

```
key_compare boost::intrusive::avl_multiset_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::key_comp()const
```

<a id="sym-1673334"></a>

## boost::intrusive::avl_multiset_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 723 · prototype

```
value_compare boost::intrusive::avl_multiset_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::value_comp()const
```

<a id="sym-1673335"></a>

## boost::intrusive::avl_multiset_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 726 · prototype

```
bool boost::intrusive::avl_multiset_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::empty()const
```

<a id="sym-1673336"></a>

## boost::intrusive::avl_multiset_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 729 · prototype

```
size_type boost::intrusive::avl_multiset_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::size()const
```

<a id="sym-1673337"></a>

## boost::intrusive::avl_multiset_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 732 · prototype

```
void boost::intrusive::avl_multiset_impl::swap(avl_multiset_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::swap
```

<a id="sym-1673338"></a>

## boost::intrusive::avl_multiset_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 736 · prototype

```
void boost::intrusive::avl_multiset_impl::clone_from(const avl_multiset_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::clone_from(const avltree&,Cloner,Disposer)
```

<a id="sym-1673339"></a>

## boost::intrusive::avl_multiset_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 746 · function

```
void boost::intrusive::avl_multiset_impl::clone_from(BOOST_RV_REF (avl_multiset_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 746–747

```
747 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1673340"></a>

## boost::intrusive::avl_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 750 · function

```
iterator boost::intrusive::avl_multiset_impl::insert(reference value)
```

Возвращает результат tree_type::insert_equal с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–751

```
751 Возвращает tree_type::insert_equal(value)
```

<a id="sym-1673341"></a>

## boost::intrusive::avl_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 754 · function

```
iterator boost::intrusive::avl_multiset_impl::insert(const_iterator hint,reference value)
```

Возвращает результат tree_type::insert_equal с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–755

```
755 Возвращает tree_type::insert_equal(hint, value)
```

<a id="sym-1673342"></a>

## boost::intrusive::avl_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 759 · function

```
void boost::intrusive::avl_multiset_impl::insert(Iterator b,Iterator e)
```

Передаёт управление tree_type::insert_equal с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 759–760

```
760 Вызывает tree_type::insert_equal(b, e)
```

<a id="sym-1673343"></a>

## boost::intrusive::avl_multiset_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 764 · prototype

```
iterator boost::intrusive::avl_multiset_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::insert_before
```

<a id="sym-1673344"></a>

## boost::intrusive::avl_multiset_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 767 · prototype

```
void boost::intrusive::avl_multiset_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::push_back
```

<a id="sym-1673345"></a>

## boost::intrusive::avl_multiset_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 770 · prototype

```
void boost::intrusive::avl_multiset_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::push_front
```

<a id="sym-1673346"></a>

## boost::intrusive::avl_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 773 · prototype

```
iterator boost::intrusive::avl_multiset_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase(const_iterator)
```

<a id="sym-1673347"></a>

## boost::intrusive::avl_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 776 · prototype

```
iterator boost::intrusive::avl_multiset_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase(const_iterator,const_iterator)
```

<a id="sym-1673348"></a>

## boost::intrusive::avl_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 779 · prototype

```
size_type boost::intrusive::avl_multiset_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase(const key_type &)
```

<a id="sym-1673349"></a>

## boost::intrusive::avl_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 783 · prototype

```
size_type boost::intrusive::avl_multiset_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673350"></a>

## boost::intrusive::avl_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 787 · prototype

```
iterator boost::intrusive::avl_multiset_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1673351"></a>

## boost::intrusive::avl_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 791 · prototype

```
iterator boost::intrusive::avl_multiset_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1673352"></a>

## boost::intrusive::avl_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 795 · prototype

```
size_type boost::intrusive::avl_multiset_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1673353"></a>

## boost::intrusive::avl_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 799 · prototype

```
size_type boost::intrusive::avl_multiset_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1673354"></a>

## boost::intrusive::avl_multiset_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 802 · prototype

```
void boost::intrusive::avl_multiset_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::clear
```

<a id="sym-1673355"></a>

## boost::intrusive::avl_multiset_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 806 · prototype

```
void boost::intrusive::avl_multiset_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::clear_and_dispose
```

<a id="sym-1673356"></a>

## boost::intrusive::avl_multiset_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 809 · prototype

```
size_type boost::intrusive::avl_multiset_impl::count(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::count(const key_type &)const
```

<a id="sym-1673357"></a>

## boost::intrusive::avl_multiset_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 813 · prototype

```
size_type boost::intrusive::avl_multiset_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::count(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673358"></a>

## boost::intrusive::avl_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 816 · prototype

```
iterator boost::intrusive::avl_multiset_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::lower_bound(const key_type &)
```

<a id="sym-1673359"></a>

## boost::intrusive::avl_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 820 · prototype

```
iterator boost::intrusive::avl_multiset_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673360"></a>

## boost::intrusive::avl_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 823 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::lower_bound(const key_type &)const
```

<a id="sym-1673361"></a>

## boost::intrusive::avl_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 827 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673362"></a>

## boost::intrusive::avl_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 830 · prototype

```
iterator boost::intrusive::avl_multiset_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::upper_bound(const key_type &)
```

<a id="sym-1673363"></a>

## boost::intrusive::avl_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 834 · prototype

```
iterator boost::intrusive::avl_multiset_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673364"></a>

## boost::intrusive::avl_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 837 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::upper_bound(const key_type &)const
```

<a id="sym-1673365"></a>

## boost::intrusive::avl_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 841 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673366"></a>

## boost::intrusive::avl_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 844 · prototype

```
iterator boost::intrusive::avl_multiset_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::find(const key_type &)
```

<a id="sym-1673367"></a>

## boost::intrusive::avl_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 848 · prototype

```
iterator boost::intrusive::avl_multiset_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673368"></a>

## boost::intrusive::avl_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 851 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::find(const key_type &)const
```

<a id="sym-1673369"></a>

## boost::intrusive::avl_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 855 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673370"></a>

## boost::intrusive::avl_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 858 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avl_multiset_impl::equal_range(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::equal_range(const key_type &)
```

<a id="sym-1673371"></a>

## boost::intrusive::avl_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 862 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avl_multiset_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::equal_range(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673372"></a>

## boost::intrusive::avl_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 866 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avl_multiset_impl::equal_range(const key_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673373"></a>

## boost::intrusive::avl_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 871 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avl_multiset_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673374"></a>

## boost::intrusive::avl_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 874 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avl_multiset_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1673375"></a>

## boost::intrusive::avl_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 879 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avl_multiset_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1673376"></a>

## boost::intrusive::avl_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 884 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avl_multiset_impl::bounded_range(const key_type & lower_key,const key_type & key upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673377"></a>

## boost::intrusive::avl_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 888 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avl_multiset_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1673378"></a>

## boost::intrusive::avl_multiset_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 892 · prototype

```
iterator boost::intrusive::avl_multiset_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::s_iterator_to(reference)
```

<a id="sym-1673379"></a>

## boost::intrusive::avl_multiset_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 895 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::s_iterator_to(const_reference)
```

<a id="sym-1673380"></a>

## boost::intrusive::avl_multiset_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 898 · prototype

```
iterator boost::intrusive::avl_multiset_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::iterator_to(reference)
```

<a id="sym-1673381"></a>

## boost::intrusive::avl_multiset_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 901 · prototype

```
const_iterator boost::intrusive::avl_multiset_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::iterator_to(const_reference)const
```

<a id="sym-1673382"></a>

## boost::intrusive::avl_multiset_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 904 · prototype

```
void boost::intrusive::avl_multiset_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::init_node(reference)
```

<a id="sym-1673383"></a>

## boost::intrusive::avl_multiset_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 907 · prototype

```
pointer boost::intrusive::avl_multiset_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::unlink_leftmost_without_rebalance
```

<a id="sym-1673384"></a>

## boost::intrusive::avl_multiset_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 910 · prototype

```
void boost::intrusive::avl_multiset_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::replace_node
```

<a id="sym-1673385"></a>

## boost::intrusive::avl_multiset_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 913 · prototype

```
void boost::intrusive::avl_multiset_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::remove_node
```

<a id="sym-1673386"></a>

## boost::intrusive::avl_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 917 · prototype

```
void boost::intrusive::avl_multiset_impl::merge(avl_multiset<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::merge_equal
```

<a id="sym-1673387"></a>

## boost::intrusive::avl_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 921 · prototype

```
void boost::intrusive::avl_multiset_impl::merge(avl_set<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::avltree::merge_equal
```

<a id="sym-1673388"></a>

## boost::intrusive::avl_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 926 · function

```
void boost::intrusive::avl_multiset_impl::merge(avl_multiset_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_equal с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–927

```
927 Возвращает tree_type::merge_equal(source)
```

<a id="sym-1673389"></a>

## boost::intrusive::avl_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 930 · function

```
void boost::intrusive::avl_multiset_impl::merge(avl_set_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_equal с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–931

```
931 Возвращает tree_type::merge_equal(source)
```

<a id="sym-1673390"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 939 · prototype

```
bool boost::intrusive::operator !=(const avl_multiset_impl<T,Options...> & x,const avl_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673391"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 942 · prototype

```
bool boost::intrusive::operator >(const avl_multiset_impl<T,Options...> & x,const avl_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673392"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 945 · prototype

```
bool boost::intrusive::operator <=(const avl_multiset_impl<T,Options...> & x,const avl_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673393"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 948 · prototype

```
bool boost::intrusive::operator >=(const avl_multiset_impl<T,Options...> & x,const avl_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673394"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 951 · prototype

```
void boost::intrusive::swap(avl_multiset_impl<T,Options...> & x,avl_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673395"></a>

## boost::intrusive::avl_multiset::avl_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1026 · function

```
boost::intrusive::avl_multiset::avl_multiset()
```

AST · строки 1026–1028

```
1027 Инициализирует — : Base()
1028 Пустое тело функции.
```

<a id="sym-1673396"></a>

## boost::intrusive::avl_multiset::avl_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1030 · function

```
boost::intrusive::avl_multiset::avl_multiset(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 1030–1032

```
1031 Инициализирует — : Base(cmp, v_traits)
1032 Пустое тело функции.
```

<a id="sym-1673397"></a>

## boost::intrusive::avl_multiset::avl_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1035 · function

```
boost::intrusive::avl_multiset::avl_multiset(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 1035–1039

```
1038 Инициализирует — : Base(b, e, cmp, v_traits)
1039 Пустое тело функции.
```

<a id="sym-1673398"></a>

## boost::intrusive::avl_multiset::avl_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1041 · function

```
boost::intrusive::avl_multiset::avl_multiset(BOOST_RV_REF (avl_multiset)x)
```

AST · строки 1041–1043

```
1042 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
1043 Пустое тело функции.
```

<a id="sym-1673399"></a>

## boost::intrusive::avl_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1045 · function

```
avl_multiset & boost::intrusive::avl_multiset::operator =(BOOST_RV_REF (avl_multiset)x)
```

Границы Ctags с фрагментами · строки 1045–1046

```
1046 Возвращает static_cast<avl_multiset &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1673400"></a>

## boost::intrusive::avl_multiset::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1049 · function

```
void boost::intrusive::avl_multiset::clone_from(const avl_multiset & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 1049–1050

```
1050 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1673401"></a>

## boost::intrusive::avl_multiset::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1053 · function

```
void boost::intrusive::avl_multiset::clone_from(BOOST_RV_REF (avl_multiset)src,Cloner cloner,Disposer disposer)
```

AST · строки 1053–1054

```
1054 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1673402"></a>

## boost::intrusive::avl_multiset::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1057 · function

```
BOOST_INTRUSIVE_NO_DANGLING avl_multiset & boost::intrusive::avl_multiset::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 1057–1058

```
1058 Возвращает static_cast<avl_multiset &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673403"></a>

## boost::intrusive::avl_multiset::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1061 · function

```
BOOST_INTRUSIVE_NO_DANGLING const avl_multiset & boost::intrusive::avl_multiset::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 1061–1062

```
1062 Возвращает static_cast<const avl_multiset &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673404"></a>

## boost::intrusive::avl_multiset::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1065 · function

```
BOOST_INTRUSIVE_NO_DANGLING avl_multiset & boost::intrusive::avl_multiset::container_from_iterator(iterator it)
```

Границы Ctags · строки 1065–1066

```
1066 Возвращает static_cast<avl_multiset &>(Base::container_from_iterator(it))
```

<a id="sym-1673405"></a>

## boost::intrusive::avl_multiset::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set.hpp, строка 1069 · function

```
BOOST_INTRUSIVE_NO_DANGLING const avl_multiset & boost::intrusive::avl_multiset::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 1069–1070

```
1070 Возвращает static_cast<const avl_multiset &>(Base::container_from_iterator(it))
```

<a id="sym-1673406"></a>

## boost::intrusive::avl_set_base_hook::avl_set_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 100 · prototype

```
boost::intrusive::avl_set_base_hook::avl_set_base_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c auto_unlink or \c safe_link
!   initializes the node to an unlinked state.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673407"></a>

## boost::intrusive::avl_set_base_hook::avl_set_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 111 · prototype

```
boost::intrusive::avl_set_base_hook::avl_set_base_hook(const avl_set_base_hook &)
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

<a id="sym-1673408"></a>

## boost::intrusive::avl_set_base_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 121 · prototype

```
avl_set_base_hook & boost::intrusive::avl_set_base_hook::operator =(const avl_set_base_hook &)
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

<a id="sym-1673409"></a>

## boost::intrusive::avl_set_base_hook::~avl_set_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 129 · prototype

```
boost::intrusive::avl_set_base_hook::~avl_set_base_hook()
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

<a id="sym-1673410"></a>

## boost::intrusive::avl_set_base_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 143 · prototype

```
void boost::intrusive::avl_set_base_hook::swap_nodes(avl_set_base_hook & other)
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

<a id="sym-1673411"></a>

## boost::intrusive::avl_set_base_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 152 · prototype

```
bool boost::intrusive::avl_set_base_hook::is_linked() const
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

<a id="sym-1673412"></a>

## boost::intrusive::avl_set_base_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 158 · prototype

```
void boost::intrusive::avl_set_base_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673413"></a>

## boost::intrusive::avl_set_member_hook::avl_set_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 226 · prototype

```
boost::intrusive::avl_set_member_hook::avl_set_member_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c auto_unlink or \c safe_link
!   initializes the node to an unlinked state.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673414"></a>

## boost::intrusive::avl_set_member_hook::avl_set_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 237 · prototype

```
boost::intrusive::avl_set_member_hook::avl_set_member_hook(const avl_set_member_hook &)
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

<a id="sym-1673415"></a>

## boost::intrusive::avl_set_member_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 247 · prototype

```
avl_set_member_hook & boost::intrusive::avl_set_member_hook::operator =(const avl_set_member_hook &)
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

<a id="sym-1673416"></a>

## boost::intrusive::avl_set_member_hook::~avl_set_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 255 · prototype

```
boost::intrusive::avl_set_member_hook::~avl_set_member_hook()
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

<a id="sym-1673417"></a>

## boost::intrusive::avl_set_member_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 269 · prototype

```
void boost::intrusive::avl_set_member_hook::swap_nodes(avl_set_member_hook & other)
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

<a id="sym-1673418"></a>

## boost::intrusive::avl_set_member_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 278 · prototype

```
bool boost::intrusive::avl_set_member_hook::is_linked() const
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

<a id="sym-1673419"></a>

## boost::intrusive::avl_set_member_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avl_set_hook.hpp, строка 284 · prototype

```
void boost::intrusive::avl_set_member_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673420"></a>

## boost::intrusive::avltree_impl::avltree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 124 · function

```
boost::intrusive::avltree_impl::avltree_impl()
```

AST · строки 124–126

```
125 Инициализирует — : tree_type()
126 Пустое тело функции.
```

<a id="sym-1673421"></a>

## boost::intrusive::avltree_impl::avltree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 129 · function

```
boost::intrusive::avltree_impl::avltree_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 129–131

```
130 Инициализирует — : tree_type(cmp, v_traits)
131 Пустое тело функции.
```

<a id="sym-1673422"></a>

## boost::intrusive::avltree_impl::avltree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 135 · function

```
boost::intrusive::avltree_impl::avltree_impl(bool unique,Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 135–139

```
138 Инициализирует — : tree_type(unique, b, e, cmp, v_traits)
139 Пустое тело функции.
```

<a id="sym-1673423"></a>

## boost::intrusive::avltree_impl::avltree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 142 · function

```
boost::intrusive::avltree_impl::avltree_impl(BOOST_RV_REF (avltree_impl)x)
```

Границы Ctags · строки 142–144

```
144 Пустое тело функции.
```

<a id="sym-1673424"></a>

## boost::intrusive::avltree_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 147 · function

```
avltree_impl & boost::intrusive::avltree_impl::operator =(BOOST_RV_REF (avltree_impl)x)
```

Границы Ctags · строки 147–148

```
148 Возвращает static_cast<avltree_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1673425"></a>

## boost::intrusive::avltree_impl::~avltree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 153 · prototype

```
boost::intrusive::avltree_impl::~avltree_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::~bstree()
```

<a id="sym-1673426"></a>

## boost::intrusive::avltree_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 156 · prototype

```
iterator boost::intrusive::avltree_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()
```

<a id="sym-1673427"></a>

## boost::intrusive::avltree_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 159 · prototype

```
const_iterator boost::intrusive::avltree_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()const
```

<a id="sym-1673428"></a>

## boost::intrusive::avltree_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 162 · prototype

```
const_iterator boost::intrusive::avltree_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cbegin()const
```

<a id="sym-1673429"></a>

## boost::intrusive::avltree_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 165 · prototype

```
iterator boost::intrusive::avltree_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()
```

<a id="sym-1673430"></a>

## boost::intrusive::avltree_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 168 · prototype

```
const_iterator boost::intrusive::avltree_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()const
```

<a id="sym-1673431"></a>

## boost::intrusive::avltree_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 171 · prototype

```
const_iterator boost::intrusive::avltree_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cend()const
```

<a id="sym-1673432"></a>

## boost::intrusive::avltree_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 174 · prototype

```
reverse_iterator boost::intrusive::avltree_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()
```

<a id="sym-1673433"></a>

## boost::intrusive::avltree_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 177 · prototype

```
const_reverse_iterator boost::intrusive::avltree_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()const
```

<a id="sym-1673434"></a>

## boost::intrusive::avltree_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 180 · prototype

```
const_reverse_iterator boost::intrusive::avltree_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crbegin()const
```

<a id="sym-1673435"></a>

## boost::intrusive::avltree_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 183 · prototype

```
reverse_iterator boost::intrusive::avltree_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()
```

<a id="sym-1673436"></a>

## boost::intrusive::avltree_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 186 · prototype

```
const_reverse_iterator boost::intrusive::avltree_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()const
```

<a id="sym-1673437"></a>

## boost::intrusive::avltree_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 189 · prototype

```
const_reverse_iterator boost::intrusive::avltree_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crend()const
```

<a id="sym-1673438"></a>

## boost::intrusive::avltree_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 192 · prototype

```
iterator boost::intrusive::avltree_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()
```

<a id="sym-1673439"></a>

## boost::intrusive::avltree_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 195 · prototype

```
const_iterator boost::intrusive::avltree_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()const
```

<a id="sym-1673440"></a>

## boost::intrusive::avltree_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 198 · prototype

```
const_iterator boost::intrusive::avltree_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::croot()const
```

<a id="sym-1673441"></a>

## boost::intrusive::avltree_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 201 · prototype

```
avltree_impl & boost::intrusive::avltree_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(iterator)
```

<a id="sym-1673442"></a>

## boost::intrusive::avltree_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 204 · prototype

```
const avltree_impl & boost::intrusive::avltree_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(const_iterator)
```

<a id="sym-1673443"></a>

## boost::intrusive::avltree_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 207 · prototype

```
avltree_impl & boost::intrusive::avltree_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(iterator)
```

<a id="sym-1673444"></a>

## boost::intrusive::avltree_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 210 · prototype

```
const avltree_impl & boost::intrusive::avltree_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(const_iterator)
```

<a id="sym-1673445"></a>

## boost::intrusive::avltree_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 213 · prototype

```
key_compare boost::intrusive::avltree_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::key_comp()const
```

<a id="sym-1673446"></a>

## boost::intrusive::avltree_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 216 · prototype

```
value_compare boost::intrusive::avltree_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::value_comp()const
```

<a id="sym-1673447"></a>

## boost::intrusive::avltree_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 219 · prototype

```
bool boost::intrusive::avltree_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::empty()const
```

<a id="sym-1673448"></a>

## boost::intrusive::avltree_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 222 · prototype

```
size_type boost::intrusive::avltree_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::size()const
```

<a id="sym-1673449"></a>

## boost::intrusive::avltree_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 225 · prototype

```
void boost::intrusive::avltree_impl::swap(avltree_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::swap
```

<a id="sym-1673450"></a>

## boost::intrusive::avltree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 229 · prototype

```
void boost::intrusive::avltree_impl::clone_from(const avltree_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clone_from(const bstree&,Cloner,Disposer)
```

<a id="sym-1673451"></a>

## boost::intrusive::avltree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 239 · function

```
void boost::intrusive::avltree_impl::clone_from(BOOST_RV_REF (avltree_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 239–240

```
240 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1673452"></a>

## boost::intrusive::avltree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 245 · prototype

```
iterator boost::intrusive::avltree_impl::insert_equal(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_equal(reference)
```

<a id="sym-1673453"></a>

## boost::intrusive::avltree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 248 · prototype

```
iterator boost::intrusive::avltree_impl::insert_equal(const_iterator hint,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_equal(const_iterator,reference)
```

<a id="sym-1673454"></a>

## boost::intrusive::avltree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 252 · prototype

```
void boost::intrusive::avltree_impl::insert_equal(Iterator b,Iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_equal(Iterator,Iterator)
```

<a id="sym-1673455"></a>

## boost::intrusive::avltree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 255 · prototype

```
std::pair<iterator,bool> boost::intrusive::avltree_impl::insert_unique(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique(reference)
```

<a id="sym-1673456"></a>

## boost::intrusive::avltree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 258 · prototype

```
iterator boost::intrusive::avltree_impl::insert_unique(const_iterator hint,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique(const_iterator,reference)
```

<a id="sym-1673457"></a>

## boost::intrusive::avltree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 262 · prototype

```
std::pair<iterator,bool> boost::intrusive::avltree_impl::insert_unique_check(const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_check(const KeyType&,KeyTypeKeyCompare,insert_commit_data&)
```

<a id="sym-1673458"></a>

## boost::intrusive::avltree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 267 · prototype

```
std::pair<iterator,bool> boost::intrusive::avltree_impl::insert_unique_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_check(const_iterator,const KeyType&,KeyTypeKeyCompare,insert_commit_data&)
```

<a id="sym-1673459"></a>

## boost::intrusive::avltree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 272 · prototype

```
std::pair<iterator,bool> boost::intrusive::avltree_impl::insert_unique_check(const key_type & key,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_check(const key_type&,insert_commit_data&)
```

<a id="sym-1673460"></a>

## boost::intrusive::avltree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 276 · prototype

```
std::pair<iterator,bool> boost::intrusive::avltree_impl::insert_unique_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_check(const_iterator,const key_type&,insert_commit_data&)
```

<a id="sym-1673461"></a>

## boost::intrusive::avltree_impl::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 280 · prototype

```
iterator boost::intrusive::avltree_impl::insert_unique_commit(reference value,const insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique_commit
```

<a id="sym-1673462"></a>

## boost::intrusive::avltree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 284 · prototype

```
void boost::intrusive::avltree_impl::insert_unique(Iterator b,Iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_unique(Iterator,Iterator)
```

<a id="sym-1673463"></a>

## boost::intrusive::avltree_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 287 · prototype

```
iterator boost::intrusive::avltree_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_before
```

<a id="sym-1673464"></a>

## boost::intrusive::avltree_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 290 · prototype

```
void boost::intrusive::avltree_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::push_back
```

<a id="sym-1673465"></a>

## boost::intrusive::avltree_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 293 · prototype

```
void boost::intrusive::avltree_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::push_front
```

<a id="sym-1673466"></a>

## boost::intrusive::avltree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 296 · prototype

```
iterator boost::intrusive::avltree_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const_iterator)
```

<a id="sym-1673467"></a>

## boost::intrusive::avltree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 299 · prototype

```
iterator boost::intrusive::avltree_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const_iterator,const_iterator)
```

<a id="sym-1673468"></a>

## boost::intrusive::avltree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 302 · prototype

```
size_type boost::intrusive::avltree_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const key_type &)
```

<a id="sym-1673469"></a>

## boost::intrusive::avltree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 306 · prototype

```
size_type boost::intrusive::avltree_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673470"></a>

## boost::intrusive::avltree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 310 · prototype

```
iterator boost::intrusive::avltree_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1673471"></a>

## boost::intrusive::avltree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 314 · prototype

```
iterator boost::intrusive::avltree_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1673472"></a>

## boost::intrusive::avltree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 318 · prototype

```
size_type boost::intrusive::avltree_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1673473"></a>

## boost::intrusive::avltree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 322 · prototype

```
size_type boost::intrusive::avltree_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1673474"></a>

## boost::intrusive::avltree_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 325 · prototype

```
void boost::intrusive::avltree_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clear
```

<a id="sym-1673475"></a>

## boost::intrusive::avltree_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 329 · prototype

```
void boost::intrusive::avltree_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clear_and_dispose
```

<a id="sym-1673476"></a>

## boost::intrusive::avltree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 332 · prototype

```
size_type boost::intrusive::avltree_impl::count(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::count(const key_type &ke)const
```

<a id="sym-1673477"></a>

## boost::intrusive::avltree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 336 · prototype

```
size_type boost::intrusive::avltree_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::count(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673478"></a>

## boost::intrusive::avltree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 339 · prototype

```
iterator boost::intrusive::avltree_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)
```

<a id="sym-1673479"></a>

## boost::intrusive::avltree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 343 · prototype

```
iterator boost::intrusive::avltree_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673480"></a>

## boost::intrusive::avltree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 346 · prototype

```
const_iterator boost::intrusive::avltree_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)const
```

<a id="sym-1673481"></a>

## boost::intrusive::avltree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 350 · prototype

```
const_iterator boost::intrusive::avltree_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673482"></a>

## boost::intrusive::avltree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 353 · prototype

```
iterator boost::intrusive::avltree_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &key)
```

<a id="sym-1673483"></a>

## boost::intrusive::avltree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 357 · prototype

```
iterator boost::intrusive::avltree_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673484"></a>

## boost::intrusive::avltree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 360 · prototype

```
const_iterator boost::intrusive::avltree_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)const
```

<a id="sym-1673485"></a>

## boost::intrusive::avltree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 364 · prototype

```
const_iterator boost::intrusive::avltree_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673486"></a>

## boost::intrusive::avltree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 367 · prototype

```
iterator boost::intrusive::avltree_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)
```

<a id="sym-1673487"></a>

## boost::intrusive::avltree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 371 · prototype

```
iterator boost::intrusive::avltree_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673488"></a>

## boost::intrusive::avltree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 374 · prototype

```
const_iterator boost::intrusive::avltree_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)const
```

<a id="sym-1673489"></a>

## boost::intrusive::avltree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 378 · prototype

```
const_iterator boost::intrusive::avltree_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673490"></a>

## boost::intrusive::avltree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 381 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avltree_impl::equal_range(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const key_type &)
```

<a id="sym-1673491"></a>

## boost::intrusive::avltree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 385 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avltree_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673492"></a>

## boost::intrusive::avltree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 389 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avltree_impl::equal_range(const key_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673493"></a>

## boost::intrusive::avltree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 394 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avltree_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673494"></a>

## boost::intrusive::avltree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 397 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avltree_impl::bounded_range(const key_type & lower,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1673495"></a>

## boost::intrusive::avltree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 402 · prototype

```
std::pair<iterator,iterator> boost::intrusive::avltree_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1673496"></a>

## boost::intrusive::avltree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 407 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avltree_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673497"></a>

## boost::intrusive::avltree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 411 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::avltree_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1673498"></a>

## boost::intrusive::avltree_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 415 · prototype

```
iterator boost::intrusive::avltree_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(reference)
```

<a id="sym-1673499"></a>

## boost::intrusive::avltree_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 418 · prototype

```
const_iterator boost::intrusive::avltree_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(const_reference)
```

<a id="sym-1673500"></a>

## boost::intrusive::avltree_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 421 · prototype

```
iterator boost::intrusive::avltree_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(reference)
```

<a id="sym-1673501"></a>

## boost::intrusive::avltree_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 424 · prototype

```
const_iterator boost::intrusive::avltree_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(const_reference)const
```

<a id="sym-1673502"></a>

## boost::intrusive::avltree_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 427 · prototype

```
void boost::intrusive::avltree_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::init_node(reference)
```

<a id="sym-1673503"></a>

## boost::intrusive::avltree_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 430 · prototype

```
pointer boost::intrusive::avltree_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::unlink_leftmost_without_rebalance
```

<a id="sym-1673504"></a>

## boost::intrusive::avltree_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 433 · prototype

```
void boost::intrusive::avltree_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::replace_node
```

<a id="sym-1673505"></a>

## boost::intrusive::avltree_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 436 · prototype

```
void boost::intrusive::avltree_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::remove_node
```

<a id="sym-1673506"></a>

## boost::intrusive::avltree_impl::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 440 · prototype

```
void boost::intrusive::avltree_impl::merge_unique(avltree<T,Options2...> &)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_unique(bstree<T, Options2...>&)
```

<a id="sym-1673507"></a>

## boost::intrusive::avltree_impl::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 444 · prototype

```
void boost::intrusive::avltree_impl::merge_equal(avltree<T,Options2...> &)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_equal(bstree<T, Options2...>&)
```

<a id="sym-1673508"></a>

## boost::intrusive::avltree::avltree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 537 · function

```
boost::intrusive::avltree::avltree()
```

AST · строки 537–539

```
538 Инициализирует — : Base()
539 Пустое тело функции.
```

<a id="sym-1673509"></a>

## boost::intrusive::avltree::avltree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 541 · function

```
boost::intrusive::avltree::avltree(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 541–543

```
542 Инициализирует — : Base(cmp, v_traits)
543 Пустое тело функции.
```

<a id="sym-1673510"></a>

## boost::intrusive::avltree::avltree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 546 · function

```
boost::intrusive::avltree::avltree(bool unique,Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 546–550

```
549 Инициализирует — : Base(unique, b, e, cmp, v_traits)
550 Пустое тело функции.
```

<a id="sym-1673511"></a>

## boost::intrusive::avltree::avltree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 552 · function

```
boost::intrusive::avltree::avltree(BOOST_RV_REF (avltree)x)
```

AST · строки 552–554

```
553 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
554 Пустое тело функции.
```

<a id="sym-1673512"></a>

## boost::intrusive::avltree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 556 · function

```
avltree & boost::intrusive::avltree::operator =(BOOST_RV_REF (avltree)x)
```

Границы Ctags с фрагментами · строки 556–557

```
557 Возвращает static_cast<avltree &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1673513"></a>

## boost::intrusive::avltree::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 560 · function

```
void boost::intrusive::avltree::clone_from(const avltree & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 560–561

```
561 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1673514"></a>

## boost::intrusive::avltree::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 564 · function

```
void boost::intrusive::avltree::clone_from(BOOST_RV_REF (avltree)src,Cloner cloner,Disposer disposer)
```

AST · строки 564–565

```
565 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1673515"></a>

## boost::intrusive::avltree::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 568 · function

```
BOOST_INTRUSIVE_NO_DANGLING avltree & boost::intrusive::avltree::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 568–569

```
569 Возвращает static_cast<avltree &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673516"></a>

## boost::intrusive::avltree::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 572 · function

```
BOOST_INTRUSIVE_NO_DANGLING const avltree & boost::intrusive::avltree::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 572–573

```
573 Возвращает static_cast<const avltree &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673517"></a>

## boost::intrusive::avltree::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 576 · function

```
BOOST_INTRUSIVE_NO_DANGLING avltree & boost::intrusive::avltree::container_from_iterator(iterator it)
```

Границы Ctags · строки 576–577

```
577 Возвращает static_cast<avltree &>(Base::container_from_iterator(it))
```

<a id="sym-1673518"></a>

## boost::intrusive::avltree::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree.hpp, строка 580 · function

```
BOOST_INTRUSIVE_NO_DANGLING const avltree & boost::intrusive::avltree::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 580–581

```
581 Возвращает static_cast<const avltree &>(Base::container_from_iterator(it))
```

<a id="sym-1673519"></a>

## boost::intrusive::avltree_node_cloner::avltree_node_cloner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 45 · function

```
boost::intrusive::avltree_node_cloner::avltree_node_cloner(F f)
```

AST · строки 45–47

```
46 Инициализирует — : base_t(f)
47 Пустое тело функции.
```

<a id="sym-1673520"></a>

## boost::intrusive::avltree_node_cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 49 · function

```
node_ptr boost::intrusive::avltree_node_cloner::operator ()(node_ptr p)
```

AST · строки 49–54

```
51 Объявляет — node_ptr n = base_t::get()(p);
52 Вызывает NodeTraits::set_balance(n, NodeTraits::get_balance(p))
53 Возвращает n
```

<a id="sym-1673521"></a>

## boost::intrusive::avltree_node_cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 56 · function

```
node_ptr boost::intrusive::avltree_node_cloner::operator ()(node_ptr p) const
```

AST · строки 56–61

```
58 Объявляет — node_ptr n = base_t::get()(p);
59 Вызывает NodeTraits::set_balance(n, NodeTraits::get_balance(p))
60 Возвращает n
```

<a id="sym-1673522"></a>

## boost::intrusive::detail::avltree_node_checker::return_type::return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 78 · function

```
boost::intrusive::detail::avltree_node_checker::return_type::return_type()
```

AST · строки 78–78

```
78 Инициализирует — : height(0)
78 Пустое тело функции.
```

<a id="sym-1673523"></a>

## boost::intrusive::detail::avltree_node_checker::avltree_node_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 82 · function

```
boost::intrusive::detail::avltree_node_checker::avltree_node_checker(const NodePtrCompare & comp,ExtraChecker extra_checker)
```

AST · строки 82–84

```
83 Инициализирует — : base_checker_t(comp, extra_checker)
84 Пустое тело функции.
```

<a id="sym-1673524"></a>

## boost::intrusive::detail::avltree_node_checker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 86 · function

```
void boost::intrusive::detail::avltree_node_checker::operator () (const_node_ptr p,const return_type & check_return_left,const return_type & check_return_right,return_type & check_return)
```

AST · строки 86–99

```
90 Объявляет — const int height_diff = check_return_right.height - check_return_left.height;
90 Операция — (void)height_diff
91 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT( (height_diff == -1 && node_traits::get_balance(p) == node_traits::negative()) || (height_diff == 0 && node_traits::get_balance(p) == node_traits::zero()) || (height_diff == 1 && node_traits::get_balance(p) == node_traits::positive()) )
96 Записывает в check_return.height значение 1 + (check_return_left.height > check_return_right.height ? check_return_left.height : check_return_right.height)
98 Вызывает base_checker_t::operator()(p, check_return_left, check_return_right, check_return)
```

<a id="sym-1673525"></a>

## boost::intrusive::avltree_algorithms::get_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 170 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::get_header(const_node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::get_header(const_node_ptr)
```

<a id="sym-1673526"></a>

## boost::intrusive::avltree_algorithms::begin_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 173 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::begin_node(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::begin_node
```

<a id="sym-1673527"></a>

## boost::intrusive::avltree_algorithms::end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 176 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::end_node(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::end_node
```

<a id="sym-1673528"></a>

## boost::intrusive::avltree_algorithms::swap_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 179 · prototype

```
void boost::intrusive::avltree_algorithms::swap_tree(node_ptr header1,node_ptr header2)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::swap_tree
```

<a id="sym-1673529"></a>

## boost::intrusive::avltree_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 184 · function

```
void boost::intrusive::avltree_algorithms::swap_nodes(node_ptr node1,node_ptr node2)
```

AST · строки 184–191

```
186 Если (node1 == node2)
187   Завершает вызов без значения
189 Объявляет — node_ptr header1(bstree_algo::get_header(node1)), header2(bstree_algo::get_header(node2));
190 Вызывает swap_nodes(node1, header1, node2, header2)
```

<a id="sym-1673530"></a>

## boost::intrusive::avltree_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 194 · function

```
void boost::intrusive::avltree_algorithms::swap_nodes(node_ptr node1,node_ptr header1,node_ptr node2,node_ptr header2)
```

AST · строки 194–203

```
196 Если (node1 == node2)
196   Завершает вызов без значения
198 Вызывает bstree_algo::swap_nodes(node1, header1, node2, header2)
200 Объявляет — balance c = NodeTraits::get_balance(node1);
201 Вызывает NodeTraits::set_balance(node1, NodeTraits::get_balance(node2))
202 Вызывает NodeTraits::set_balance(node2, c)
```

<a id="sym-1673531"></a>

## boost::intrusive::avltree_algorithms::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 206 · function

```
void boost::intrusive::avltree_algorithms::replace_node(node_ptr node_to_be_replaced,node_ptr new_node)
```

AST · строки 206–211

```
208 Если (node_to_be_replaced == new_node)
209   Завершает вызов без значения
210 Вызывает replace_node(node_to_be_replaced, bstree_algo::get_header(node_to_be_replaced), new_node)
```

<a id="sym-1673532"></a>

## boost::intrusive::avltree_algorithms::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 214 · function

```
void boost::intrusive::avltree_algorithms::replace_node(node_ptr node_to_be_replaced,node_ptr header,node_ptr new_node)
```

AST · строки 214–218

```
216 Вызывает bstree_algo::replace_node(node_to_be_replaced, header, new_node)
217 Вызывает NodeTraits::set_balance(new_node, NodeTraits::get_balance(node_to_be_replaced))
```

<a id="sym-1673533"></a>

## boost::intrusive::avltree_algorithms::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 221 · function

```
void boost::intrusive::avltree_algorithms::unlink(node_ptr n)
```

AST · строки 221–229

```
223 Объявляет — node_ptr x = NodeTraits::get_parent(n);
224 Если (x)
225   Цикл с условием — while(!is_header(x))
226     Записывает в x значение NodeTraits::get_parent(x)
227   Вызывает erase(x, n)
```

<a id="sym-1673534"></a>

## boost::intrusive::avltree_algorithms::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 233 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::unlink_leftmost_without_rebalance(node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::unlink_leftmost_without_rebalance
```

<a id="sym-1673535"></a>

## boost::intrusive::avltree_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 236 · prototype

```
bool boost::intrusive::avltree_algorithms::unique(const_node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::unique(const_node_ptr)
```

<a id="sym-1673536"></a>

## boost::intrusive::avltree_algorithms::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 239 · prototype

```
std::size_t boost::intrusive::avltree_algorithms::size(const_node_ptr header)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::size(const_node_ptr)
```

<a id="sym-1673537"></a>

## boost::intrusive::avltree_algorithms::next_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 242 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::next_node(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::next_node(node_ptr)
```

<a id="sym-1673538"></a>

## boost::intrusive::avltree_algorithms::prev_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 245 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::prev_node(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::prev_node(node_ptr)
```

<a id="sym-1673539"></a>

## boost::intrusive::avltree_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 248 · prototype

```
void boost::intrusive::avltree_algorithms::init(node_ptr n)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::init(node_ptr)
```

<a id="sym-1673540"></a>

## boost::intrusive::avltree_algorithms::init_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 261 · function

```
void boost::intrusive::avltree_algorithms::init_header(node_ptr header)
```

AST · строки 261–265

```
263 Вызывает bstree_algo::init_header(header)
264 Вызывает NodeTraits::set_balance(header, NodeTraits::zero())
```

<a id="sym-1673541"></a>

## boost::intrusive::avltree_algorithms::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 268 · function

```
node_ptr boost::intrusive::avltree_algorithms::erase(node_ptr header,node_ptr z)
```

AST · строки 268–274

```
270 Объявляет — typename bstree_algo::data_for_rebalance info;
271 Вызывает bstree_algo::erase(header, z, info)
272 Вызывает rebalance_after_erasure(header, z, info)
273 Возвращает z
```

<a id="sym-1673542"></a>

## boost::intrusive::avltree_algorithms::transfer_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 278 · function

```
bool boost::intrusive::avltree_algorithms::transfer_unique(node_ptr header1,NodePtrCompare comp,node_ptr header2,node_ptr z)
```

AST · строки 278–288

```
281 Объявляет — typename bstree_algo::data_for_rebalance info;
282 Объявляет — bool const transferred = bstree_algo::transfer_unique(header1, comp, header2, z, info);
283 Если (transferred)
284   Вызывает rebalance_after_erasure(header2, z, info)
285   Вызывает rebalance_after_insertion(header1, z)
287 Возвращает transferred
```

<a id="sym-1673543"></a>

## boost::intrusive::avltree_algorithms::transfer_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 292 · function

```
void boost::intrusive::avltree_algorithms::transfer_equal(node_ptr header1,NodePtrCompare comp,node_ptr header2,node_ptr z)
```

AST · строки 292–299

```
295 Объявляет — typename bstree_algo::data_for_rebalance info;
296 Вызывает bstree_algo::transfer_equal(header1, comp, header2, z, info)
297 Вызывает rebalance_after_erasure(header2, z, info)
298 Вызывает rebalance_after_insertion(header1, z)
```

<a id="sym-1673544"></a>

## boost::intrusive::avltree_algorithms::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 303 · function

```
void boost::intrusive::avltree_algorithms::clone(const_node_ptr source_header,node_ptr target_header,Cloner cloner,Disposer disposer)
```

AST · строки 303–308

```
306 Объявляет — avltree_node_cloner<NodeTraits, Cloner> new_cloner(cloner);
307 Вызывает bstree_algo::clone(source_header, target_header, new_cloner, disposer)
```

<a id="sym-1673545"></a>

## boost::intrusive::avltree_algorithms::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 313 · prototype

```
void boost::intrusive::avltree_algorithms::clear_and_dispose(node_ptr header,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::clear_and_dispose(node_ptr,Disposer)
```

<a id="sym-1673546"></a>

## boost::intrusive::avltree_algorithms::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 317 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::lower_bound(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::lower_bound(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1673547"></a>

## boost::intrusive::avltree_algorithms::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 322 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::upper_bound(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::upper_bound(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1673548"></a>

## boost::intrusive::avltree_algorithms::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 327 · prototype

```
node_ptr boost::intrusive::avltree_algorithms::find(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::find(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1673549"></a>

## boost::intrusive::avltree_algorithms::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 332 · prototype

```
std::pair<node_ptr,node_ptr> boost::intrusive::avltree_algorithms::equal_range(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::equal_range(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1673550"></a>

## boost::intrusive::avltree_algorithms::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 337 · prototype

```
std::pair<node_ptr,node_ptr> boost::intrusive::avltree_algorithms::bounded_range(const_node_ptr header,const KeyType & lower_key,const KeyType & upper_key,KeyNodePtrCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::bounded_range(const_node_ptr,const KeyType&,const KeyType&,KeyNodePtrCompare,bool,bool)
```

<a id="sym-1673551"></a>

## boost::intrusive::avltree_algorithms::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 343 · prototype

```
std::size_t boost::intrusive::avltree_algorithms::count(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::count(const_node_ptr,const KeyType&,KeyNodePtrCompare)
```

<a id="sym-1673552"></a>

## boost::intrusive::avltree_algorithms::insert_equal_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 349 · function

```
node_ptr boost::intrusive::avltree_algorithms::insert_equal_upper_bound(node_ptr h,node_ptr new_node,NodePtrCompare comp)
```

AST · строки 349–355

```
352 Вызывает bstree_algo::insert_equal_upper_bound(h, new_node, comp)
353 Вызывает rebalance_after_insertion(h, new_node)
354 Возвращает new_node
```

<a id="sym-1673553"></a>

## boost::intrusive::avltree_algorithms::insert_equal_lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 359 · function

```
node_ptr boost::intrusive::avltree_algorithms::insert_equal_lower_bound(node_ptr h,node_ptr new_node,NodePtrCompare comp)
```

AST · строки 359–365

```
362 Вызывает bstree_algo::insert_equal_lower_bound(h, new_node, comp)
363 Вызывает rebalance_after_insertion(h, new_node)
364 Возвращает new_node
```

<a id="sym-1673554"></a>

## boost::intrusive::avltree_algorithms::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 369 · function

```
node_ptr boost::intrusive::avltree_algorithms::insert_equal(node_ptr header,node_ptr hint,node_ptr new_node,NodePtrCompare comp)
```

AST · строки 369–375

```
372 Вызывает bstree_algo::insert_equal(header, hint, new_node, comp)
373 Вызывает rebalance_after_insertion(header, new_node)
374 Возвращает new_node
```

<a id="sym-1673555"></a>

## boost::intrusive::avltree_algorithms::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 378 · function

```
node_ptr boost::intrusive::avltree_algorithms::insert_before(node_ptr header,node_ptr pos,node_ptr new_node)
```

AST · строки 378–384

```
381 Вызывает bstree_algo::insert_before(header, pos, new_node)
382 Вызывает rebalance_after_insertion(header, new_node)
383 Возвращает new_node
```

<a id="sym-1673556"></a>

## boost::intrusive::avltree_algorithms::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 387 · function

```
void boost::intrusive::avltree_algorithms::push_back(node_ptr header,node_ptr new_node)
```

AST · строки 387–391

```
389 Вызывает bstree_algo::push_back(header, new_node)
390 Вызывает rebalance_after_insertion(header, new_node)
```

<a id="sym-1673557"></a>

## boost::intrusive::avltree_algorithms::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 394 · function

```
void boost::intrusive::avltree_algorithms::push_front(node_ptr header,node_ptr new_node)
```

AST · строки 394–398

```
396 Вызывает bstree_algo::push_front(header, new_node)
397 Вызывает rebalance_after_insertion(header, new_node)
```

<a id="sym-1673558"></a>

## boost::intrusive::avltree_algorithms::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 403 · prototype

```
std::pair<node_ptr,bool> boost::intrusive::avltree_algorithms::insert_unique_check(const_node_ptr header,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::insert_unique_check(const_node_ptr,const KeyType&,KeyNodePtrCompare,insert_commit_data&)
```

<a id="sym-1673559"></a>

## boost::intrusive::avltree_algorithms::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 409 · prototype

```
std::pair<node_ptr,bool> boost::intrusive::avltree_algorithms::insert_unique_check(const_node_ptr header,node_ptr hint,const KeyType & key,KeyNodePtrCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree_algorithms::insert_unique_check(const_node_ptr,node_ptr,const KeyType&,KeyNodePtrCompare,insert_commit_data&)
```

<a id="sym-1673560"></a>

## boost::intrusive::avltree_algorithms::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 415 · function

```
void boost::intrusive::avltree_algorithms::insert_unique_commit(node_ptr header,node_ptr new_value,const insert_commit_data & commit_data)
```

AST · строки 415–420

```
418 Вызывает bstree_algo::insert_unique_commit(header, new_value, commit_data)
419 Вызывает rebalance_after_insertion(header, new_value)
```

<a id="sym-1673561"></a>

## boost::intrusive::avltree_algorithms::is_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 423 · function

```
bool boost::intrusive::avltree_algorithms::is_header(const_node_ptr p)
```

AST · строки 423–424

```
424 Возвращает NodeTraits::get_balance(p) == NodeTraits::zero() && bstree_algo::is_header(p)
```

<a id="sym-1673562"></a>

## boost::intrusive::avltree_algorithms::verify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 428 · function

```
bool boost::intrusive::avltree_algorithms::verify(node_ptr header)
```

AST · строки 428–433

```
430 Объявляет — std::size_t height;
431 Объявляет — std::size_t count;
432 Возвращает verify_recursion(NodeTraits::get_parent(header), count, height)
```

<a id="sym-1673563"></a>

## boost::intrusive::avltree_algorithms::verify_recursion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 437 · function

```
bool boost::intrusive::avltree_algorithms::verify_recursion(node_ptr n,std::size_t & count,std::size_t & height)
```

AST · строки 437–483

```
439 Если (!n)
440   Записывает в count значение 0
441   Записывает в height значение 0
442   Возвращает true
444 Объявляет — std::size_t leftcount, rightcount;
445 Объявляет — std::size_t leftheight, rightheight;
446 Если (!verify_recursion(NodeTraits::get_left (n), leftcount, leftheight) || !verify_recursion(NodeTraits::get_right(n), rightcount, rightheight) )
448   Возвращает false
450 Записывает в count значение 1u + leftcount + rightcount
451 Записывает в height значение 1u + (leftheight > rightheight ? leftheight : rightheight)
454 Если (rightheight == leftheight)
455   Если (NodeTraits::get_balance(n) != NodeTraits::zero())
456     Вызывает BOOST_ASSERT(0)
457     Возвращает false
461 Иначе
461   Если (rightheight > leftheight)
462     Если (rightheight - leftheight > 1 )
463       Вызывает BOOST_ASSERT(0)
464       Возвращает false
466     Иначе
466       Если (NodeTraits::get_balance(n) != NodeTraits::positive())
467         Вызывает BOOST_ASSERT(0)
468         Возвращает false
472   Иначе
473     Если (leftheight - rightheight > 1 )
474       Вызывает BOOST_ASSERT(0)
475       Возвращает false
477     Иначе
477       Если (NodeTraits::get_balance(n) != NodeTraits::negative())
478         Вызывает BOOST_ASSERT(0)
479         Возвращает false
482 Возвращает true
```

<a id="sym-1673564"></a>

## boost::intrusive::avltree_algorithms::rebalance_after_erasure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 485 · function

```
void boost::intrusive::avltree_algorithms::rebalance_after_erasure(node_ptr header,node_ptr z,const typename bstree_algo::data_for_rebalance & info)
```

AST · строки 485–493

```
488 Если (info.y != z)
489   Вызывает NodeTraits::set_balance(info.y, NodeTraits::get_balance(z))
492 Вызывает rebalance_after_erasure_restore_invariants(header, info.x, info.x_parent)
```

<a id="sym-1673565"></a>

## boost::intrusive::avltree_algorithms::rebalance_after_erasure_restore_invariants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 495 · function

```
void boost::intrusive::avltree_algorithms::rebalance_after_erasure_restore_invariants(node_ptr header,node_ptr x,node_ptr x_parent)
```

AST · строки 495–561

```
497 Цикл — for ( node_ptr root = NodeTraits::get_parent(header) ; x != root ; root = NodeTraits::get_parent(header), x_parent = NodeTraits::get_parent(x))
500   Объявляет — const balance x_parent_balance = NodeTraits::get_balance(x_parent);
503   Объявляет — const node_ptr x_parent_left (NodeTraits::get_left(x_parent));
504   Объявляет — const node_ptr x_parent_right(NodeTraits::get_right(x_parent));
506   Если (x_parent_balance == NodeTraits::zero())
507     Вызывает NodeTraits::set_balance( x_parent, x == x_parent_right ? NodeTraits::negative() : NodeTraits::positive() )
508     Выходит из ближайшего цикла или switch — break;
510   Иначе
510     Если (x_parent_balance == NodeTraits::negative())
511       Если (x == x_parent_left)
512         Вызывает NodeTraits::set_balance(x_parent, NodeTraits::zero())
513         Записывает в x значение x_parent
515       Иначе
517         Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(x_parent_left)
518         Если (NodeTraits::get_balance(x_parent_left) == NodeTraits::positive())
520           Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_right(x_parent_left))
521           Записывает в x значение avl_rotate_left_right(x_parent, x_parent_left, header)
523         Иначе
524           Вызывает avl_rotate_right(x_parent, x_parent_left, header)
525           Записывает в x значение x_parent_left
529         Если (NodeTraits::get_balance(x) == NodeTraits::positive())
530           Выходит из ближайшего цикла или switch — break;
534     Иначе
534       Если (x_parent_balance == NodeTraits::positive())
535         Если (x == x_parent_right)
536           Вызывает NodeTraits::set_balance(x_parent, NodeTraits::zero())
537           Записывает в x значение x_parent
539         Иначе
541           Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(x_parent_right)
542           Если (NodeTraits::get_balance(x_parent_right) == NodeTraits::negative())
544             Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(NodeTraits::get_left(x_parent_right))
545             Записывает в x значение avl_rotate_right_left(x_parent, x_parent_right, header)
547           Иначе
548             Вызывает avl_rotate_left(x_parent, x_parent_right, header)
549             Записывает в x значение x_parent_right
552           Если (NodeTraits::get_balance(x) == NodeTraits::negative())
553             Выходит из ближайшего цикла или switch — break;
557       Иначе
558         Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(false)
```

<a id="sym-1673566"></a>

## boost::intrusive::avltree_algorithms::rebalance_after_insertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 563 · function

```
void boost::intrusive::avltree_algorithms::rebalance_after_insertion(node_ptr header,node_ptr x)
```

AST · строки 563–606

```
565 Вызывает NodeTraits::set_balance(x, NodeTraits::zero())
567 Цикл — for(node_ptr root = NodeTraits::get_parent(header); x != root; root = NodeTraits::get_parent(header))
568   Объявляет — node_ptr const x_parent(NodeTraits::get_parent(x));
569   Объявляет — node_ptr const x_parent_left(NodeTraits::get_left(x_parent));
570   Объявляет — const balance x_parent_balance = NodeTraits::get_balance(x_parent);
571   Объявляет — const bool x_is_leftchild(x == x_parent_left);
572   Если (x_parent_balance == NodeTraits::zero())
575     Вызывает NodeTraits::set_balance( x_parent, x_is_leftchild ? NodeTraits::negative() : NodeTraits::positive() )
576     Записывает в x значение x_parent
578   Иначе
578     Если (x_parent_balance == NodeTraits::positive())
580       Если (x_is_leftchild)
581         Вызывает NodeTraits::set_balance(x_parent, NodeTraits::zero())
582       Иначе
583         Если (NodeTraits::get_balance(x) == NodeTraits::negative())
584           Вызывает avl_rotate_right_left(x_parent, x, header)
585         Иначе
586           Вызывает avl_rotate_left(x_parent, x, header)
588       Выходит из ближайшего цикла или switch — break;
590     Иначе
590       Если (x_parent_balance == NodeTraits::negative())
592         Если (x_is_leftchild)
593           Если (NodeTraits::get_balance(x) == NodeTraits::positive())
594             Вызывает avl_rotate_left_right(x_parent, x, header)
595           Иначе
596             Вызывает avl_rotate_right(x_parent, x, header)
598         Иначе
599           Вызывает NodeTraits::set_balance(x_parent, NodeTraits::zero())
600         Выходит из ближайшего цикла или switch — break;
602       Иначе
603         Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(false)
```

<a id="sym-1673567"></a>

## boost::intrusive::avltree_algorithms::left_right_balancing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 608 · function

```
void boost::intrusive::avltree_algorithms::left_right_balancing(node_ptr a,node_ptr b,node_ptr c)
```

AST · строки 608–631

```
611 Объявляет — const balance c_balance = NodeTraits::get_balance(c);
612 Объявляет — const balance zero_balance = NodeTraits::zero();
613 Объявляет — const balance posi_balance = NodeTraits::positive();
614 Объявляет — const balance nega_balance = NodeTraits::negative();
615 Вызывает NodeTraits::set_balance(c, zero_balance)
616 Если (c_balance == nega_balance)
617   Вызывает NodeTraits::set_balance(a, posi_balance)
618   Вызывает NodeTraits::set_balance(b, zero_balance)
620 Иначе
620   Если (c_balance == zero_balance)
621     Вызывает NodeTraits::set_balance(a, zero_balance)
622     Вызывает NodeTraits::set_balance(b, zero_balance)
624   Иначе
624     Если (c_balance == posi_balance)
625       Вызывает NodeTraits::set_balance(a, zero_balance)
626       Вызывает NodeTraits::set_balance(b, nega_balance)
628     Иначе
629       Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(false)
```

<a id="sym-1673568"></a>

## boost::intrusive::avltree_algorithms::avl_rotate_left_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 633 · function

```
node_ptr boost::intrusive::avltree_algorithms::avl_rotate_left_right(const node_ptr a,const node_ptr a_oldleft,node_ptr hdr)
```

AST · строки 633–651

```
644 Объявляет — const node_ptr c = NodeTraits::get_right(a_oldleft);
645 Вызывает bstree_algo::rotate_left_no_parent_fix(a_oldleft, c)
648 Вызывает bstree_algo::rotate_right(a, c, NodeTraits::get_parent(a), hdr)
649 Вызывает left_right_balancing(a, a_oldleft, c)
650 Возвращает c
```

<a id="sym-1673569"></a>

## boost::intrusive::avltree_algorithms::avl_rotate_right_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 653 · function

```
node_ptr boost::intrusive::avltree_algorithms::avl_rotate_right_left(const node_ptr a,const node_ptr a_oldright,node_ptr hdr)
```

AST · строки 653–671

```
664 Объявляет — const node_ptr c (NodeTraits::get_left(a_oldright));
665 Вызывает bstree_algo::rotate_right_no_parent_fix(a_oldright, c)
668 Вызывает bstree_algo::rotate_left(a, c, NodeTraits::get_parent(a), hdr)
669 Вызывает left_right_balancing(a_oldright, a, c)
670 Возвращает c
```

<a id="sym-1673570"></a>

## boost::intrusive::avltree_algorithms::avl_rotate_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 673 · function

```
void boost::intrusive::avltree_algorithms::avl_rotate_left(node_ptr x,node_ptr x_oldright,node_ptr hdr)
```

AST · строки 673–686

```
675 Вызывает bstree_algo::rotate_left(x, x_oldright, NodeTraits::get_parent(x), hdr)
678 Если (NodeTraits::get_balance(x_oldright) == NodeTraits::positive())
679   Вызывает NodeTraits::set_balance(x, NodeTraits::zero())
680   Вызывает NodeTraits::set_balance(x_oldright, NodeTraits::zero())
682 Иначе
683   Вызывает NodeTraits::set_balance(x, NodeTraits::positive())
684   Вызывает NodeTraits::set_balance(x_oldright, NodeTraits::negative())
```

<a id="sym-1673571"></a>

## boost::intrusive::avltree_algorithms::avl_rotate_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/avltree_algorithms.hpp, строка 688 · function

```
void boost::intrusive::avltree_algorithms::avl_rotate_right(node_ptr x,node_ptr x_oldleft,node_ptr hdr)
```

AST · строки 688–701

```
690 Вызывает bstree_algo::rotate_right(x, x_oldleft, NodeTraits::get_parent(x), hdr)
693 Если (NodeTraits::get_balance(x_oldleft) == NodeTraits::negative())
694   Вызывает NodeTraits::set_balance(x, NodeTraits::zero())
695   Вызывает NodeTraits::set_balance(x_oldleft, NodeTraits::zero())
697 Иначе
698   Вызывает NodeTraits::set_balance(x, NodeTraits::negative())
699   Вызывает NodeTraits::set_balance(x_oldleft, NodeTraits::positive())
```

<a id="sym-1673572"></a>

## boost::intrusive::bs_set_impl::bs_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 88 · function

```
boost::intrusive::bs_set_impl::bs_set_impl()
```

AST · строки 88–90

```
89 Инициализирует — : tree_type()
90 Пустое тело функции.
```

<a id="sym-1673573"></a>

## boost::intrusive::bs_set_impl::bs_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 93 · function

```
boost::intrusive::bs_set_impl::bs_set_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 93–95

```
94 Инициализирует — : tree_type(cmp, v_traits)
95 Пустое тело функции.
```

<a id="sym-1673574"></a>

## boost::intrusive::bs_set_impl::bs_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 99 · function

```
boost::intrusive::bs_set_impl::bs_set_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 99–103

```
102 Инициализирует — : tree_type(true, b, e, cmp, v_traits)
103 Пустое тело функции.
```

<a id="sym-1673575"></a>

## boost::intrusive::bs_set_impl::bs_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 106 · function

```
boost::intrusive::bs_set_impl::bs_set_impl(BOOST_RV_REF (bs_set_impl)x)
```

Границы Ctags · строки 106–108

```
108 Пустое тело функции.
```

<a id="sym-1673576"></a>

## boost::intrusive::bs_set_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 111 · function

```
bs_set_impl & boost::intrusive::bs_set_impl::operator =(BOOST_RV_REF (bs_set_impl)x)
```

Границы Ctags · строки 111–112

```
112 Возвращает static_cast<bs_set_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1673577"></a>

## boost::intrusive::bs_set_impl::~bs_set_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 116 · prototype

```
boost::intrusive::bs_set_impl::~bs_set_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::~bstree()
```

<a id="sym-1673578"></a>

## boost::intrusive::bs_set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 119 · prototype

```
iterator boost::intrusive::bs_set_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()
```

<a id="sym-1673579"></a>

## boost::intrusive::bs_set_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 122 · prototype

```
const_iterator boost::intrusive::bs_set_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()const
```

<a id="sym-1673580"></a>

## boost::intrusive::bs_set_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 125 · prototype

```
const_iterator boost::intrusive::bs_set_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cbegin()const
```

<a id="sym-1673581"></a>

## boost::intrusive::bs_set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 128 · prototype

```
iterator boost::intrusive::bs_set_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()
```

<a id="sym-1673582"></a>

## boost::intrusive::bs_set_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 131 · prototype

```
const_iterator boost::intrusive::bs_set_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()const
```

<a id="sym-1673583"></a>

## boost::intrusive::bs_set_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 134 · prototype

```
const_iterator boost::intrusive::bs_set_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cend()const
```

<a id="sym-1673584"></a>

## boost::intrusive::bs_set_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 137 · prototype

```
reverse_iterator boost::intrusive::bs_set_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()
```

<a id="sym-1673585"></a>

## boost::intrusive::bs_set_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 140 · prototype

```
const_reverse_iterator boost::intrusive::bs_set_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()const
```

<a id="sym-1673586"></a>

## boost::intrusive::bs_set_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 143 · prototype

```
const_reverse_iterator boost::intrusive::bs_set_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crbegin()const
```

<a id="sym-1673587"></a>

## boost::intrusive::bs_set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 146 · prototype

```
reverse_iterator boost::intrusive::bs_set_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()
```

<a id="sym-1673588"></a>

## boost::intrusive::bs_set_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 149 · prototype

```
const_reverse_iterator boost::intrusive::bs_set_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()const
```

<a id="sym-1673589"></a>

## boost::intrusive::bs_set_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 152 · prototype

```
const_reverse_iterator boost::intrusive::bs_set_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crend()const
```

<a id="sym-1673590"></a>

## boost::intrusive::bs_set_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 155 · prototype

```
iterator boost::intrusive::bs_set_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()
```

<a id="sym-1673591"></a>

## boost::intrusive::bs_set_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 158 · prototype

```
const_iterator boost::intrusive::bs_set_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()const
```

<a id="sym-1673592"></a>

## boost::intrusive::bs_set_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 161 · prototype

```
const_iterator boost::intrusive::bs_set_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::croot()const
```

<a id="sym-1673593"></a>

## boost::intrusive::bs_set_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 164 · prototype

```
bs_set_impl & boost::intrusive::bs_set_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(iterator)
```

<a id="sym-1673594"></a>

## boost::intrusive::bs_set_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 167 · prototype

```
const bs_set_impl & boost::intrusive::bs_set_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(const_iterator)
```

<a id="sym-1673595"></a>

## boost::intrusive::bs_set_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 170 · prototype

```
bs_set_impl & boost::intrusive::bs_set_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(iterator)
```

<a id="sym-1673596"></a>

## boost::intrusive::bs_set_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 173 · prototype

```
const bs_set_impl & boost::intrusive::bs_set_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(const_iterator)
```

<a id="sym-1673597"></a>

## boost::intrusive::bs_set_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 176 · prototype

```
key_compare boost::intrusive::bs_set_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::key_comp()const
```

<a id="sym-1673598"></a>

## boost::intrusive::bs_set_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 179 · prototype

```
value_compare boost::intrusive::bs_set_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::value_comp()const
```

<a id="sym-1673599"></a>

## boost::intrusive::bs_set_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 182 · prototype

```
bool boost::intrusive::bs_set_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::empty()const
```

<a id="sym-1673600"></a>

## boost::intrusive::bs_set_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 185 · prototype

```
size_type boost::intrusive::bs_set_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::size()const
```

<a id="sym-1673601"></a>

## boost::intrusive::bs_set_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 188 · prototype

```
void boost::intrusive::bs_set_impl::swap(bs_set_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::swap
```

<a id="sym-1673602"></a>

## boost::intrusive::bs_set_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 192 · prototype

```
void boost::intrusive::bs_set_impl::clone_from(const bs_set_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clone_from(const bstree&,Cloner,Disposer)
```

<a id="sym-1673603"></a>

## boost::intrusive::bs_set_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 202 · function

```
void boost::intrusive::bs_set_impl::clone_from(BOOST_RV_REF (bs_set_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 202–203

```
203 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1673604"></a>

## boost::intrusive::bs_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 206 · function

```
std::pair<iterator,bool> boost::intrusive::bs_set_impl::insert(reference value)
```

Возвращает результат tree_type::insert_unique с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–207

```
207 Возвращает tree_type::insert_unique(value)
```

<a id="sym-1673605"></a>

## boost::intrusive::bs_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 210 · function

```
iterator boost::intrusive::bs_set_impl::insert(const_iterator hint,reference value)
```

Возвращает результат tree_type::insert_unique с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–211

```
211 Возвращает tree_type::insert_unique(hint, value)
```

<a id="sym-1673606"></a>

## boost::intrusive::bs_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 214 · function

```
std::pair<iterator,bool> boost::intrusive::bs_set_impl::insert_check(const key_type & key,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами key, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–216

```
216 Возвращает tree_type::insert_unique_check(key, commit_data)
```

<a id="sym-1673607"></a>

## boost::intrusive::bs_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 219 · function

```
std::pair<iterator,bool> boost::intrusive::bs_set_impl::insert_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами hint, key, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
222 Возвращает tree_type::insert_unique_check(hint, key, commit_data)
```

<a id="sym-1673608"></a>

## boost::intrusive::bs_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 226 · function

```
std::pair<iterator,bool> boost::intrusive::bs_set_impl::insert_check(const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами key, comp, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–228

```
228 Возвращает tree_type::insert_unique_check(key, comp, commit_data)
```

<a id="sym-1673609"></a>

## boost::intrusive::bs_set_impl::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 232 · function

```
std::pair<iterator,bool> boost::intrusive::bs_set_impl::insert_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_check с аргументами hint, key, comp, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
235 Возвращает tree_type::insert_unique_check(hint, key, comp, commit_data)
```

<a id="sym-1673610"></a>

## boost::intrusive::bs_set_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 239 · function

```
void boost::intrusive::bs_set_impl::insert(Iterator b,Iterator e)
```

Передаёт управление tree_type::insert_unique с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 239–240

```
240 Вызывает tree_type::insert_unique(b, e)
```

<a id="sym-1673611"></a>

## boost::intrusive::bs_set_impl::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 243 · function

```
iterator boost::intrusive::bs_set_impl::insert_commit(reference value,const insert_commit_data & commit_data)
```

Возвращает результат tree_type::insert_unique_commit с аргументами value, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–244

```
244 Возвращает tree_type::insert_unique_commit(value, commit_data)
```

<a id="sym-1673612"></a>

## boost::intrusive::bs_set_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 248 · prototype

```
iterator boost::intrusive::bs_set_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_before
```

<a id="sym-1673613"></a>

## boost::intrusive::bs_set_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 251 · prototype

```
void boost::intrusive::bs_set_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::push_back
```

<a id="sym-1673614"></a>

## boost::intrusive::bs_set_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 254 · prototype

```
void boost::intrusive::bs_set_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::push_front
```

<a id="sym-1673615"></a>

## boost::intrusive::bs_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 257 · prototype

```
iterator boost::intrusive::bs_set_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const_iterator)
```

<a id="sym-1673616"></a>

## boost::intrusive::bs_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 260 · prototype

```
iterator boost::intrusive::bs_set_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const_iterator,const_iterator)
```

<a id="sym-1673617"></a>

## boost::intrusive::bs_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 263 · prototype

```
size_type boost::intrusive::bs_set_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const key_type &)
```

<a id="sym-1673618"></a>

## boost::intrusive::bs_set_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 267 · prototype

```
size_type boost::intrusive::bs_set_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673619"></a>

## boost::intrusive::bs_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 271 · prototype

```
iterator boost::intrusive::bs_set_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1673620"></a>

## boost::intrusive::bs_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 275 · prototype

```
iterator boost::intrusive::bs_set_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1673621"></a>

## boost::intrusive::bs_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 279 · prototype

```
size_type boost::intrusive::bs_set_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1673622"></a>

## boost::intrusive::bs_set_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 283 · prototype

```
size_type boost::intrusive::bs_set_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1673623"></a>

## boost::intrusive::bs_set_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 286 · prototype

```
void boost::intrusive::bs_set_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clear
```

<a id="sym-1673624"></a>

## boost::intrusive::bs_set_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 290 · prototype

```
void boost::intrusive::bs_set_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clear_and_dispose
```

<a id="sym-1673625"></a>

## boost::intrusive::bs_set_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 295 · function

```
size_type boost::intrusive::bs_set_impl::count(const key_type & key) const
```

AST · строки 295–296

```
296 Возвращает static_cast<size_type>(this->tree_type::find(key) != this->tree_type::cend())
```

<a id="sym-1673626"></a>

## boost::intrusive::bs_set_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 300 · function

```
size_type boost::intrusive::bs_set_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 300–301

```
301 Возвращает static_cast<size_type>(this->tree_type::find(key, comp) != this->tree_type::cend())
```

<a id="sym-1673627"></a>

## boost::intrusive::bs_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 306 · prototype

```
iterator boost::intrusive::bs_set_impl::lower_bound(const key_type &)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)
```

<a id="sym-1673628"></a>

## boost::intrusive::bs_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 310 · prototype

```
iterator boost::intrusive::bs_set_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673629"></a>

## boost::intrusive::bs_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 313 · prototype

```
const_iterator boost::intrusive::bs_set_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)const
```

<a id="sym-1673630"></a>

## boost::intrusive::bs_set_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 317 · prototype

```
const_iterator boost::intrusive::bs_set_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673631"></a>

## boost::intrusive::bs_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 320 · prototype

```
iterator boost::intrusive::bs_set_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)
```

<a id="sym-1673632"></a>

## boost::intrusive::bs_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 324 · prototype

```
iterator boost::intrusive::bs_set_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673633"></a>

## boost::intrusive::bs_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 327 · prototype

```
const_iterator boost::intrusive::bs_set_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)const
```

<a id="sym-1673634"></a>

## boost::intrusive::bs_set_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 331 · prototype

```
const_iterator boost::intrusive::bs_set_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673635"></a>

## boost::intrusive::bs_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 334 · prototype

```
iterator boost::intrusive::bs_set_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)
```

<a id="sym-1673636"></a>

## boost::intrusive::bs_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 338 · prototype

```
iterator boost::intrusive::bs_set_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673637"></a>

## boost::intrusive::bs_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 341 · prototype

```
const_iterator boost::intrusive::bs_set_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)const
```

<a id="sym-1673638"></a>

## boost::intrusive::bs_set_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 345 · prototype

```
const_iterator boost::intrusive::bs_set_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673639"></a>

## boost::intrusive::bs_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 350 · function

```
std::pair<iterator,iterator> boost::intrusive::bs_set_impl::equal_range(const key_type & key)
```

Возвращает результат this->tree_type::lower_bound_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–351

```
351 Возвращает this->tree_type::lower_bound_range(key)
```

<a id="sym-1673640"></a>

## boost::intrusive::bs_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 355 · function

```
std::pair<iterator,iterator> boost::intrusive::bs_set_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Возвращает результат this->tree_type::equal_range с аргументами key, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–356

```
356 Возвращает this->tree_type::equal_range(key, comp)
```

<a id="sym-1673641"></a>

## boost::intrusive::bs_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 360 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::bs_set_impl::equal_range(const key_type & key) const
```

Возвращает результат this->tree_type::lower_bound_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–361

```
361 Возвращает this->tree_type::lower_bound_range(key)
```

<a id="sym-1673642"></a>

## boost::intrusive::bs_set_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 366 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::bs_set_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Возвращает результат this->tree_type::equal_range с аргументами key, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–367

```
367 Возвращает this->tree_type::equal_range(key, comp)
```

<a id="sym-1673643"></a>

## boost::intrusive::bs_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 372 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bs_set_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const key_type&,const key_type&,bool,bool)
```

<a id="sym-1673644"></a>

## boost::intrusive::bs_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 377 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bs_set_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1673645"></a>

## boost::intrusive::bs_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 382 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bs_set_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673646"></a>

## boost::intrusive::bs_set_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 386 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bs_set_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1673647"></a>

## boost::intrusive::bs_set_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 390 · prototype

```
iterator boost::intrusive::bs_set_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(reference)
```

<a id="sym-1673648"></a>

## boost::intrusive::bs_set_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 393 · prototype

```
const_iterator boost::intrusive::bs_set_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(const_reference)
```

<a id="sym-1673649"></a>

## boost::intrusive::bs_set_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 396 · prototype

```
iterator boost::intrusive::bs_set_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(reference)
```

<a id="sym-1673650"></a>

## boost::intrusive::bs_set_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 399 · prototype

```
const_iterator boost::intrusive::bs_set_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(const_reference)const
```

<a id="sym-1673651"></a>

## boost::intrusive::bs_set_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 402 · prototype

```
void boost::intrusive::bs_set_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::init_node(reference)
```

<a id="sym-1673652"></a>

## boost::intrusive::bs_set_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 405 · prototype

```
pointer boost::intrusive::bs_set_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::unlink_leftmost_without_rebalance
```

<a id="sym-1673653"></a>

## boost::intrusive::bs_set_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 408 · prototype

```
void boost::intrusive::bs_set_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::replace_node
```

<a id="sym-1673654"></a>

## boost::intrusive::bs_set_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 411 · prototype

```
void boost::intrusive::bs_set_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::remove_node
```

<a id="sym-1673655"></a>

## boost::intrusive::bs_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 415 · prototype

```
void boost::intrusive::bs_set_impl::merge(bs_set<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_unique
```

<a id="sym-1673656"></a>

## boost::intrusive::bs_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 419 · prototype

```
void boost::intrusive::bs_set_impl::merge(bs_multiset<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_unique
```

<a id="sym-1673657"></a>

## boost::intrusive::bs_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 424 · function

```
void boost::intrusive::bs_set_impl::merge(bs_set_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_unique с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–425

```
425 Возвращает tree_type::merge_unique(source)
```

<a id="sym-1673658"></a>

## boost::intrusive::bs_set_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 429 · function

```
void boost::intrusive::bs_set_impl::merge(bs_multiset_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_unique с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–430

```
430 Возвращает tree_type::merge_unique(source)
```

<a id="sym-1673659"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 438 · prototype

```
bool boost::intrusive::operator !=(const bs_set_impl<T,Options...> & x,const bs_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673660"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 441 · prototype

```
bool boost::intrusive::operator >(const bs_set_impl<T,Options...> & x,const bs_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673661"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 444 · prototype

```
bool boost::intrusive::operator <=(const bs_set_impl<T,Options...> & x,const bs_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673662"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 447 · prototype

```
bool boost::intrusive::operator >=(const bs_set_impl<T,Options...> & x,const bs_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673663"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 450 · prototype

```
void boost::intrusive::swap(bs_set_impl<T,Options...> & x,bs_set_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673664"></a>

## boost::intrusive::bs_set::bs_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 524 · function

```
boost::intrusive::bs_set::bs_set()
```

AST · строки 524–526

```
525 Инициализирует — : Base()
526 Пустое тело функции.
```

<a id="sym-1673665"></a>

## boost::intrusive::bs_set::bs_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 528 · function

```
boost::intrusive::bs_set::bs_set(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 528–530

```
529 Инициализирует — : Base(cmp, v_traits)
530 Пустое тело функции.
```

<a id="sym-1673666"></a>

## boost::intrusive::bs_set::bs_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 533 · function

```
boost::intrusive::bs_set::bs_set(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 533–537

```
536 Инициализирует — : Base(b, e, cmp, v_traits)
537 Пустое тело функции.
```

<a id="sym-1673667"></a>

## boost::intrusive::bs_set::bs_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 539 · function

```
boost::intrusive::bs_set::bs_set(BOOST_RV_REF (bs_set)x)
```

AST · строки 539–541

```
540 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
541 Пустое тело функции.
```

<a id="sym-1673668"></a>

## boost::intrusive::bs_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 543 · function

```
bs_set & boost::intrusive::bs_set::operator =(BOOST_RV_REF (bs_set)x)
```

Границы Ctags с фрагментами · строки 543–544

```
544 Возвращает static_cast<bs_set &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1673669"></a>

## boost::intrusive::bs_set::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 547 · function

```
void boost::intrusive::bs_set::clone_from(const bs_set & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 547–548

```
548 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1673670"></a>

## boost::intrusive::bs_set::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 551 · function

```
void boost::intrusive::bs_set::clone_from(BOOST_RV_REF (bs_set)src,Cloner cloner,Disposer disposer)
```

AST · строки 551–552

```
552 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1673671"></a>

## boost::intrusive::bs_set::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 555 · function

```
BOOST_INTRUSIVE_NO_DANGLING bs_set & boost::intrusive::bs_set::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 555–556

```
556 Возвращает static_cast<bs_set &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673672"></a>

## boost::intrusive::bs_set::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 559 · function

```
BOOST_INTRUSIVE_NO_DANGLING const bs_set & boost::intrusive::bs_set::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 559–560

```
560 Возвращает static_cast<const bs_set &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673673"></a>

## boost::intrusive::bs_set::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 563 · function

```
BOOST_INTRUSIVE_NO_DANGLING bs_set & boost::intrusive::bs_set::container_from_iterator(iterator it)
```

Границы Ctags · строки 563–564

```
564 Возвращает static_cast<bs_set &>(Base::container_from_iterator(it))
```

<a id="sym-1673674"></a>

## boost::intrusive::bs_set::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 567 · function

```
BOOST_INTRUSIVE_NO_DANGLING const bs_set & boost::intrusive::bs_set::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 567–568

```
568 Возвращает static_cast<const bs_set &>(Base::container_from_iterator(it))
```

<a id="sym-1673675"></a>

## boost::intrusive::bs_multiset_impl::bs_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 628 · function

```
boost::intrusive::bs_multiset_impl::bs_multiset_impl()
```

AST · строки 628–630

```
629 Инициализирует — : tree_type()
630 Пустое тело функции.
```

<a id="sym-1673676"></a>

## boost::intrusive::bs_multiset_impl::bs_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 633 · function

```
boost::intrusive::bs_multiset_impl::bs_multiset_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 633–635

```
634 Инициализирует — : tree_type(cmp, v_traits)
635 Пустое тело функции.
```

<a id="sym-1673677"></a>

## boost::intrusive::bs_multiset_impl::bs_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 639 · function

```
boost::intrusive::bs_multiset_impl::bs_multiset_impl(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 639–643

```
642 Инициализирует — : tree_type(false, b, e, cmp, v_traits)
643 Пустое тело функции.
```

<a id="sym-1673678"></a>

## boost::intrusive::bs_multiset_impl::bs_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 646 · function

```
boost::intrusive::bs_multiset_impl::bs_multiset_impl(BOOST_RV_REF (bs_multiset_impl)x)
```

Границы Ctags · строки 646–648

```
648 Пустое тело функции.
```

<a id="sym-1673679"></a>

## boost::intrusive::bs_multiset_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 651 · function

```
bs_multiset_impl & boost::intrusive::bs_multiset_impl::operator =(BOOST_RV_REF (bs_multiset_impl)x)
```

Границы Ctags · строки 651–652

```
652 Возвращает static_cast<bs_multiset_impl&>(tree_type::operator=(BOOST_MOVE_BASE(tree_type, x)))
```

<a id="sym-1673680"></a>

## boost::intrusive::bs_multiset_impl::~bs_multiset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 656 · prototype

```
boost::intrusive::bs_multiset_impl::~bs_multiset_impl()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::~bstree()
```

<a id="sym-1673681"></a>

## boost::intrusive::bs_multiset_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 659 · prototype

```
iterator boost::intrusive::bs_multiset_impl::begin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()
```

<a id="sym-1673682"></a>

## boost::intrusive::bs_multiset_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 662 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::begin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::begin()const
```

<a id="sym-1673683"></a>

## boost::intrusive::bs_multiset_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 665 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::cbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cbegin()const
```

<a id="sym-1673684"></a>

## boost::intrusive::bs_multiset_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 668 · prototype

```
iterator boost::intrusive::bs_multiset_impl::end()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()
```

<a id="sym-1673685"></a>

## boost::intrusive::bs_multiset_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 671 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::end() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::end()const
```

<a id="sym-1673686"></a>

## boost::intrusive::bs_multiset_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 674 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::cend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::cend()const
```

<a id="sym-1673687"></a>

## boost::intrusive::bs_multiset_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 677 · prototype

```
reverse_iterator boost::intrusive::bs_multiset_impl::rbegin()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()
```

<a id="sym-1673688"></a>

## boost::intrusive::bs_multiset_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 680 · prototype

```
const_reverse_iterator boost::intrusive::bs_multiset_impl::rbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rbegin()const
```

<a id="sym-1673689"></a>

## boost::intrusive::bs_multiset_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 683 · prototype

```
const_reverse_iterator boost::intrusive::bs_multiset_impl::crbegin() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crbegin()const
```

<a id="sym-1673690"></a>

## boost::intrusive::bs_multiset_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 686 · prototype

```
reverse_iterator boost::intrusive::bs_multiset_impl::rend()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()
```

<a id="sym-1673691"></a>

## boost::intrusive::bs_multiset_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 689 · prototype

```
const_reverse_iterator boost::intrusive::bs_multiset_impl::rend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::rend()const
```

<a id="sym-1673692"></a>

## boost::intrusive::bs_multiset_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 692 · prototype

```
const_reverse_iterator boost::intrusive::bs_multiset_impl::crend() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::crend()const
```

<a id="sym-1673693"></a>

## boost::intrusive::bs_multiset_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 695 · prototype

```
iterator boost::intrusive::bs_multiset_impl::root()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()
```

<a id="sym-1673694"></a>

## boost::intrusive::bs_multiset_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 698 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::root() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::root()const
```

<a id="sym-1673695"></a>

## boost::intrusive::bs_multiset_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 701 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::croot() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::croot()const
```

<a id="sym-1673696"></a>

## boost::intrusive::bs_multiset_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 704 · prototype

```
bs_multiset_impl & boost::intrusive::bs_multiset_impl::container_from_end_iterator(iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(iterator)
```

<a id="sym-1673697"></a>

## boost::intrusive::bs_multiset_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 707 · prototype

```
const bs_multiset_impl & boost::intrusive::bs_multiset_impl::container_from_end_iterator(const_iterator end_iterator)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_end_iterator(const_iterator)
```

<a id="sym-1673698"></a>

## boost::intrusive::bs_multiset_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 710 · prototype

```
bs_multiset_impl & boost::intrusive::bs_multiset_impl::container_from_iterator(iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(iterator)
```

<a id="sym-1673699"></a>

## boost::intrusive::bs_multiset_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 713 · prototype

```
const bs_multiset_impl & boost::intrusive::bs_multiset_impl::container_from_iterator(const_iterator it)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::container_from_iterator(const_iterator)
```

<a id="sym-1673700"></a>

## boost::intrusive::bs_multiset_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 716 · prototype

```
key_compare boost::intrusive::bs_multiset_impl::key_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::key_comp()const
```

<a id="sym-1673701"></a>

## boost::intrusive::bs_multiset_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 719 · prototype

```
value_compare boost::intrusive::bs_multiset_impl::value_comp() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::value_comp()const
```

<a id="sym-1673702"></a>

## boost::intrusive::bs_multiset_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 722 · prototype

```
bool boost::intrusive::bs_multiset_impl::empty() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::empty()const
```

<a id="sym-1673703"></a>

## boost::intrusive::bs_multiset_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 725 · prototype

```
size_type boost::intrusive::bs_multiset_impl::size() const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::size()const
```

<a id="sym-1673704"></a>

## boost::intrusive::bs_multiset_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 728 · prototype

```
void boost::intrusive::bs_multiset_impl::swap(bs_multiset_impl & other)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::swap
```

<a id="sym-1673705"></a>

## boost::intrusive::bs_multiset_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 732 · prototype

```
void boost::intrusive::bs_multiset_impl::clone_from(const bs_multiset_impl & src,Cloner cloner,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clone_from(const bstree&,Cloner,Disposer)
```

<a id="sym-1673706"></a>

## boost::intrusive::bs_multiset_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 742 · function

```
void boost::intrusive::bs_multiset_impl::clone_from(BOOST_RV_REF (bs_multiset_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 742–743

```
743 Вызывает tree_type::clone_from(BOOST_MOVE_BASE(tree_type, src), cloner, disposer)
```

<a id="sym-1673707"></a>

## boost::intrusive::bs_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 746 · function

```
iterator boost::intrusive::bs_multiset_impl::insert(reference value)
```

Возвращает результат tree_type::insert_equal с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–747

```
747 Возвращает tree_type::insert_equal(value)
```

<a id="sym-1673708"></a>

## boost::intrusive::bs_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 750 · function

```
iterator boost::intrusive::bs_multiset_impl::insert(const_iterator hint,reference value)
```

Возвращает результат tree_type::insert_equal с аргументами hint, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–751

```
751 Возвращает tree_type::insert_equal(hint, value)
```

<a id="sym-1673709"></a>

## boost::intrusive::bs_multiset_impl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 755 · function

```
void boost::intrusive::bs_multiset_impl::insert(Iterator b,Iterator e)
```

Передаёт управление tree_type::insert_equal с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 755–756

```
756 Вызывает tree_type::insert_equal(b, e)
```

<a id="sym-1673710"></a>

## boost::intrusive::bs_multiset_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 760 · prototype

```
iterator boost::intrusive::bs_multiset_impl::insert_before(const_iterator pos,reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::insert_before
```

<a id="sym-1673711"></a>

## boost::intrusive::bs_multiset_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 763 · prototype

```
void boost::intrusive::bs_multiset_impl::push_back(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::push_back
```

<a id="sym-1673712"></a>

## boost::intrusive::bs_multiset_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 766 · prototype

```
void boost::intrusive::bs_multiset_impl::push_front(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::push_front
```

<a id="sym-1673713"></a>

## boost::intrusive::bs_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 769 · prototype

```
iterator boost::intrusive::bs_multiset_impl::erase(const_iterator i)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const_iterator)
```

<a id="sym-1673714"></a>

## boost::intrusive::bs_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 772 · prototype

```
iterator boost::intrusive::bs_multiset_impl::erase(const_iterator b,const_iterator e)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const_iterator,const_iterator)
```

<a id="sym-1673715"></a>

## boost::intrusive::bs_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 775 · prototype

```
size_type boost::intrusive::bs_multiset_impl::erase(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const key_type &)
```

<a id="sym-1673716"></a>

## boost::intrusive::bs_multiset_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 779 · prototype

```
size_type boost::intrusive::bs_multiset_impl::erase(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673717"></a>

## boost::intrusive::bs_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 783 · prototype

```
iterator boost::intrusive::bs_multiset_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const_iterator,Disposer)
```

<a id="sym-1673718"></a>

## boost::intrusive::bs_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 787 · prototype

```
iterator boost::intrusive::bs_multiset_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const_iterator,const_iterator,Disposer)
```

<a id="sym-1673719"></a>

## boost::intrusive::bs_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 791 · prototype

```
size_type boost::intrusive::bs_multiset_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const key_type &, Disposer)
```

<a id="sym-1673720"></a>

## boost::intrusive::bs_multiset_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 795 · prototype

```
size_type boost::intrusive::bs_multiset_impl::erase_and_dispose(const KeyType & key,KeyTypeKeyCompare comp,Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::erase_and_dispose(const KeyType&,KeyTypeKeyCompare,Disposer)
```

<a id="sym-1673721"></a>

## boost::intrusive::bs_multiset_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 798 · prototype

```
void boost::intrusive::bs_multiset_impl::clear()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clear
```

<a id="sym-1673722"></a>

## boost::intrusive::bs_multiset_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 802 · prototype

```
void boost::intrusive::bs_multiset_impl::clear_and_dispose(Disposer disposer)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::clear_and_dispose
```

<a id="sym-1673723"></a>

## boost::intrusive::bs_multiset_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 805 · prototype

```
size_type boost::intrusive::bs_multiset_impl::count(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::count(const key_type &)const
```

<a id="sym-1673724"></a>

## boost::intrusive::bs_multiset_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 809 · prototype

```
size_type boost::intrusive::bs_multiset_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::count(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673725"></a>

## boost::intrusive::bs_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 812 · prototype

```
iterator boost::intrusive::bs_multiset_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)
```

<a id="sym-1673726"></a>

## boost::intrusive::bs_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 816 · prototype

```
iterator boost::intrusive::bs_multiset_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673727"></a>

## boost::intrusive::bs_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 819 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)const
```

<a id="sym-1673728"></a>

## boost::intrusive::bs_multiset_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 823 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673729"></a>

## boost::intrusive::bs_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 826 · prototype

```
iterator boost::intrusive::bs_multiset_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)
```

<a id="sym-1673730"></a>

## boost::intrusive::bs_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 830 · prototype

```
iterator boost::intrusive::bs_multiset_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673731"></a>

## boost::intrusive::bs_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 833 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)const
```

<a id="sym-1673732"></a>

## boost::intrusive::bs_multiset_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 837 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673733"></a>

## boost::intrusive::bs_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 840 · prototype

```
iterator boost::intrusive::bs_multiset_impl::find(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)
```

<a id="sym-1673734"></a>

## boost::intrusive::bs_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 844 · prototype

```
iterator boost::intrusive::bs_multiset_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673735"></a>

## boost::intrusive::bs_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 847 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)const
```

<a id="sym-1673736"></a>

## boost::intrusive::bs_multiset_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 851 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)const
```

<a id="sym-1673737"></a>

## boost::intrusive::bs_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 854 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bs_multiset_impl::equal_range(const key_type & key)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const key_type &)
```

<a id="sym-1673738"></a>

## boost::intrusive::bs_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 858 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bs_multiset_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673739"></a>

## boost::intrusive::bs_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 862 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bs_multiset_impl::equal_range(const key_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673740"></a>

## boost::intrusive::bs_multiset_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 867 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bs_multiset_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673741"></a>

## boost::intrusive::bs_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 870 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bs_multiset_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1673742"></a>

## boost::intrusive::bs_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 875 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bs_multiset_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1673743"></a>

## boost::intrusive::bs_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 880 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bs_multiset_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673744"></a>

## boost::intrusive::bs_multiset_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 884 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bs_multiset_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)const
```

<a id="sym-1673745"></a>

## boost::intrusive::bs_multiset_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 888 · prototype

```
iterator boost::intrusive::bs_multiset_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(reference)
```

<a id="sym-1673746"></a>

## boost::intrusive::bs_multiset_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 891 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::s_iterator_to(const_reference)
```

<a id="sym-1673747"></a>

## boost::intrusive::bs_multiset_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 894 · prototype

```
iterator boost::intrusive::bs_multiset_impl::iterator_to(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(reference)
```

<a id="sym-1673748"></a>

## boost::intrusive::bs_multiset_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 897 · prototype

```
const_iterator boost::intrusive::bs_multiset_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::iterator_to(const_reference)const
```

<a id="sym-1673749"></a>

## boost::intrusive::bs_multiset_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 900 · prototype

```
void boost::intrusive::bs_multiset_impl::init_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::init_node(reference)
```

<a id="sym-1673750"></a>

## boost::intrusive::bs_multiset_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 903 · prototype

```
pointer boost::intrusive::bs_multiset_impl::unlink_leftmost_without_rebalance()
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::unlink_leftmost_without_rebalance
```

<a id="sym-1673751"></a>

## boost::intrusive::bs_multiset_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 906 · prototype

```
void boost::intrusive::bs_multiset_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::replace_node
```

<a id="sym-1673752"></a>

## boost::intrusive::bs_multiset_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 909 · prototype

```
void boost::intrusive::bs_multiset_impl::remove_node(reference value)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::remove_node
```

<a id="sym-1673753"></a>

## boost::intrusive::bs_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 913 · prototype

```
void boost::intrusive::bs_multiset_impl::merge(bs_multiset<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_equal
```

<a id="sym-1673754"></a>

## boost::intrusive::bs_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 917 · prototype

```
void boost::intrusive::bs_multiset_impl::merge(bs_set<T,Options2...> & source)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::merge_equal
```

<a id="sym-1673755"></a>

## boost::intrusive::bs_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 922 · function

```
void boost::intrusive::bs_multiset_impl::merge(bs_multiset_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_equal с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–923

```
923 Возвращает tree_type::merge_equal(source)
```

<a id="sym-1673756"></a>

## boost::intrusive::bs_multiset_impl::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 926 · function

```
void boost::intrusive::bs_multiset_impl::merge(bs_set_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,HeaderHolder> & source)
```

Возвращает результат tree_type::merge_equal с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–927

```
927 Возвращает tree_type::merge_equal(source)
```

<a id="sym-1673757"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 935 · prototype

```
bool boost::intrusive::operator !=(const bs_multiset_impl<T,Options...> & x,const bs_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673758"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 938 · prototype

```
bool boost::intrusive::operator >(const bs_multiset_impl<T,Options...> & x,const bs_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673759"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 941 · prototype

```
bool boost::intrusive::operator <=(const bs_multiset_impl<T,Options...> & x,const bs_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673760"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 944 · prototype

```
bool boost::intrusive::operator >=(const bs_multiset_impl<T,Options...> & x,const bs_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673761"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 947 · prototype

```
void boost::intrusive::swap(bs_multiset_impl<T,Options...> & x,bs_multiset_impl<T,Options...> & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673762"></a>

## boost::intrusive::bs_multiset::bs_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1022 · function

```
boost::intrusive::bs_multiset::bs_multiset()
```

AST · строки 1022–1024

```
1023 Инициализирует — : Base()
1024 Пустое тело функции.
```

<a id="sym-1673763"></a>

## boost::intrusive::bs_multiset::bs_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1026 · function

```
boost::intrusive::bs_multiset::bs_multiset(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 1026–1028

```
1027 Инициализирует — : Base(cmp, v_traits)
1028 Пустое тело функции.
```

<a id="sym-1673764"></a>

## boost::intrusive::bs_multiset::bs_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1031 · function

```
boost::intrusive::bs_multiset::bs_multiset(Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 1031–1035

```
1034 Инициализирует — : Base(b, e, cmp, v_traits)
1035 Пустое тело функции.
```

<a id="sym-1673765"></a>

## boost::intrusive::bs_multiset::bs_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1037 · function

```
boost::intrusive::bs_multiset::bs_multiset(BOOST_RV_REF (bs_multiset)x)
```

AST · строки 1037–1039

```
1038 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
1039 Пустое тело функции.
```

<a id="sym-1673766"></a>

## boost::intrusive::bs_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1041 · function

```
bs_multiset & boost::intrusive::bs_multiset::operator =(BOOST_RV_REF (bs_multiset)x)
```

Границы Ctags с фрагментами · строки 1041–1042

```
1042 Возвращает static_cast<bs_multiset &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1673767"></a>

## boost::intrusive::bs_multiset::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1045 · function

```
void boost::intrusive::bs_multiset::clone_from(const bs_multiset & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 1045–1046

```
1046 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1673768"></a>

## boost::intrusive::bs_multiset::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1049 · function

```
void boost::intrusive::bs_multiset::clone_from(BOOST_RV_REF (bs_multiset)src,Cloner cloner,Disposer disposer)
```

AST · строки 1049–1050

```
1050 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1673769"></a>

## boost::intrusive::bs_multiset::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1053 · function

```
BOOST_INTRUSIVE_NO_DANGLING bs_multiset & boost::intrusive::bs_multiset::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 1053–1054

```
1054 Возвращает static_cast<bs_multiset &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673770"></a>

## boost::intrusive::bs_multiset::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1057 · function

```
BOOST_INTRUSIVE_NO_DANGLING const bs_multiset & boost::intrusive::bs_multiset::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 1057–1058

```
1058 Возвращает static_cast<const bs_multiset &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673771"></a>

## boost::intrusive::bs_multiset::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1061 · function

```
BOOST_INTRUSIVE_NO_DANGLING bs_multiset & boost::intrusive::bs_multiset::container_from_iterator(iterator it)
```

Границы Ctags · строки 1061–1062

```
1062 Возвращает static_cast<bs_multiset &>(Base::container_from_iterator(it))
```

<a id="sym-1673772"></a>

## boost::intrusive::bs_multiset::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set.hpp, строка 1065 · function

```
BOOST_INTRUSIVE_NO_DANGLING const bs_multiset & boost::intrusive::bs_multiset::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 1065–1066

```
1066 Возвращает static_cast<const bs_multiset &>(Base::container_from_iterator(it))
```

<a id="sym-1673773"></a>

## boost::intrusive::bs_set_base_hook::bs_set_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 98 · prototype

```
boost::intrusive::bs_set_base_hook::bs_set_base_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c auto_unlink or \c safe_link
!   initializes the node to an unlinked state.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673774"></a>

## boost::intrusive::bs_set_base_hook::bs_set_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 109 · prototype

```
boost::intrusive::bs_set_base_hook::bs_set_base_hook(const bs_set_base_hook &)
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

<a id="sym-1673775"></a>

## boost::intrusive::bs_set_base_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 119 · prototype

```
bs_set_base_hook & boost::intrusive::bs_set_base_hook::operator =(const bs_set_base_hook &)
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

<a id="sym-1673776"></a>

## boost::intrusive::bs_set_base_hook::~bs_set_base_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 127 · prototype

```
boost::intrusive::bs_set_base_hook::~bs_set_base_hook()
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

<a id="sym-1673777"></a>

## boost::intrusive::bs_set_base_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 141 · prototype

```
void boost::intrusive::bs_set_base_hook::swap_nodes(bs_set_base_hook & other)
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

<a id="sym-1673778"></a>

## boost::intrusive::bs_set_base_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 150 · prototype

```
bool boost::intrusive::bs_set_base_hook::is_linked() const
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

<a id="sym-1673779"></a>

## boost::intrusive::bs_set_base_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 156 · prototype

```
void boost::intrusive::bs_set_base_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673780"></a>

## boost::intrusive::bs_set_member_hook::bs_set_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 221 · prototype

```
boost::intrusive::bs_set_member_hook::bs_set_member_hook()
```

Комментарий исходника

```
! <b>Effects</b>: If link_mode is \c auto_unlink or \c safe_link
!   initializes the node to an unlinked state.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673781"></a>

## boost::intrusive::bs_set_member_hook::bs_set_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 232 · prototype

```
boost::intrusive::bs_set_member_hook::bs_set_member_hook(const bs_set_member_hook &)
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

<a id="sym-1673782"></a>

## boost::intrusive::bs_set_member_hook::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 242 · prototype

```
bs_set_member_hook & boost::intrusive::bs_set_member_hook::operator =(const bs_set_member_hook &)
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

<a id="sym-1673783"></a>

## boost::intrusive::bs_set_member_hook::~bs_set_member_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 250 · prototype

```
boost::intrusive::bs_set_member_hook::~bs_set_member_hook()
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

<a id="sym-1673784"></a>

## boost::intrusive::bs_set_member_hook::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 264 · prototype

```
void boost::intrusive::bs_set_member_hook::swap_nodes(bs_set_member_hook & other)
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

<a id="sym-1673785"></a>

## boost::intrusive::bs_set_member_hook::is_linked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 273 · prototype

```
bool boost::intrusive::bs_set_member_hook::is_linked() const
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

<a id="sym-1673786"></a>

## boost::intrusive::bs_set_member_hook::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bs_set_hook.hpp, строка 279 · prototype

```
void boost::intrusive::bs_set_member_hook::unlink()
```

Комментарий исходника

```
! <b>Effects</b>: Removes the node if it's inserted in a container.
!   This function is only allowed if link_mode is \c auto_unlink.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673787"></a>

## boost::intrusive::bstbase3::holder_t::holder_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 107 · function

```
boost::intrusive::bstbase3::holder_t::holder_t(const ValueTraits & vtraits)
```

AST · строки 107–109

```
108 Инициализирует — : ValueTraits(vtraits)
109 Пустое тело функции.
```

<a id="sym-1673788"></a>

## boost::intrusive::bstbase3::get_tree_base_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 113 · function

```
bstbase3 & boost::intrusive::bstbase3::get_tree_base_from_end_iterator(const const_iterator & end_iterator)
```

Границы Ctags · строки 113–121

```
115 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT(has_container_from_iterator)
116 Объявляет — node_ptr p = end_iterator.pointed_node();
117 Объявляет — header_holder_type* h = header_holder_type::get_holder(p);
118 Объявляет — holder_t *holder = get_parent_from_member<holder_t, header_holder_type>(h, &holder_t::root);
119 Объявляет — bstbase3 *base = get_parent_from_member<bstbase3, holder_t> (holder, &bstbase3::holder);
120 Возвращает *base
```

<a id="sym-1673789"></a>

## boost::intrusive::bstbase3::bstbase3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 123 · function

```
boost::intrusive::bstbase3::bstbase3(const ValueTraits & vtraits)
```

AST · строки 123–127

```
124 Инициализирует — : holder(vtraits)
126 Вызывает node_algorithms::init_header(this->header_ptr())
```

<a id="sym-1673790"></a>

## boost::intrusive::bstbase3::header_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 129 · function

```
node_ptr boost::intrusive::bstbase3::header_ptr()
```

Возвращает результат holder.root.get_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–130

```
130 Возвращает holder.root.get_node()
```

<a id="sym-1673791"></a>

## boost::intrusive::bstbase3::header_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 132 · function

```
const_node_ptr boost::intrusive::bstbase3::header_ptr() const
```

Возвращает результат holder.root.get_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–133

```
133 Возвращает holder.root.get_node()
```

<a id="sym-1673792"></a>

## boost::intrusive::bstbase3::get_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 135 · function

```
const value_traits & boost::intrusive::bstbase3::get_value_traits() const
```

Границы Ctags · строки 135–136

```
136 Возвращает this->holder
```

<a id="sym-1673793"></a>

## boost::intrusive::bstbase3::get_value_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 138 · function

```
value_traits & boost::intrusive::bstbase3::get_value_traits()
```

Границы Ctags · строки 138–139

```
139 Возвращает this->holder
```

<a id="sym-1673794"></a>

## boost::intrusive::bstbase3::priv_value_traits_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 144 · function

```
const_value_traits_ptr boost::intrusive::bstbase3::priv_value_traits_ptr() const
```

AST · строки 144–145

```
145 Возвращает pointer_traits<const_value_traits_ptr>::pointer_to(this->get_value_traits())
```

<a id="sym-1673795"></a>

## boost::intrusive::bstbase3::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 147 · function

```
iterator boost::intrusive::bstbase3::begin()
```

Границы Ctags · строки 147–148

```
148 Возвращает iterator(node_algorithms::begin_node(this->header_ptr()), this->priv_value_traits_ptr())
```

<a id="sym-1673796"></a>

## boost::intrusive::bstbase3::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 150 · function

```
const_iterator boost::intrusive::bstbase3::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150–151

```
151 Возвращает cbegin()
```

<a id="sym-1673797"></a>

## boost::intrusive::bstbase3::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 153 · function

```
const_iterator boost::intrusive::bstbase3::cbegin() const
```

AST · строки 153–154

```
154 Возвращает const_iterator(node_algorithms::begin_node(this->header_ptr()), this->priv_value_traits_ptr())
```

<a id="sym-1673798"></a>

## boost::intrusive::bstbase3::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 156 · function

```
iterator boost::intrusive::bstbase3::end()
```

Границы Ctags · строки 156–157

```
157 Возвращает iterator(node_algorithms::end_node(this->header_ptr()), this->priv_value_traits_ptr())
```

<a id="sym-1673799"></a>

## boost::intrusive::bstbase3::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 159 · function

```
const_iterator boost::intrusive::bstbase3::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–160

```
160 Возвращает cend()
```

<a id="sym-1673800"></a>

## boost::intrusive::bstbase3::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 162 · function

```
const_iterator boost::intrusive::bstbase3::cend() const
```

Границы Ctags · строки 162–163

```
163 Возвращает const_iterator(node_algorithms::end_node(this->header_ptr()), this->priv_value_traits_ptr())
```

<a id="sym-1673801"></a>

## boost::intrusive::bstbase3::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 165 · function

```
iterator boost::intrusive::bstbase3::root()
```

AST · строки 165–166

```
166 Возвращает iterator(node_algorithms::root_node(this->header_ptr()), this->priv_value_traits_ptr())
```

<a id="sym-1673802"></a>

## boost::intrusive::bstbase3::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 168 · function

```
const_iterator boost::intrusive::bstbase3::root() const
```

Возвращает результат croot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–169

```
169 Возвращает croot()
```

<a id="sym-1673803"></a>

## boost::intrusive::bstbase3::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 171 · function

```
const_iterator boost::intrusive::bstbase3::croot() const
```

AST · строки 171–172

```
172 Возвращает const_iterator(node_algorithms::root_node(this->header_ptr()), this->priv_value_traits_ptr())
```

<a id="sym-1673804"></a>

## boost::intrusive::bstbase3::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 174 · function

```
reverse_iterator boost::intrusive::bstbase3::rbegin()
```

AST · строки 174–175

```
175 Возвращает reverse_iterator(end())
```

<a id="sym-1673805"></a>

## boost::intrusive::bstbase3::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 177 · function

```
const_reverse_iterator boost::intrusive::bstbase3::rbegin() const
```

AST · строки 177–178

```
178 Возвращает const_reverse_iterator(end())
```

<a id="sym-1673806"></a>

## boost::intrusive::bstbase3::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 180 · function

```
const_reverse_iterator boost::intrusive::bstbase3::crbegin() const
```

AST · строки 180–181

```
181 Возвращает const_reverse_iterator(end())
```

<a id="sym-1673807"></a>

## boost::intrusive::bstbase3::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 183 · function

```
reverse_iterator boost::intrusive::bstbase3::rend()
```

AST · строки 183–184

```
184 Возвращает reverse_iterator(begin())
```

<a id="sym-1673808"></a>

## boost::intrusive::bstbase3::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 186 · function

```
const_reverse_iterator boost::intrusive::bstbase3::rend() const
```

AST · строки 186–187

```
187 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1673809"></a>

## boost::intrusive::bstbase3::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 189 · function

```
const_reverse_iterator boost::intrusive::bstbase3::crend() const
```

AST · строки 189–190

```
190 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1673810"></a>

## boost::intrusive::bstbase3::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 192 · function

```
void boost::intrusive::bstbase3::replace_node(iterator replace_this,reference with_this)
```

AST с фрагментами · строки 192–199

```
194 Вызывает node_algorithms::replace_node( get_value_traits().to_node_ptr(*replace_this) , this->header_ptr() , get_value_traits().to_node_ptr(with_this))
197 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
198 Вызывает node_algorithms::init(replace_this.pointed_node())
```

<a id="sym-1673811"></a>

## boost::intrusive::bstbase3::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 201 · function

```
void boost::intrusive::bstbase3::rebalance()
```

Границы Ctags · строки 201–202

```
202 Вызывает node_algorithms::rebalance(this->header_ptr())
```

<a id="sym-1673812"></a>

## boost::intrusive::bstbase3::rebalance_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 204 · function

```
iterator boost::intrusive::bstbase3::rebalance_subtree(iterator r)
```

AST · строки 204–205

```
205 Возвращает iterator(node_algorithms::rebalance_subtree(r.pointed_node()), this->priv_value_traits_ptr())
```

<a id="sym-1673813"></a>

## boost::intrusive::bstbase3::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 207 · function

```
iterator boost::intrusive::bstbase3::s_iterator_to(reference value)
```

AST · строки 207–211

```
209 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!stateful_value_traits))
210 Возвращает iterator (value_traits::to_node_ptr(value), const_value_traits_ptr())
```

<a id="sym-1673814"></a>

## boost::intrusive::bstbase3::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 213 · function

```
const_iterator boost::intrusive::bstbase3::s_iterator_to(const_reference value)
```

AST · строки 213–217

```
215 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!stateful_value_traits))
216 Возвращает const_iterator (value_traits::to_node_ptr(*pointer_traits<pointer>::const_cast_from(pointer_traits<const_pointer>::pointer_to(value))), const_value_traits_ptr())
```

<a id="sym-1673815"></a>

## boost::intrusive::bstbase3::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 219 · function

```
iterator boost::intrusive::bstbase3::iterator_to(reference value)
```

AST · строки 219–220

```
220 Возвращает iterator (this->get_value_traits().to_node_ptr(value), this->priv_value_traits_ptr())
```

<a id="sym-1673816"></a>

## boost::intrusive::bstbase3::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 222 · function

```
const_iterator boost::intrusive::bstbase3::iterator_to(const_reference value) const
```

AST · строки 222–223

```
223 Возвращает const_iterator (this->get_value_traits().to_node_ptr(*pointer_traits<pointer>::const_cast_from(pointer_traits<const_pointer>::pointer_to(value))), this->priv_value_traits_ptr())
```

<a id="sym-1673817"></a>

## boost::intrusive::bstbase3::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 225 · function

```
void boost::intrusive::bstbase3::init_node(reference value)
```

AST · строки 225–226

```
226 Вызывает node_algorithms::init(value_traits::to_node_ptr(value))
```

<a id="sym-1673818"></a>

## boost::intrusive::bstbase2::bstbase2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 299 · function

```
boost::intrusive::bstbase2::bstbase2(const key_compare & comp,const ValueTraits & vtraits)
```

AST · строки 299–301

```
300 Инициализирует — : detail::ebo_functor_holder<value_compare>(value_compare(comp)), treeheader_t(vtraits)
301 Пустое тело функции.
```

<a id="sym-1673819"></a>

## boost::intrusive::bstbase2::get_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 303 · function

```
const value_compare & boost::intrusive::bstbase2::get_comp() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 303–304

```
304 Возвращает this->get()
```

<a id="sym-1673820"></a>

## boost::intrusive::bstbase2::get_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 306 · function

```
value_compare & boost::intrusive::bstbase2::get_comp()
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 306–307

```
307 Возвращает this->get()
```

<a id="sym-1673821"></a>

## boost::intrusive::bstbase2::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 316 · function

```
value_compare boost::intrusive::bstbase2::value_comp() const
```

Возвращает результат this->get_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–317

```
317 Возвращает this->get_comp()
```

<a id="sym-1673822"></a>

## boost::intrusive::bstbase2::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 319 · function

```
key_compare boost::intrusive::bstbase2::key_comp() const
```

AST · строки 319–320

```
320 Возвращает this->get_comp().key_comp()
```

<a id="sym-1673823"></a>

## boost::intrusive::bstbase2::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 323 · function

```
iterator boost::intrusive::bstbase2::lower_bound(const key_type & key)
```

AST · строки 323–324

```
324 Возвращает this->lower_bound(key, this->key_comp())
```

<a id="sym-1673824"></a>

## boost::intrusive::bstbase2::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 326 · function

```
const_iterator boost::intrusive::bstbase2::lower_bound(const key_type & key) const
```

AST · строки 326–327

```
327 Возвращает this->lower_bound(key, this->key_comp())
```

<a id="sym-1673825"></a>

## boost::intrusive::bstbase2::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 330 · function

```
iterator boost::intrusive::bstbase2::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

AST · строки 330–334

```
332 Возвращает iterator(node_algorithms::lower_bound (this->header_ptr(), key, this->key_node_comp(comp)), this->priv_value_traits_ptr())
```

<a id="sym-1673826"></a>

## boost::intrusive::bstbase2::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 337 · function

```
const_iterator boost::intrusive::bstbase2::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 337–341

```
339 Возвращает const_iterator(node_algorithms::lower_bound (this->header_ptr(), key, this->key_node_comp(comp)), this->priv_value_traits_ptr())
```

<a id="sym-1673827"></a>

## boost::intrusive::bstbase2::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 344 · function

```
iterator boost::intrusive::bstbase2::upper_bound(const key_type & key)
```

AST · строки 344–345

```
345 Возвращает this->upper_bound(key, this->key_comp())
```

<a id="sym-1673828"></a>

## boost::intrusive::bstbase2::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 348 · function

```
iterator boost::intrusive::bstbase2::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

AST · строки 348–352

```
350 Возвращает iterator(node_algorithms::upper_bound (this->header_ptr(), key, this->key_node_comp(comp)), this->priv_value_traits_ptr())
```

<a id="sym-1673829"></a>

## boost::intrusive::bstbase2::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 354 · function

```
const_iterator boost::intrusive::bstbase2::upper_bound(const key_type & key) const
```

AST · строки 354–355

```
355 Возвращает this->upper_bound(key, this->key_comp())
```

<a id="sym-1673830"></a>

## boost::intrusive::bstbase2::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 358 · function

```
const_iterator boost::intrusive::bstbase2::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 358–362

```
360 Возвращает const_iterator(node_algorithms::upper_bound (this->header_ptr(), key, this->key_node_comp(comp)), this->priv_value_traits_ptr())
```

<a id="sym-1673831"></a>

## boost::intrusive::bstbase2::key_node_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 369 · function

```
key_node_comp_ret<KeyTypeKeyCompare>::type boost::intrusive::bstbase2::key_node_comp(KeyTypeKeyCompare comp) const
```

AST · строки 369–372

```
371 Возвращает detail::key_nodeptr_comp<KeyTypeKeyCompare, value_traits, key_of_value>(comp, &this->get_value_traits())
```

<a id="sym-1673832"></a>

## boost::intrusive::bstbase2::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 375 · function

```
iterator boost::intrusive::bstbase2::find(const key_type & key)
```

AST · строки 375–376

```
376 Возвращает this->find(key, this->key_comp())
```

<a id="sym-1673833"></a>

## boost::intrusive::bstbase2::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 379 · function

```
iterator boost::intrusive::bstbase2::find(const KeyType & key,KeyTypeKeyCompare comp)
```

AST · строки 379–383

```
381 Возвращает iterator (node_algorithms::find(this->header_ptr(), key, this->key_node_comp(comp)), this->priv_value_traits_ptr())
```

<a id="sym-1673834"></a>

## boost::intrusive::bstbase2::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 385 · function

```
const_iterator boost::intrusive::bstbase2::find(const key_type & key) const
```

AST · строки 385–386

```
386 Возвращает this->find(key, this->key_comp())
```

<a id="sym-1673835"></a>

## boost::intrusive::bstbase2::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 389 · function

```
const_iterator boost::intrusive::bstbase2::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 389–393

```
391 Возвращает const_iterator (node_algorithms::find(this->header_ptr(), key, this->key_node_comp(comp)), this->priv_value_traits_ptr())
```

<a id="sym-1673836"></a>

## boost::intrusive::bstbase2::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 396 · function

```
std::pair<iterator,iterator> boost::intrusive::bstbase2::equal_range(const key_type & key)
```

AST · строки 396–397

```
397 Возвращает this->equal_range(key, this->key_comp())
```

<a id="sym-1673837"></a>

## boost::intrusive::bstbase2::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 400 · function

```
std::pair<iterator,iterator> boost::intrusive::bstbase2::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

AST · строки 400–406

```
402 Объявляет — std::pair<node_ptr, node_ptr> ret = node_algorithms::equal_range(this->header_ptr(), key, this->key_node_comp(comp));
404 Возвращает std::pair<iterator, iterator>( iterator(ret.first, this->priv_value_traits_ptr()) , iterator(ret.second, this->priv_value_traits_ptr()))
```

<a id="sym-1673838"></a>

## boost::intrusive::bstbase2::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 409 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstbase2::equal_range(const key_type & key) const
```

AST · строки 409–410

```
410 Возвращает this->equal_range(key, this->key_comp())
```

<a id="sym-1673839"></a>

## boost::intrusive::bstbase2::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 414 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstbase2::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 414–420

```
416 Объявляет — std::pair<node_ptr, node_ptr> ret = node_algorithms::equal_range(this->header_ptr(), key, this->key_node_comp(comp));
418 Возвращает std::pair<const_iterator, const_iterator>( const_iterator(ret.first, this->priv_value_traits_ptr()) , const_iterator(ret.second, this->priv_value_traits_ptr()))
```

<a id="sym-1673840"></a>

## boost::intrusive::bstbase2::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 423 · function

```
std::pair<iterator,iterator> boost::intrusive::bstbase2::lower_bound_range(const key_type & key)
```

AST · строки 423–424

```
424 Возвращает this->lower_bound_range(key, this->key_comp())
```

<a id="sym-1673841"></a>

## boost::intrusive::bstbase2::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 427 · function

```
std::pair<iterator,iterator> boost::intrusive::bstbase2::lower_bound_range(const KeyType & key,KeyTypeKeyCompare comp)
```

AST · строки 427–433

```
429 Объявляет — std::pair<node_ptr, node_ptr> ret = node_algorithms::lower_bound_range(this->header_ptr(), key, this->key_node_comp(comp));
431 Возвращает std::pair<iterator, iterator>( iterator(ret.first, this->priv_value_traits_ptr()) , iterator(ret.second, this->priv_value_traits_ptr()))
```

<a id="sym-1673842"></a>

## boost::intrusive::bstbase2::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 436 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstbase2::lower_bound_range(const key_type & key) const
```

AST · строки 436–437

```
437 Возвращает this->lower_bound_range(key, this->key_comp())
```

<a id="sym-1673843"></a>

## boost::intrusive::bstbase2::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 441 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstbase2::lower_bound_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 441–447

```
443 Объявляет — std::pair<node_ptr, node_ptr> ret = node_algorithms::lower_bound_range(this->header_ptr(), key, this->key_node_comp(comp));
445 Возвращает std::pair<const_iterator, const_iterator>( const_iterator(ret.first, this->priv_value_traits_ptr()) , const_iterator(ret.second, this->priv_value_traits_ptr()))
```

<a id="sym-1673844"></a>

## boost::intrusive::bstbase2::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 450 · function

```
std::pair<iterator,iterator> boost::intrusive::bstbase2::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed)
```

AST · строки 450–452

```
452 Возвращает this->bounded_range(lower_key, upper_key, this->key_comp(), left_closed, right_closed)
```

<a id="sym-1673845"></a>

## boost::intrusive::bstbase2::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 455 · function

```
std::pair<iterator,iterator> boost::intrusive::bstbase2::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

AST · строки 455–463

```
458 Объявляет — std::pair<node_ptr, node_ptr> ret = node_algorithms::bounded_range (this->header_ptr(), lower_key, upper_key, this->key_node_comp(comp), left_closed, right_closed);
461 Возвращает std::pair<iterator, iterator>( iterator(ret.first, this->priv_value_traits_ptr()) , iterator(ret.second, this->priv_value_traits_ptr()))
```

<a id="sym-1673846"></a>

## boost::intrusive::bstbase2::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 465 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstbase2::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

AST · строки 465–467

```
467 Возвращает this->bounded_range(lower_key, upper_key, this->key_comp(), left_closed, right_closed)
```

<a id="sym-1673847"></a>

## boost::intrusive::bstbase2::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 470 · function

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstbase2::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

AST · строки 470–478

```
473 Объявляет — std::pair<node_ptr, node_ptr> ret = node_algorithms::bounded_range (this->header_ptr(), lower_key, upper_key, this->key_node_comp(comp), left_closed, right_closed);
476 Возвращает std::pair<const_iterator, const_iterator>( const_iterator(ret.first, this->priv_value_traits_ptr()) , const_iterator(ret.second, this->priv_value_traits_ptr()))
```

<a id="sym-1673848"></a>

## boost::intrusive::bstbase2::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 481 · function

```
std::pair<iterator,bool> boost::intrusive::bstbase2::insert_unique_check(const key_type & key,insert_commit_data & commit_data)
```

AST · строки 481–483

```
483 Возвращает this->insert_unique_check(key, this->key_comp(), commit_data)
```

<a id="sym-1673849"></a>

## boost::intrusive::bstbase2::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 485 · function

```
std::pair<iterator,bool> boost::intrusive::bstbase2::insert_unique_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

AST · строки 485–487

```
487 Возвращает this->insert_unique_check(hint, key, this->key_comp(), commit_data)
```

<a id="sym-1673850"></a>

## boost::intrusive::bstbase2::BOOST_INTRUSIVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 490 · function

```
boost::intrusive::bstbase2::BOOST_INTRUSIVE_DOC1ST(std::pair<iterator BOOST_INTRUSIVE_I bool>,typename detail::disable_if_convertible<KeyType BOOST_INTRUSIVE_I const_iterator BOOST_INTRUSIVE_I std::pair<iterator BOOST_INTRUSIVE_I bool>>::type)
```

AST · строки 490–501

```
497 Объявляет — std::pair<node_ptr, bool> ret = (node_algorithms::insert_unique_check (this->header_ptr(), key, this->key_node_comp(comp), commit_data));
500 Возвращает std::pair<iterator, bool>(iterator(ret.first, this->priv_value_traits_ptr()), ret.second)
```

<a id="sym-1673851"></a>

## boost::intrusive::bstbase2::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 504 · function

```
std::pair<iterator,bool> boost::intrusive::bstbase2::insert_unique_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

AST · строки 504–511

```
507 Объявляет — std::pair<node_ptr, bool> ret = (node_algorithms::insert_unique_check (this->header_ptr(), hint.pointed_node(), key, this->key_node_comp(comp), commit_data));
510 Возвращает std::pair<iterator, bool>(iterator(ret.first, this->priv_value_traits_ptr()), ret.second)
```

<a id="sym-1673852"></a>

## boost::intrusive::bstbase_hack::bstbase_hack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 530 · function

```
boost::intrusive::bstbase_hack::bstbase_hack(const key_compare & comp,const ValueTraits & vtraits)
```

AST · строки 530–534

```
531 Инициализирует — : base_type(comp, vtraits)
533 Вызывает this->sz_traits().set_size(size_type(0))
```

<a id="sym-1673853"></a>

## boost::intrusive::bstbase_hack::sz_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 538 · function

```
size_traits & boost::intrusive::bstbase_hack::sz_traits()
```

Границы Ctags · строки 538–539

```
539 Возвращает static_cast<size_traits &>(*this)
```

<a id="sym-1673854"></a>

## boost::intrusive::bstbase_hack::sz_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 541 · function

```
const size_traits & boost::intrusive::bstbase_hack::sz_traits() const
```

Границы Ctags · строки 541–542

```
542 Возвращает static_cast<const size_traits &>(*this)
```

<a id="sym-1673855"></a>

## boost::intrusive::bstbase_hack::bstbase_hack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 553 · function

```
boost::intrusive::bstbase_hack::bstbase_hack(const key_compare & comp,const ValueTraits & vtraits)
```

AST · строки 553–555

```
554 Инициализирует — : base_type(comp, vtraits)
555 Пустое тело функции.
```

<a id="sym-1673856"></a>

## boost::intrusive::bstbase_hack::sz_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 559 · function

```
size_traits boost::intrusive::bstbase_hack::sz_traits() const
```

Возвращает результат size_traits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–560

```
560 Возвращает size_traits()
```

<a id="sym-1673857"></a>

## boost::intrusive::bstbase::bstbase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 581 · function

```
boost::intrusive::bstbase::bstbase(const key_compare & comp,const ValueTraits & vtraits)
```

AST · строки 581–583

```
582 Инициализирует — : base_type(comp, vtraits)
583 Пустое тело функции.
```

<a id="sym-1673858"></a>

## boost::intrusive::bstbase::~bstbase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 587 · function

```
boost::intrusive::bstbase::~bstbase()
```

AST · строки 587–596

```
589 Если (is_safe_autounlink<value_traits::link_mode>::value)
590   Вызывает node_algorithms::clear_and_dispose ( this->header_ptr() , detail::node_disposer<detail::null_disposer, value_traits, AlgoType> (detail::null_disposer(), &this->get_value_traits()))
594   Вызывает node_algorithms::init(this->header_ptr())
```

<a id="sym-1673859"></a>

## boost::intrusive::bstree_impl::BOOST_MOVABLE_BUT_NOT_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 663 · prototype

```
boost::intrusive::bstree_impl::BOOST_MOVABLE_BUT_NOT_COPYABLE(bstree_impl) const
```

[Одноимённые определения макроса](macros.md#macro-105)

Комментарий исходника

```
noncopyable
```

<a id="sym-1673860"></a>

## boost::intrusive::bstree_impl::bstree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 687 · function

```
boost::intrusive::bstree_impl::bstree_impl()
```

AST · строки 687–689

```
688 Инициализирует — : data_type(key_compare(), value_traits())
689 Пустое тело функции.
```

<a id="sym-1673861"></a>

## boost::intrusive::bstree_impl::bstree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 698 · function

```
boost::intrusive::bstree_impl::bstree_impl(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 698–700

```
699 Инициализирует — : data_type(cmp, v_traits)
700 Пустое тело функции.
```

<a id="sym-1673862"></a>

## boost::intrusive::bstree_impl::bstree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 715 · function

```
boost::intrusive::bstree_impl::bstree_impl(bool unique,Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 715–725

```
718 Инициализирует — : data_type(cmp, v_traits)
721 Если (unique)
722   Вызывает this->insert_unique(b, e)
723 Иначе
724   Вызывает this->insert_equal(b, e)
```

<a id="sym-1673863"></a>

## boost::intrusive::bstree_impl::bstree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 736 · function

```
boost::intrusive::bstree_impl::bstree_impl(BOOST_RV_REF (bstree_impl)x)
```

Передаёт управление this->swap с аргументами x. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 736–740

```
739 Вызывает this->swap(x)
```

<a id="sym-1673864"></a>

## boost::intrusive::bstree_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 744 · function

```
bstree_impl & boost::intrusive::bstree_impl::operator =(BOOST_RV_REF (bstree_impl)x)
```

Границы Ctags · строки 744–745

```
745 Вызывает this->swap(x)
745 Возвращает *this
```

<a id="sym-1673865"></a>

## boost::intrusive::bstree_impl::~bstree_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 755 · function

```
boost::intrusive::bstree_impl::~bstree_impl()
```

AST · строки 755–756

```
756 Пустое тело функции.
```

<a id="sym-1673866"></a>

## boost::intrusive::bstree_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 763 · prototype

```
iterator boost::intrusive::bstree_impl::begin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator pointing to the beginning of the container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673867"></a>

## boost::intrusive::bstree_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 770 · prototype

```
const_iterator boost::intrusive::bstree_impl::begin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the beginning of the container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673868"></a>

## boost::intrusive::bstree_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 777 · prototype

```
const_iterator boost::intrusive::bstree_impl::cbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the beginning of the container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673869"></a>

## boost::intrusive::bstree_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 784 · prototype

```
iterator boost::intrusive::bstree_impl::end()
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator pointing to the end of the container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673870"></a>

## boost::intrusive::bstree_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 791 · prototype

```
const_iterator boost::intrusive::bstree_impl::end() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the end of the container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673871"></a>

## boost::intrusive::bstree_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 798 · prototype

```
const_iterator boost::intrusive::bstree_impl::cend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the end of the container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673872"></a>

## boost::intrusive::bstree_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 806 · prototype

```
reverse_iterator boost::intrusive::bstree_impl::rbegin()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reverse_iterator pointing to the beginning of the
!    reversed container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673873"></a>

## boost::intrusive::bstree_impl::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 814 · prototype

```
const_reverse_iterator boost::intrusive::bstree_impl::rbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the beginning
!    of the reversed container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673874"></a>

## boost::intrusive::bstree_impl::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 822 · prototype

```
const_reverse_iterator boost::intrusive::bstree_impl::crbegin() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the beginning
!    of the reversed container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673875"></a>

## boost::intrusive::bstree_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 830 · prototype

```
reverse_iterator boost::intrusive::bstree_impl::rend()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a reverse_iterator pointing to the end
!    of the reversed container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673876"></a>

## boost::intrusive::bstree_impl::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 838 · prototype

```
const_reverse_iterator boost::intrusive::bstree_impl::rend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the end
!    of the reversed container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673877"></a>

## boost::intrusive::bstree_impl::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 846 · prototype

```
const_reverse_iterator boost::intrusive::bstree_impl::crend() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_reverse_iterator pointing to the end
!    of the reversed container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673878"></a>

## boost::intrusive::bstree_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 853 · prototype

```
iterator boost::intrusive::bstree_impl::root()
```

Комментарий исходника

```
! <b>Effects</b>: Returns a iterator pointing to the root node of the container or end() if not present.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673879"></a>

## boost::intrusive::bstree_impl::root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 860 · prototype

```
const_iterator boost::intrusive::bstree_impl::root() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the root node of the container or cend() if not present.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673880"></a>

## boost::intrusive::bstree_impl::croot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 867 · prototype

```
const_iterator boost::intrusive::bstree_impl::croot() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns a const_iterator pointing to the root node of the container or cend() if not present.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673881"></a>

## boost::intrusive::bstree_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 880 · function

```
BOOST_INTRUSIVE_NO_DANGLING bstree_impl & boost::intrusive::bstree_impl::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 880–884

```
882 Возвращает static_cast<bstree_impl&> (data_type::get_tree_base_from_end_iterator(end_iterator))
```

<a id="sym-1673882"></a>

## boost::intrusive::bstree_impl::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 895 · function

```
BOOST_INTRUSIVE_NO_DANGLING const bstree_impl & boost::intrusive::bstree_impl::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 895–899

```
897 Возвращает static_cast<bstree_impl&> (data_type::get_tree_base_from_end_iterator(end_iterator))
```

<a id="sym-1673883"></a>

## boost::intrusive::bstree_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 910 · function

```
BOOST_INTRUSIVE_NO_DANGLING bstree_impl & boost::intrusive::bstree_impl::container_from_iterator(iterator it)
```

Границы Ctags · строки 910–911

```
911 Возвращает container_from_end_iterator(it.end_iterator_from_it())
```

<a id="sym-1673884"></a>

## boost::intrusive::bstree_impl::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 922 · function

```
BOOST_INTRUSIVE_NO_DANGLING const bstree_impl & boost::intrusive::bstree_impl::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 922–923

```
923 Возвращает container_from_end_iterator(it.end_iterator_from_it())
```

<a id="sym-1673885"></a>

## boost::intrusive::bstree_impl::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 932 · prototype

```
key_compare boost::intrusive::bstree_impl::key_comp() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the key_compare object used by the container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: If key_compare copy-constructor throws.
```

<a id="sym-1673886"></a>

## boost::intrusive::bstree_impl::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 939 · prototype

```
value_compare boost::intrusive::bstree_impl::value_comp() const
```

Комментарий исходника

```
! <b>Effects</b>: Returns the value_compare object used by the container.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: If value_compare copy-constructor throws.
```

<a id="sym-1673887"></a>

## boost::intrusive::bstree_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 948 · function

```
bool boost::intrusive::bstree_impl::empty() const
```

Границы Ctags · строки 948–956

```
950 Если (ConstantTimeSize)
951   Возвращает !this->data_type::sz_traits().get_size()
953 Иначе
954   Возвращает algo_type::unique(this->header_ptr())
```

<a id="sym-1673888"></a>

## boost::intrusive::bstree_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 964 · function

```
size_type boost::intrusive::bstree_impl::size() const
```

Границы Ctags с фрагментами · строки 964–971

```
966 Вызывает BOOST_IF_CONSTEXPR(constant_time_size)
967 Возвращает this->sz_traits().get_size()
968 Операция — else{ return (size_type)node_algorithms::size(this->header_ptr()); }
```

<a id="sym-1673889"></a>

## boost::intrusive::bstree_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 978 · function

```
void boost::intrusive::bstree_impl::swap(bstree_impl & other)
```

AST · строки 978–985

```
981 Вызывает ::boost::adl_move_swap(this->get_comp(), other.get_comp())
983 Вызывает node_algorithms::swap_tree(this->header_ptr(), node_ptr(other.header_ptr()))
984 Вызывает this->sz_traits().swap(other.sz_traits())
```

<a id="sym-1673890"></a>

## boost::intrusive::bstree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1002 · function

```
void boost::intrusive::bstree_impl::clone_from(const bstree_impl & src,Cloner cloner,Disposer disposer)
```

AST · строки 1002–1017

```
1004 Вызывает this->clear_and_dispose(disposer)
1005 Если (!src.empty())
1006   Объявляет — detail::exception_disposer<bstree_impl, Disposer> rollback(*this, disposer);
1008   Вызывает node_algorithms::clone (src.header_ptr() ,this->header_ptr() ,detail::node_cloner <Cloner, value_traits, AlgoType>(cloner, &this->get_value_traits()) ,detail::node_disposer<Disposer, value_traits, AlgoType>(disposer, &this->get_value_traits()))
1013   Вызывает this->sz_traits().set_size(src.sz_traits().get_size())
1014   Записывает в this->get_comp() значение src.get_comp()
1015   Вызывает rollback.release()
```

<a id="sym-1673891"></a>

## boost::intrusive::bstree_impl::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1037 · function

```
void boost::intrusive::bstree_impl::clone_from(BOOST_RV_REF (bstree_impl)src,Cloner cloner,Disposer disposer)
```

AST · строки 1037–1052

```
1039 Вызывает this->clear_and_dispose(disposer)
1040 Если (!src.empty())
1041   Объявляет — detail::exception_disposer<bstree_impl, Disposer> rollback(*this, disposer);
1043   Вызывает node_algorithms::clone (src.header_ptr() ,this->header_ptr() ,detail::node_cloner <Cloner, value_traits, AlgoType, false>(cloner, &this->get_value_traits()) ,detail::node_disposer<Disposer, value_traits, AlgoType>(disposer, &this->get_value_traits()))
1048   Вызывает this->sz_traits().set_size(src.sz_traits().get_size())
1049   Записывает в this->get_comp() значение src.get_comp()
1050   Вызывает rollback.release()
```

<a id="sym-1673892"></a>

## boost::intrusive::bstree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1065 · function

```
iterator boost::intrusive::bstree_impl::insert_equal(reference value)
```

AST · строки 1065–1073

```
1067 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
1068 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
1069 Объявляет — iterator ret(node_algorithms::insert_equal_upper_bound (this->header_ptr(), to_insert, this->key_node_comp(this->key_comp())), this->priv_value_traits_ptr());
1071 Вызывает this->sz_traits().increment()
1072 Возвращает ret
```

<a id="sym-1673893"></a>

## boost::intrusive::bstree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1089 · function

```
iterator boost::intrusive::bstree_impl::insert_equal(const_iterator hint,reference value)
```

AST · строки 1089–1097

```
1091 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
1092 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
1093 Объявляет — iterator ret(node_algorithms::insert_equal (this->header_ptr(), hint.pointed_node(), to_insert, this->key_node_comp(this->key_comp())), this->priv_value_traits_ptr());
1095 Вызывает this->sz_traits().increment()
1096 Возвращает ret
```

<a id="sym-1673894"></a>

## boost::intrusive::bstree_impl::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1114 · function

```
void boost::intrusive::bstree_impl::insert_equal(Iterator b,Iterator e)
```

AST · строки 1114–1119

```
1116 Объявляет — iterator iend(this->end());
1117 Цикл — for (; b != e; ++b)
1118   Вызывает this->insert_equal(iend, *b)
```

<a id="sym-1673895"></a>

## boost::intrusive::bstree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1133 · function

```
std::pair<iterator,bool> boost::intrusive::bstree_impl::insert_unique(reference value)
```

AST · строки 1133–1143

```
1135 Объявляет — insert_commit_data commit_data;
1136 Объявляет — std::pair<node_ptr, bool> ret = (node_algorithms::insert_unique_check (this->header_ptr(), key_of_value()(value), this->key_node_comp(this->key_comp()), commit_data));
1139 Возвращает std::pair<iterator, bool> ( ret.second ? this->insert_unique_commit(value, commit_data) : iterator(ret.first, this->priv_value_traits_ptr()) , ret.second)
```

<a id="sym-1673896"></a>

## boost::intrusive::bstree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1159 · function

```
iterator boost::intrusive::bstree_impl::insert_unique(const_iterator hint,reference value)
```

AST · строки 1159–1167

```
1161 Объявляет — insert_commit_data commit_data;
1162 Объявляет — std::pair<node_ptr, bool> ret = (node_algorithms::insert_unique_check (this->header_ptr(), hint.pointed_node(), key_of_value()(value), this->key_node_comp(this->key_comp()), commit_data));
1165 Возвращает ret.second ? this->insert_unique_commit(value, commit_data) : iterator(ret.first, this->priv_value_traits_ptr())
```

<a id="sym-1673897"></a>

## boost::intrusive::bstree_impl::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1183 · function

```
void boost::intrusive::bstree_impl::insert_unique(Iterator b,Iterator e)
```

AST · строки 1183–1194

```
1185 Если (this->empty())
1186   Объявляет — iterator iend(this->end());
1187   Цикл — for (; b != e; ++b)
1188     Вызывает this->insert_unique(iend, *b)
1190 Иначе
1191   Цикл — for (; b != e; ++b)
1192     Вызывает this->insert_unique(*b)
```

<a id="sym-1673898"></a>

## boost::intrusive::bstree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1210 · prototype

```
std::pair<iterator,bool> boost::intrusive::bstree_impl::insert_unique_check(const key_type & key,insert_commit_data & commit_data)
```

Комментарий исходника

```
! <b>Effects</b>: Checks if a value can be inserted in the container, using
!   a user provided key instead of the value itself.
!
! <b>Returns</b>: If there is an equivalent value
!   returns a pair containing an iterator to the already present value
!   and false. If the value can be inserted returns true in the returned
!   pair boolean and fills "commit_data" that is meant to be used with
!   the "insert_commit" function.
!
! <b>Complexity</b>: Average complexity is at most logarithmic.
!
! <b>Throws</b>: If the comp ordering function throws. Strong guarantee.
```

<a id="sym-1673899"></a>

## boost::intrusive::bstree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1226 · prototype

```
std::pair<iterator,bool> boost::intrusive::bstree_impl::insert_unique_check(const_iterator hint,const key_type & key,insert_commit_data & commit_data)
```

Комментарий исходника

```
! <b>Effects</b>: Checks if a value can be inserted in the container, using
!   a user provided key instead of the value itself, using "hint"
!   as a hint to where it will be inserted.
!
! <b>Returns</b>: If there is an equivalent value
!   returns a pair containing an iterator to the already present value
!   and false. If the value can be inserted returns true in the returned
!   pair boolean and fills "commit_data" that is meant to be used with
!   the "insert_commit" function.
!
! <b>Complexity</b>: Logarithmic in general, but it's amortized
!   constant time if t is inserted immediately before hint.
!
! <b>Throws</b>: If the comp ordering function throws. Strong guarantee.
```

<a id="sym-1673900"></a>

## boost::intrusive::bstree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1259 · prototype

```
std::pair<iterator,bool> boost::intrusive::bstree_impl::insert_unique_check(const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! <b>Requires</b>: comp must be a comparison function that induces
!   the same strict weak ordering as key_compare. The difference is that
!   comp compares an arbitrary key with the contained values.
!
! <b>Effects</b>: Checks if a value can be inserted in the container, using
!   a user provided key instead of the value itself.
!
! <b>Returns</b>: If there is an equivalent value
!   returns a pair containing an iterator to the already present value
!   and false. If the value can be inserted returns true in the returned
!   pair boolean and fills "commit_data" that is meant to be used with
!   the "insert_commit" function.
!
! <b>Complexity</b>: Average complexity is at most logarithmic.
!
! <b>Throws</b>: If the comp ordering function throws. Strong guarantee.
!
! <b>Notes</b>: This function is used to improve performance when constructing
!   a value_type is expensive: if there is an equivalent value
!   the constructed object must be discarded. Many times, the part of the
!   node that is used to impose the order is much cheaper to construct
!   than the value_type and this function offers the possibility to use that
!   part to check if the insertion will be successful.
!
!   If the check is successful, the user can construct the value_type and use
!   "insert_commit" to insert the object in constant-time. This gives a total
!   logarithmic complexity to the insertion: check(O(log(N)) + commit(O(1)).
!
!   "commit_data" remains valid for a subsequent "insert_commit" only if no more
!   objects are inserted or erased from the container.
```

<a id="sym-1673901"></a>

## boost::intrusive::bstree_impl::insert_unique_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1295 · prototype

```
std::pair<iterator,bool> boost::intrusive::bstree_impl::insert_unique_check(const_iterator hint,const KeyType & key,KeyTypeKeyCompare comp,insert_commit_data & commit_data)
```

Комментарий исходника

```
! <b>Requires</b>: comp must be a comparison function that induces
!   the same strict weak ordering as key_compare. The difference is that
!   comp compares an arbitrary key with the contained values.
!
! <b>Effects</b>: Checks if a value can be inserted in the container, using
!   a user provided key instead of the value itself, using "hint"
!   as a hint to where it will be inserted.
!
! <b>Returns</b>: If there is an equivalent value
!   returns a pair containing an iterator to the already present value
!   and false. If the value can be inserted returns true in the returned
!   pair boolean and fills "commit_data" that is meant to be used with
!   the "insert_commit" function.
!
! <b>Complexity</b>: Logarithmic in general, but it's amortized
!   constant time if t is inserted immediately before hint.
!
! <b>Throws</b>: If the comp ordering function throws. Strong guarantee.
!
! <b>Notes</b>: This function is used to improve performance when constructing
!   a value_type is expensive: if there is an equivalent value
!   the constructed object must be discarded. Many times, the part of the
!   constructing that is used to impose the order is much cheaper to construct
!   than the value_type and this function offers the possibility to use that key
!   to check if the insertion will be successful.
!
!   If the check is successful, the user can construct the value_type and use
!   "insert_commit" to insert the object in constant-time. This can give a total
!   constant-time complexity to the insertion: check(O(1)) + commit(O(1)).
!
!   "commit_data" remains valid for a subsequent "insert_commit" only if no more
!   objects are inserted or erased from the container.
```

<a id="sym-1673902"></a>

## boost::intrusive::bstree_impl::insert_unique_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1318 · function

```
iterator boost::intrusive::bstree_impl::insert_unique_commit(reference value,const insert_commit_data & commit_data)
```

AST · строки 1318–1339

```
1320 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
1321 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
1323 Ветка препроцессора — #if !(defined(BOOST_DISABLE_ASSERTS) || ( defined(BOOST_ENABLE_ASSERT_DEBUG_HANDLER) && defined(NDEBUG) ))
1325   Объявляет — iterator p(commit_data.node, this->priv_value_traits_ptr());
1326   Если (!commit_data.link_left)
1327     Операция — ++p
1331   Вызывает BOOST_ASSERT(( p == this->end() || !this->get_comp()(*p, value) ))
1332   Вызывает BOOST_ASSERT(( p == this->begin() || !this->get_comp()(value, *--p) ))
1335 Вызывает node_algorithms::insert_unique_commit (this->header_ptr(), to_insert, commit_data)
1337 Вызывает this->sz_traits().increment()
1338 Возвращает iterator(to_insert, this->priv_value_traits_ptr())
```

<a id="sym-1673903"></a>

## boost::intrusive::bstree_impl::insert_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1355 · function

```
iterator boost::intrusive::bstree_impl::insert_before(const_iterator pos,reference value)
```

AST · строки 1355–1362

```
1357 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
1358 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
1359 Вызывает this->sz_traits().increment()
1360 Возвращает iterator(node_algorithms::insert_before (this->header_ptr(), pos.pointed_node(), to_insert), this->priv_value_traits_ptr())
```

<a id="sym-1673904"></a>

## boost::intrusive::bstree_impl::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1378 · function

```
void boost::intrusive::bstree_impl::push_back(reference value)
```

AST · строки 1378–1384

```
1380 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
1381 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
1382 Вызывает this->sz_traits().increment()
1383 Вызывает node_algorithms::push_back(this->header_ptr(), to_insert)
```

<a id="sym-1673905"></a>

## boost::intrusive::bstree_impl::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1400 · function

```
void boost::intrusive::bstree_impl::push_front(reference value)
```

AST · строки 1400–1406

```
1402 Объявляет — node_ptr to_insert(this->get_value_traits().to_node_ptr(value));
1403 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || node_algorithms::unique(to_insert))
1404 Вызывает this->sz_traits().increment()
1405 Вызывает node_algorithms::push_front(this->header_ptr(), to_insert)
```

<a id="sym-1673906"></a>

## boost::intrusive::bstree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1416 · function

```
iterator boost::intrusive::bstree_impl::erase(const_iterator i)
```

AST с фрагментами · строки 1416–1427

```
1418 Объявляет — const_iterator ret(i);
1419 Операция — ++ret
1420 Объявляет — node_ptr to_erase(i.pointed_node());
1421 Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || !node_algorithms::unique(to_erase))
1422 Вызывает node_algorithms::erase(this->header_ptr(), to_erase)
1423 Вызывает this->sz_traits().decrement()
1424 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
1425 Вызывает node_algorithms::init(to_erase)
1426 Возвращает ret.unconst()
```

<a id="sym-1673907"></a>

## boost::intrusive::bstree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1438 · function

```
iterator boost::intrusive::bstree_impl::erase(const_iterator b,const_iterator e)
```

AST · строки 1438–1439

```
1439 Объявляет — size_type n;
1439 Возвращает this->private_erase(b, e, n)
```

<a id="sym-1673908"></a>

## boost::intrusive::bstree_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1451 · function

```
size_type boost::intrusive::bstree_impl::erase(const key_type & key)
```

AST · строки 1451–1452

```
1452 Возвращает this->erase(key, this->key_comp())
```

<a id="sym-1673909"></a>

## boost::intrusive::bstree_impl::BOOST_INTRUSIVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1470 · function

```
boost::intrusive::bstree_impl::BOOST_INTRUSIVE_DOC1ST(size_type,typename detail::disable_if_convertible<KeyTypeKeyCompare BOOST_INTRUSIVE_I const_iterator BOOST_INTRUSIVE_I size_type>::type)
```

Границы Ctags · строки 1470–1478

```
1474 Объявляет — std::pair<iterator,iterator> p = this->equal_range(key, comp);
1475 Объявляет — size_type n;
1476 Вызывает this->private_erase(p.first, p.second, n)
1477 Возвращает n
```

<a id="sym-1673910"></a>

## boost::intrusive::bstree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1492 · function

```
iterator boost::intrusive::bstree_impl::erase_and_dispose(const_iterator i,Disposer disposer)
```

AST · строки 1492–1498

```
1494 Объявляет — node_ptr to_erase(i.pointed_node());
1495 Объявляет — iterator ret(this->erase(i));
1496 Вызывает disposer(this->get_value_traits().to_value_ptr(to_erase))
1497 Возвращает ret
```

<a id="sym-1673911"></a>

## boost::intrusive::bstree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1514 · function

```
size_type boost::intrusive::bstree_impl::erase_and_dispose(const key_type & key,Disposer disposer)
```

AST · строки 1514–1520

```
1516 Объявляет — std::pair<iterator,iterator> p = this->equal_range(key);
1517 Объявляет — size_type n;
1518 Вызывает this->private_erase(p.first, p.second, n, disposer)
1519 Возвращает n
```

<a id="sym-1673912"></a>

## boost::intrusive::bstree_impl::erase_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1535 · function

```
iterator boost::intrusive::bstree_impl::erase_and_dispose(const_iterator b,const_iterator e,Disposer disposer)
```

AST · строки 1535–1536

```
1536 Объявляет — size_type n;
1536 Возвращает this->private_erase(b, e, n, disposer)
```

<a id="sym-1673913"></a>

## boost::intrusive::bstree_impl::BOOST_INTRUSIVE_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1557 · function

```
boost::intrusive::bstree_impl::BOOST_INTRUSIVE_DOC1ST(size_type,typename detail::disable_if_convertible<KeyTypeKeyCompare BOOST_INTRUSIVE_I const_iterator BOOST_INTRUSIVE_I size_type>::type)
```

Границы Ctags · строки 1557–1565

```
1561 Объявляет — std::pair<iterator,iterator> p = this->equal_range(key, comp);
1562 Объявляет — size_type n;
1563 Вызывает this->private_erase(p.first, p.second, n, disposer)
1564 Возвращает n
```

<a id="sym-1673914"></a>

## boost::intrusive::bstree_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1576 · function

```
void boost::intrusive::bstree_impl::clear()
```

Границы Ctags с фрагментами · строки 1576–1585

```
1578 Вложенное определение — BOOST_IF_CONSTEXPR(safemode_or_autounlink){
1581 Операция — else{ node_algorithms::init_header(this->header_ptr())
1583 Вызывает this->sz_traits().set_size(0)
```

<a id="sym-1673915"></a>

## boost::intrusive::bstree_impl::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1597 · function

```
void boost::intrusive::bstree_impl::clear_and_dispose(Disposer disposer)
```

AST · строки 1597–1603

```
1599 Вызывает node_algorithms::clear_and_dispose(this->header_ptr() , detail::node_disposer<Disposer, value_traits, AlgoType>(disposer, &this->get_value_traits()))
1601 Вызывает node_algorithms::init_header(this->header_ptr())
1602 Вызывает this->sz_traits().set_size(0)
```

<a id="sym-1673916"></a>

## boost::intrusive::bstree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1611 · function

```
size_type boost::intrusive::bstree_impl::count(const key_type & key) const
```

AST · строки 1611–1612

```
1612 Возвращает size_type(this->count(key, this->key_comp()))
```

<a id="sym-1673917"></a>

## boost::intrusive::bstree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1625 · function

```
size_type boost::intrusive::bstree_impl::count(const KeyType & key,KeyTypeKeyCompare comp) const
```

AST · строки 1625–1631

```
1627 Объявляет — std::pair<const_iterator, const_iterator> ret = this->equal_range(key, comp);
1628 Объявляет — size_type n = 0;
1629 Цикл — for(; ret.first != ret.second; ++ret.first)
1629   Операция — ++n
1630 Возвращает n
```

<a id="sym-1673918"></a>

## boost::intrusive::bstree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1637 · function

```
size_type boost::intrusive::bstree_impl::count(const key_type & key)
```

AST · строки 1637–1638

```
1638 Возвращает size_type(this->count(key, this->key_comp()))
```

<a id="sym-1673919"></a>

## boost::intrusive::bstree_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1641 · function

```
size_type boost::intrusive::bstree_impl::count(const KeyType & key,KeyTypeKeyCompare comp)
```

AST · строки 1641–1647

```
1643 Объявляет — std::pair<const_iterator, const_iterator> ret = this->equal_range(key, comp);
1644 Объявляет — size_type n = 0;
1645 Цикл — for(; ret.first != ret.second; ++ret.first)
1645   Операция — ++n
1646 Возвращает n
```

<a id="sym-1673920"></a>

## boost::intrusive::bstree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1657 · prototype

```
iterator boost::intrusive::bstree_impl::lower_bound(const key_type & key)
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the first element whose
!   key is not less than k or end() if that element does not exist.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `key_compare` throws.
```

<a id="sym-1673921"></a>

## boost::intrusive::bstree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1665 · prototype

```
const_iterator boost::intrusive::bstree_impl::lower_bound(const key_type & key) const
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the first element whose
!   key is not less than k or end() if that element does not exist.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `key_compare` throws.
```

<a id="sym-1673922"></a>

## boost::intrusive::bstree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1669 · prototype

```
iterator boost::intrusive::bstree_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const key_type &)
```

<a id="sym-1673923"></a>

## boost::intrusive::bstree_impl::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1673 · prototype

```
const_iterator boost::intrusive::bstree_impl::lower_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::lower_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673924"></a>

## boost::intrusive::bstree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1681 · prototype

```
iterator boost::intrusive::bstree_impl::upper_bound(const key_type & key)
```

Комментарий исходника

```
! <b>Effects</b>: Returns an iterator to the first element whose
!   key is greater than k or end() if that element does not exist.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `key_compare` throws.
```

<a id="sym-1673925"></a>

## boost::intrusive::bstree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1694 · prototype

```
iterator boost::intrusive::bstree_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! <b>Requires</b>: key is a value such that `*this` is partitioned with respect to
!   !comp(key, nk), with nk the key_type of a value_type inserted into `*this`.
!
! <b>Effects</b>: Returns an iterator to the first element whose
!   key is greater than k according to comp or end() if that element
!   does not exist.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `comp` throws.
```

<a id="sym-1673926"></a>

## boost::intrusive::bstree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1697 · prototype

```
const_iterator boost::intrusive::bstree_impl::upper_bound(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const key_type &)
```

<a id="sym-1673927"></a>

## boost::intrusive::bstree_impl::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1701 · prototype

```
const_iterator boost::intrusive::bstree_impl::upper_bound(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::upper_bound(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673928"></a>

## boost::intrusive::bstree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1709 · prototype

```
iterator boost::intrusive::bstree_impl::find(const key_type & key)
```

Комментарий исходника

```
! <b>Effects</b>: Finds an iterator to the first element whose key is
!   k or end() if that element does not exist.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `key_compare` throws.
```

<a id="sym-1673929"></a>

## boost::intrusive::bstree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1722 · prototype

```
iterator boost::intrusive::bstree_impl::find(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! <b>Requires</b>: key is a value such that `*this` is partitioned with respect to
!   comp(nk, key) and !comp(key, nk), with comp(nk, key) implying !comp(key, nk),
!   and nk the key_type of a value_type inserted into `*this`.
!
! <b>Effects</b>: Finds an iterator to the first element whose key is
!   k or end() if that element does not exist.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `comp` throws.
```

<a id="sym-1673930"></a>

## boost::intrusive::bstree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1725 · prototype

```
const_iterator boost::intrusive::bstree_impl::find(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const key_type &)
```

<a id="sym-1673931"></a>

## boost::intrusive::bstree_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1729 · prototype

```
const_iterator boost::intrusive::bstree_impl::find(const KeyType & key,KeyTypeKeyCompare comp) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::find(const KeyType&,KeyTypeKeyCompare)
```

<a id="sym-1673932"></a>

## boost::intrusive::bstree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1738 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bstree_impl::equal_range(const key_type & key)
```

Комментарий исходника

```
! <b>Effects</b>: Finds a range containing all elements whose key is k or
!   an empty range that indicates the position where those elements would be
!   if they there is no elements with key k.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `key_compare` throws.
```

<a id="sym-1673933"></a>

## boost::intrusive::bstree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1752 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bstree_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp)
```

Комментарий исходника

```
! <b>Requires</b>: key is a value such that `*this` is partitioned with respect to
!   comp(nk, key) and !comp(key, nk), with comp(nk, key) implying !comp(key, nk),
!   with nk the key_type of a value_type inserted into `*this`.
!
! <b>Effects</b>: Finds a range containing all elements whose key is k or
!   an empty range that indicates the position where those elements would be
!   if they there is no elements with key k.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `comp` throws.
```

<a id="sym-1673934"></a>

## boost::intrusive::bstree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1755 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstree_impl::equal_range(const key_type & key) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::equal_range(const key_type &)
```

<a id="sym-1673935"></a>

## boost::intrusive::bstree_impl::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1760 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstree_impl::equal_range(const KeyType & key,KeyTypeKeyCompare comp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1673936"></a>

## boost::intrusive::bstree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1784 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bstree_impl::bounded_range(const key_type & lower_key,const key_type & upper_value,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! <b>Requires</b>:
!   `upper_key` shall not precede `lower_key` according to key_compare.
!   [key_comp()(upper_key, lower_key) shall be false]
!
!   If `lower_key` is equivalent to `upper_key`
!   [!key_comp()(upper_key, lower_key) && !key_comp()(lower_key, upper_key)] then
!   ('left_closed' || 'right_closed') must be false.
!
! <b>Effects</b>: Returns an a pair with the following criteria:
!
!   first = lower_bound(lower_key) if left_closed, upper_bound(lower_key) otherwise
!
!   second = upper_bound(upper_key) if right_closed, lower_bound(upper_key) otherwise
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `key_compare` throws.
!
! <b>Note</b>: This function can be more efficient than calling upper_bound
!   and lower_bound for lower_value and upper_value.
!
! <b>Note</b>: Experimental function, the interface might change in future releases.
```

<a id="sym-1673937"></a>

## boost::intrusive::bstree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1816 · prototype

```
std::pair<iterator,iterator> boost::intrusive::bstree_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed)
```

Комментарий исходника

```
! <b>Requires</b>:
!   `lower_key` is a value such that `*this` is partitioned with respect to
!   comp(nk, lower_key) if left_closed is true, with respect to !comp(lower_key, nk) otherwise.
!
! `upper_key` is a value such that `*this` is partitioned with respect to
!   !comp(upper_key, nk) if right_closed is true, with respect to comp(nk, upper_key) otherwise.
!
!   `upper_key` shall not precede `lower_key` according to comp
!   [comp(upper_key, lower_key) shall be false]
!
!   If `lower_key` is equivalent to `upper_key`
!   [!comp(upper_key, lower_key) && !comp(lower_key, upper_key)] then
!   ('left_closed' || 'right_closed') must be false.
!
! <b>Effects</b>: Returns an a pair with the following criteria:
!
!   first = lower_bound(lower_key, comp) if left_closed, upper_bound(lower_key, comp) otherwise
!
!   second = upper_bound(upper_key, comp) if right_closed, lower_bound(upper_key, comp) otherwise
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: If `comp` throws.
!
! <b>Note</b>: This function can be more efficient than calling upper_bound
!   and lower_bound for lower_key and upper_key.
!
! <b>Note</b>: Experimental function, the interface might change in future releases.
```

<a id="sym-1673938"></a>

## boost::intrusive::bstree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1820 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstree_impl::bounded_range(const key_type & lower_key,const key_type & upper_key,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const key_type &,const key_type &,bool,bool)
```

<a id="sym-1673939"></a>

## boost::intrusive::bstree_impl::bounded_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1825 · prototype

```
std::pair<const_iterator,const_iterator> boost::intrusive::bstree_impl::bounded_range(const KeyType & lower_key,const KeyType & upper_key,KeyTypeKeyCompare comp,bool left_closed,bool right_closed) const
```

Комментарий исходника

```
! @copydoc ::boost::intrusive::bstree::bounded_range(const KeyType&,const KeyType&,KeyTypeKeyCompare,bool,bool)
```

<a id="sym-1673940"></a>

## boost::intrusive::bstree_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1840 · prototype

```
iterator boost::intrusive::bstree_impl::s_iterator_to(reference value)
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid iterator i belonging to the set
!   that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>: This static function is available only if the <i>value traits</i>
!   is stateless.
```

<a id="sym-1673941"></a>

## boost::intrusive::bstree_impl::s_iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1854 · prototype

```
const_iterator boost::intrusive::bstree_impl::s_iterator_to(const_reference value)
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid const_iterator i belonging to the
!   set that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>: This static function is available only if the <i>value traits</i>
!   is stateless.
```

<a id="sym-1673942"></a>

## boost::intrusive::bstree_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1865 · prototype

```
iterator boost::intrusive::bstree_impl::iterator_to(reference value)
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid iterator i belonging to the set
!   that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673943"></a>

## boost::intrusive::bstree_impl::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1876 · prototype

```
const_iterator boost::intrusive::bstree_impl::iterator_to(const_reference value) const
```

Комментарий исходника

```
! <b>Requires</b>: value must be an lvalue and shall be in a set of
!   appropriate type. Otherwise the behavior is undefined.
!
! <b>Effects</b>: Returns: a valid const_iterator i belonging to the
!   set that points to the value
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673944"></a>

## boost::intrusive::bstree_impl::init_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1889 · prototype

```
void boost::intrusive::bstree_impl::init_node(reference value)
```

Комментарий исходника

```
! <b>Requires</b>: value shall not be in a container.
!
! <b>Effects</b>: init_node puts the hook of a value in a well-known default
!   state.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Constant time.
!
! <b>Note</b>: This function puts the hook in the well-known default state
!   used by auto_unlink and safe hooks.
```

<a id="sym-1673945"></a>

## boost::intrusive::bstree_impl::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1903 · function

```
pointer boost::intrusive::bstree_impl::unlink_leftmost_without_rebalance()
```

AST с фрагментами · строки 1903–1913

```
1905 Объявляет — node_ptr to_be_disposed(node_algorithms::unlink_leftmost_without_rebalance (this->header_ptr()));
1907 Если (!to_be_disposed)
1908   Возвращает 0
1909 Вызывает this->sz_traits().decrement()
1910 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
1911 Вызывает node_algorithms::init(to_be_disposed)
1912 Возвращает this->get_value_traits().to_value_ptr(to_be_disposed)
```

<a id="sym-1673946"></a>

## boost::intrusive::bstree_impl::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1931 · prototype

```
void boost::intrusive::bstree_impl::replace_node(iterator replace_this,reference with_this)
```

Комментарий исходника

```
! <b>Requires</b>: replace_this must be a valid iterator of *this
!   and with_this must not be inserted in any container.
!
! <b>Effects</b>: Replaces replace_this in its position in the
!   container with with_this. The container does not need to be rebalanced.
!
! <b>Complexity</b>: Constant.
!
! <b>Throws</b>: Nothing.
!
! <b>Note</b>: This function will break container ordering invariants if
!   with_this is not equivalent to *replace_this according to the
!   ordering rules. This function is faster than erasing and inserting
!   the node, since no rebalancing or comparison is needed.
```

<a id="sym-1673947"></a>

## boost::intrusive::bstree_impl::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1938 · prototype

```
void boost::intrusive::bstree_impl::rebalance()
```

Комментарий исходника

```
! <b>Effects</b>: Rebalances the tree.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Linear.
```

<a id="sym-1673948"></a>

## boost::intrusive::bstree_impl::rebalance_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1949 · prototype

```
iterator boost::intrusive::bstree_impl::rebalance_subtree(iterator r)
```

Комментарий исходника

```
! <b>Requires</b>: old_root is a node of a tree.
!
! <b>Effects</b>: Rebalances the subtree rooted at old_root.
!
! <b>Returns</b>: The new root of the subtree.
!
! <b>Throws</b>: Nothing.
!
! <b>Complexity</b>: Linear to the elements in the subtree.
```

<a id="sym-1673949"></a>

## boost::intrusive::bstree_impl::remove_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1965 · function

```
void boost::intrusive::bstree_impl::remove_node(reference value)
```

AST с фрагментами · строки 1965–1972

```
1967 Вызывает BOOST_INTRUSIVE_STATIC_ASSERT((!constant_time_size))
1968 Объявляет — node_ptr to_remove(value_traits::to_node_ptr(value));
1969 Вызывает node_algorithms::unlink(to_remove)
1970 Вызывает BOOST_IF_CONSTEXPR(safemode_or_autounlink)
1971 Вызывает node_algorithms::init(to_remove)
```

<a id="sym-1673950"></a>

## boost::intrusive::bstree_impl::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1990 · prototype

```
void boost::intrusive::bstree_impl::merge_unique(bstree<T,Options2...> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673951"></a>

## boost::intrusive::bstree_impl::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 1993 · function

```
void boost::intrusive::bstree_impl::merge_unique(bstree_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,AlgoType,HeaderHolder> & source)
```

AST · строки 1993–2009

```
1997 Объявляет — node_ptr it (node_algorithms::begin_node(source.header_ptr())) , itend(node_algorithms::end_node (source.header_ptr()));
2000 Цикл с условием — while(it != itend)
2001   Объявляет — node_ptr const p(it);
2002   Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || !node_algorithms::unique(p))
2003   Записывает в it значение node_algorithms::next_node(it)
2004   Если ( node_algorithms::transfer_unique(this->header_ptr(), this->key_node_comp(this->key_comp()), source.header_ptr(), p) )
2005     Вызывает source.sz_traits().decrement()
2006     Вызывает this->sz_traits().increment()
```

<a id="sym-1673952"></a>

## boost::intrusive::bstree_impl::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2026 · prototype

```
void boost::intrusive::bstree_impl::merge_equal(bstree<T,Options2...> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1673953"></a>

## boost::intrusive::bstree_impl::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2029 · function

```
void boost::intrusive::bstree_impl::merge_equal(bstree_impl<ValueTraits,VoidOrKeyOfValue,Compare2,SizeType,ConstantTimeSize,AlgoType,HeaderHolder> & source)
```

AST · строки 2029–2044

```
2033 Объявляет — node_ptr it (node_algorithms::begin_node(source.header_ptr())) , itend(node_algorithms::end_node (source.header_ptr()));
2036 Цикл с условием — while(it != itend)
2037   Объявляет — node_ptr const p(it);
2038   Вызывает BOOST_INTRUSIVE_SAFE_HOOK_DEFAULT_ASSERT(!safemode_or_autounlink || !node_algorithms::unique(p))
2039   Записывает в it значение node_algorithms::next_node(it)
2040   Вызывает node_algorithms::transfer_equal(this->header_ptr(), this->key_node_comp(this->key_comp()), source.header_ptr(), p)
2041   Вызывает source.sz_traits().decrement()
2042   Вызывает this->sz_traits().increment()
```

<a id="sym-1673954"></a>

## boost::intrusive::bstree_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2053 · function

```
void boost::intrusive::bstree_impl::check(ExtraChecker extra_checker) const
```

AST · строки 2053–2061

```
2055 Операция — typedef detail::key_nodeptr_comp<key_compare, value_traits, key_of_value> nodeptr_comp_t;
2056 Объявляет — nodeptr_comp_t nodeptr_comp(this->key_comp(), &this->get_value_traits());
2057 Операция — typedef typename get_node_checker<AlgoType, ValueTraits, nodeptr_comp_t, ExtraChecker>::type node_checker_t;
2058 Объявляет — typename node_checker_t::return_type checker_return;
2059 Вызывает node_algorithms::check(this->header_ptr(), node_checker_t(nodeptr_comp, extra_checker), checker_return)
2060 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!constant_time_size || this->sz_traits().get_size() == checker_return.node_count)
```

<a id="sym-1673955"></a>

## boost::intrusive::bstree_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2069 · function

```
void boost::intrusive::bstree_impl::check() const
```

AST · строки 2069–2072

```
2071 Вызывает check(detail::empty_node_checker<ValueTraits>())
```

<a id="sym-1673956"></a>

## boost::intrusive::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2074 · function

```
bool boost::intrusive::operator ==(const bstree_impl & x,const bstree_impl & y)
```

AST · строки 2074–2080

```
2076 Если (constant_time_size && x.size() != y.size())
2077   Возвращает false
2079 Возвращает boost::intrusive::algo_equal(x.cbegin(), x.cend(), y.cbegin(), y.cend())
```

<a id="sym-1673957"></a>

## boost::intrusive::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2082 · function

```
bool boost::intrusive::operator !=(const bstree_impl & x,const bstree_impl & y)
```

AST · строки 2082–2083

```
2083 Возвращает !(x == y)
```

<a id="sym-1673958"></a>

## boost::intrusive::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2085 · function

```
bool boost::intrusive::operator <(const bstree_impl & x,const bstree_impl & y)
```

AST · строки 2085–2086

```
2086 Возвращает ::boost::intrusive::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1673959"></a>

## boost::intrusive::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2088 · function

```
bool boost::intrusive::operator >(const bstree_impl & x,const bstree_impl & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 2088–2089

```
2089 Возвращает y < x
```

<a id="sym-1673960"></a>

## boost::intrusive::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2091 · function

```
bool boost::intrusive::operator <=(const bstree_impl & x,const bstree_impl & y)
```

AST · строки 2091–2092

```
2092 Возвращает !(x > y)
```

<a id="sym-1673961"></a>

## boost::intrusive::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2094 · function

```
bool boost::intrusive::operator >=(const bstree_impl & x,const bstree_impl & y)
```

AST · строки 2094–2095

```
2095 Возвращает !(x < y)
```

<a id="sym-1673962"></a>

## boost::intrusive::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2097 · function

```
void boost::intrusive::swap(bstree_impl & x,bstree_impl & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 2097–2098

```
2098 Вызывает x.swap(y)
```

<a id="sym-1673963"></a>

## boost::intrusive::bstree_impl::private_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2103 · function

```
iterator boost::intrusive::bstree_impl::private_erase(const_iterator b,const_iterator e,size_type & n,Disposer disposer)
```

AST · строки 2103–2108

```
2105 Цикл — for(n = 0; b != e; ++n)
2106   Вызывает this->erase_and_dispose(b++, disposer)
2107 Возвращает b.unconst()
```

<a id="sym-1673964"></a>

## boost::intrusive::bstree_impl::private_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2110 · function

```
iterator boost::intrusive::bstree_impl::private_erase(const_iterator b,const_iterator e,size_type & n)
```

AST · строки 2110–2115

```
2112 Цикл — for(n = 0; b != e; ++n)
2113   Вызывает this->erase(b++)
2114 Возвращает b.unconst()
```

<a id="sym-1673965"></a>

## boost::intrusive::bstree::bstree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2192 · function

```
boost::intrusive::bstree::bstree()
```

AST · строки 2192–2194

```
2193 Инициализирует — : Base()
2194 Пустое тело функции.
```

<a id="sym-1673966"></a>

## boost::intrusive::bstree::bstree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2196 · function

```
boost::intrusive::bstree::bstree(const key_compare & cmp,const value_traits & v_traits=value_traits ())
```

AST · строки 2196–2198

```
2197 Инициализирует — : Base(cmp, v_traits)
2198 Пустое тело функции.
```

<a id="sym-1673967"></a>

## boost::intrusive::bstree::bstree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2201 · function

```
boost::intrusive::bstree::bstree(bool unique,Iterator b,Iterator e,const key_compare & cmp=key_compare (),const value_traits & v_traits=value_traits ())
```

AST · строки 2201–2205

```
2204 Инициализирует — : Base(unique, b, e, cmp, v_traits)
2205 Пустое тело функции.
```

<a id="sym-1673968"></a>

## boost::intrusive::bstree::bstree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2207 · function

```
boost::intrusive::bstree::bstree(BOOST_RV_REF (bstree)x)
```

AST · строки 2207–2209

```
2208 Инициализирует — : Base(BOOST_MOVE_BASE(Base, x))
2209 Пустое тело функции.
```

<a id="sym-1673969"></a>

## boost::intrusive::bstree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2211 · function

```
bstree & boost::intrusive::bstree::operator =(BOOST_RV_REF (bstree)x)
```

Границы Ctags с фрагментами · строки 2211–2212

```
2212 Возвращает static_cast<bstree &>(this->Base::operator=(BOOST_MOVE_BASE(Base, x)))
```

<a id="sym-1673970"></a>

## boost::intrusive::bstree::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2215 · function

```
void boost::intrusive::bstree::clone_from(const bstree & src,Cloner cloner,Disposer disposer)
```

Передаёт управление Base::clone_from с аргументами src, cloner, disposer. Сам вызов записан как отдельная инструкция.

AST · строки 2215–2216

```
2216 Вызывает Base::clone_from(src, cloner, disposer)
```

<a id="sym-1673971"></a>

## boost::intrusive::bstree::clone_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2219 · function

```
void boost::intrusive::bstree::clone_from(BOOST_RV_REF (bstree)src,Cloner cloner,Disposer disposer)
```

AST · строки 2219–2220

```
2220 Вызывает Base::clone_from(BOOST_MOVE_BASE(Base, src), cloner, disposer)
```

<a id="sym-1673972"></a>

## boost::intrusive::bstree::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2223 · function

```
BOOST_INTRUSIVE_NO_DANGLING bstree & boost::intrusive::bstree::container_from_end_iterator(iterator end_iterator)
```

Границы Ctags · строки 2223–2224

```
2224 Возвращает static_cast<bstree &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673973"></a>

## boost::intrusive::bstree::container_from_end_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2227 · function

```
BOOST_INTRUSIVE_NO_DANGLING const bstree & boost::intrusive::bstree::container_from_end_iterator(const_iterator end_iterator)
```

Границы Ctags · строки 2227–2228

```
2228 Возвращает static_cast<const bstree &>(Base::container_from_end_iterator(end_iterator))
```

<a id="sym-1673974"></a>

## boost::intrusive::bstree::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2231 · function

```
BOOST_INTRUSIVE_NO_DANGLING bstree & boost::intrusive::bstree::container_from_iterator(iterator it)
```

Границы Ctags · строки 2231–2232

```
2232 Возвращает static_cast<bstree &>(Base::container_from_iterator(it))
```

<a id="sym-1673975"></a>

## boost::intrusive::bstree::container_from_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree.hpp, строка 2235 · function

```
BOOST_INTRUSIVE_NO_DANGLING const bstree & boost::intrusive::bstree::container_from_iterator(const_iterator it)
```

Границы Ctags · строки 2235–2236

```
2236 Возвращает static_cast<const bstree &>(Base::container_from_iterator(it))
```

<a id="sym-1673976"></a>

## boost::intrusive::insert_commit_data_t::insert_commit_data_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 41 · function

```
boost::intrusive::insert_commit_data_t::insert_commit_data_t()
```

AST · строки 41–43

```
42 Инициализирует — : link_left(false), node()
43 Пустое тело функции.
```

<a id="sym-1673977"></a>

## boost::intrusive::detail::bstree_node_checker::return_type::return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 70 · function

```
boost::intrusive::detail::bstree_node_checker::return_type::return_type()
```

AST · строки 70–72

```
71 Инициализирует — : min_key_node_ptr(const_node_ptr()), max_key_node_ptr(const_node_ptr()), node_count(0)
72 Пустое тело функции.
```

<a id="sym-1673978"></a>

## boost::intrusive::detail::bstree_node_checker::bstree_node_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 79 · function

```
boost::intrusive::detail::bstree_node_checker::bstree_node_checker(const NodePtrCompare & comp,ExtraChecker extra_checker)
```

AST · строки 79–81

```
80 Инициализирует — : base_checker_t(extra_checker), comp_(comp)
81 Пустое тело функции.
```

<a id="sym-1673979"></a>

## boost::intrusive::detail::bstree_node_checker::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 83 · function

```
void boost::intrusive::detail::bstree_node_checker::operator () (const_node_ptr p,const return_type & check_return_left,const return_type & check_return_right,return_type & check_return)
```

AST · строки 83–93

```
87 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!check_return_left.max_key_node_ptr || !comp_(p, check_return_left.max_key_node_ptr))
88 Вызывает BOOST_INTRUSIVE_INVARIANT_ASSERT(!check_return_right.min_key_node_ptr || !comp_(check_return_right.min_key_node_ptr, p))
89 Записывает в check_return.min_key_node_ptr значение node_traits::get_left(p)? check_return_left.min_key_node_ptr : p
90 Записывает в check_return.max_key_node_ptr значение node_traits::get_right(p)? check_return_right.max_key_node_ptr : p
91 Записывает в check_return.node_count значение check_return_left.node_count + check_return_right.node_count + 1
92 Вызывает base_checker_t::operator()(p, check_return_left, check_return_right, check_return)
```

<a id="sym-1673980"></a>

## boost::intrusive::bstree_algorithms::dispose_subtree_disposer::dispose_subtree_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 189 · function

```
boost::intrusive::bstree_algorithms::dispose_subtree_disposer::dispose_subtree_disposer(Disposer & disp,node_ptr subtree)
```

AST · строки 189–191

```
190 Инициализирует — : disposer_(&disp), subtree_(subtree)
191 Пустое тело функции.
```

<a id="sym-1673981"></a>

## boost::intrusive::bstree_algorithms::dispose_subtree_disposer::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 193 · function

```
void boost::intrusive::bstree_algorithms::dispose_subtree_disposer::release()
```

Выполняет присваивание disposer_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–194

```
194 Записывает в disposer_ значение 0
```

<a id="sym-1673982"></a>

## boost::intrusive::bstree_algorithms::dispose_subtree_disposer::~dispose_subtree_disposer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 196 · function

```
boost::intrusive::bstree_algorithms::dispose_subtree_disposer::~dispose_subtree_disposer()
```

AST · строки 196–201

```
198 Если (disposer_)
199   Вызывает dispose_subtree(subtree_, *disposer_)
```

<a id="sym-1673983"></a>

## boost::intrusive::bstree_algorithms::begin_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 216 · function

```
node_ptr boost::intrusive::bstree_algorithms::begin_node(const_node_ptr header)
```

Возвращает результат node_traits::get_left с аргументами header. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–217

```
217 Возвращает node_traits::get_left(header)
```

<a id="sym-1673984"></a>

## boost::intrusive::bstree_algorithms::end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 226 · function

```
node_ptr boost::intrusive::bstree_algorithms::end_node(const_node_ptr header)
```

Возвращает результат detail::uncast с аргументами header. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–227

```
227 Возвращает detail::uncast(header)
```

<a id="sym-1673985"></a>

## boost::intrusive::bstree_algorithms::root_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 236 · function

```
node_ptr boost::intrusive::bstree_algorithms::root_node(const_node_ptr header)
```

AST · строки 236–240

```
238 Объявляет — node_ptr p = node_traits::get_parent(header);
239 Возвращает p ? p : detail::uncast(header)
```

<a id="sym-1673986"></a>

## boost::intrusive::bstree_algorithms::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 250 · function

```
bool boost::intrusive::bstree_algorithms::unique(const_node_ptr n)
```

AST · строки 250–251

```
251 Возвращает !NodeTraits::get_parent(n)
```

<a id="sym-1673987"></a>

## boost::intrusive::bstree_algorithms::get_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 261 · prototype

```
node_ptr boost::intrusive::bstree_algorithms::get_header(const_node_ptr n)
```

Комментарий исходника

```
! <b>Requires</b>: 'n' is a node of the tree or a header node.
!
! <b>Effects</b>: Returns the header of the tree.
!
! <b>Complexity</b>: Logarithmic.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673988"></a>

## boost::intrusive::bstree_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 279 · function

```
void boost::intrusive::bstree_algorithms::swap_nodes(node_ptr node1,node_ptr node2)
```

AST · строки 279–286

```
281 Если (node1 == node2)
282   Завершает вызов без значения
284 Объявляет — node_ptr header1(base_type::get_header(node1)), header2(base_type::get_header(node2));
285 Вызывает swap_nodes(node1, header1, node2, header2)
```

<a id="sym-1673989"></a>

## boost::intrusive::bstree_algorithms::swap_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 303 · function

```
void boost::intrusive::bstree_algorithms::swap_nodes(node_ptr node1,node_ptr header1,node_ptr node2,node_ptr header2)
```

AST · строки 303–443

```
305 Если (node1 == node2)
306   Завершает вызов без значения
310 Если (header1 != header2)
312   Если (node1 == NodeTraits::get_left(header1))
313     Вызывает NodeTraits::set_left(header1, node2)
316   Если (node1 == NodeTraits::get_right(header1))
317     Вызывает NodeTraits::set_right(header1, node2)
320   Если (node1 == NodeTraits::get_parent(header1))
321     Вызывает NodeTraits::set_parent(header1, node2)
325   Если (node2 == NodeTraits::get_left(header2))
326     Вызывает NodeTraits::set_left(header2, node1)
329   Если (node2 == NodeTraits::get_right(header2))
330     Вызывает NodeTraits::set_right(header2, node1)
333   Если (node2 == NodeTraits::get_parent(header2))
334     Вызывает NodeTraits::set_parent(header2, node1)
337 Иначе
340   Если (node1 == NodeTraits::get_left(header1))
341     Вызывает NodeTraits::set_left(header1, node2)
343   Иначе
343     Если (node2 == NodeTraits::get_left(header2))
344       Вызывает NodeTraits::set_left(header2, node1)
347   Если (node1 == NodeTraits::get_right(header1))
348     Вызывает NodeTraits::set_right(header1, node2)
350   Иначе
350     Если (node2 == NodeTraits::get_right(header2))
351       Вызывает NodeTraits::set_right(header2, node1)
354   Если (node1 == NodeTraits::get_parent(header1))
355     Вызывает NodeTraits::set_parent(header1, node2)
357   Иначе
357     Если (node2 == NodeTraits::get_parent(header2))
358       Вызывает NodeTraits::set_parent(header2, node1)
363   Если (node1 == NodeTraits::get_parent(node2))
364     Вызывает NodeTraits::set_parent(node2, node2)
366     Если (node2 == NodeTraits::get_right(node1))
367       Вызывает NodeTraits::set_right(node1, node1)
369     Иначе
370       Вызывает NodeTraits::set_left(node1, node1)
373   Иначе
373     Если (node2 == NodeTraits::get_parent(node1))
374       Вызывает NodeTraits::set_parent(node1, node1)
376       Если (node1 == NodeTraits::get_right(node2))
377         Вызывает NodeTraits::set_right(node2, node2)
379       Иначе
380         Вызывает NodeTraits::set_left(node2, node2)
386 Объявляет — node_ptr temp;
388 Записывает в temp значение NodeTraits::get_left(node1)
389 Вызывает NodeTraits::set_left(node1, NodeTraits::get_left(node2))
390 Вызывает NodeTraits::set_left(node2, temp)
392 Записывает в temp значение NodeTraits::get_right(node1)
393 Вызывает NodeTraits::set_right(node1, NodeTraits::get_right(node2))
394 Вызывает NodeTraits::set_right(node2, temp)
396 Записывает в temp значение NodeTraits::get_parent(node1)
397 Вызывает NodeTraits::set_parent(node1, NodeTraits::get_parent(node2))
398 Вызывает NodeTraits::set_parent(node2, temp)
401 Если ((temp = NodeTraits::get_left(node1)))
402   Вызывает NodeTraits::set_parent(temp, node1)
404 Если ((temp = NodeTraits::get_right(node1)))
405   Вызывает NodeTraits::set_parent(temp, node1)
408 Если ((temp = NodeTraits::get_left(node2)))
409   Вызывает NodeTraits::set_parent(temp, node2)
411 Если ((temp = NodeTraits::get_right(node2)))
412   Вызывает NodeTraits::set_parent(temp, node2)
416 Если ((temp = NodeTraits::get_parent(node1)) == NodeTraits::get_parent(node2))
418   Объявляет — const node_ptr left = NodeTraits::get_left(temp);
419   Вызывает NodeTraits::set_left(temp, NodeTraits::get_right(temp))
420   Вызывает NodeTraits::set_right(temp, left)
421 Иначе
422   Если ((temp = NodeTraits::get_parent(node1)) && //The header has been already updated so avoid it temp != header2)
425     Если (NodeTraits::get_left(temp) == node2)
426       Вызывает NodeTraits::set_left(temp, node1)
428     Если (NodeTraits::get_right(temp) == node2)
429       Вызывает NodeTraits::set_right(temp, node1)
432   Если ((temp = NodeTraits::get_parent(node2)) && //The header has been already updated so avoid it temp != header1)
435     Если (NodeTraits::get_left(temp) == node1)
436       Вызывает NodeTraits::set_left(temp, node2)
438     Если (NodeTraits::get_right(temp) == node1)
439       Вызывает NodeTraits::set_right(temp, node2)
```

<a id="sym-1673990"></a>

## boost::intrusive::bstree_algorithms::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 459 · function

```
void boost::intrusive::bstree_algorithms::replace_node(node_ptr node_to_be_replaced,node_ptr new_node)
```

AST · строки 459–462

```
461 Вызывает replace_node(node_to_be_replaced, base_type::get_header(node_to_be_replaced), new_node)
```

<a id="sym-1673991"></a>

## boost::intrusive::bstree_algorithms::replace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 478 · function

```
void boost::intrusive::bstree_algorithms::replace_node(node_ptr node_to_be_replaced,node_ptr header,node_ptr new_node)
```

AST · строки 478–518

```
480 Вызывает BOOST_ASSERT(node_to_be_replaced != new_node)
483 Если (node_to_be_replaced == NodeTraits::get_left(header))
484   Вызывает NodeTraits::set_left(header, new_node)
487 Если (node_to_be_replaced == NodeTraits::get_right(header))
488   Вызывает NodeTraits::set_right(header, new_node)
491 Если (node_to_be_replaced == NodeTraits::get_parent(header))
492   Вызывает NodeTraits::set_parent(header, new_node)
496 Объявляет — node_ptr temp;
497 Вызывает NodeTraits::set_left(new_node, NodeTraits::get_left(node_to_be_replaced))
498 Вызывает NodeTraits::set_right(new_node, NodeTraits::get_right(node_to_be_replaced))
499 Вызывает NodeTraits::set_parent(new_node, NodeTraits::get_parent(node_to_be_replaced))
502 Если ((temp = NodeTraits::get_left(new_node)))
503   Вызывает NodeTraits::set_parent(temp, new_node)
505 Если ((temp = NodeTraits::get_right(new_node)))
506   Вызывает NodeTraits::set_parent(temp, new_node)
508 Если ((temp = NodeTraits::get_parent(new_node)) && //The header has been already updated so avoid it temp != header)
511   Если (NodeTraits::get_left(temp) == node_to_be_replaced)
512     Вызывает NodeTraits::set_left(temp, new_node)
514   Если (NodeTraits::get_right(temp) == node_to_be_replaced)
515     Вызывает NodeTraits::set_right(temp, new_node)
```

<a id="sym-1673992"></a>

## boost::intrusive::bstree_algorithms::next_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 528 · prototype

```
node_ptr boost::intrusive::bstree_algorithms::next_node(node_ptr n)
```

Комментарий исходника

```
! <b>Requires</b>: 'n' is a node from the tree except the header.
!
! <b>Effects</b>: Returns the next node of the tree.
!
! <b>Complexity</b>: Average constant time.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673993"></a>

## boost::intrusive::bstree_algorithms::prev_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 537 · prototype

```
node_ptr boost::intrusive::bstree_algorithms::prev_node(node_ptr n)
```

Комментарий исходника

```
! <b>Requires</b>: 'n' is a node from the tree except the leftmost node.
!
! <b>Effects</b>: Returns the previous node of the tree.
!
! <b>Complexity</b>: Average constant time.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673994"></a>

## boost::intrusive::bstree_algorithms::minimum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 546 · prototype

```
node_ptr boost::intrusive::bstree_algorithms::minimum(node_ptr n)
```

Комментарий исходника

```
! <b>Requires</b>: 'n' is a node of a tree but not the header.
!
! <b>Effects</b>: Returns the minimum node of the subtree starting at p.
!
! <b>Complexity</b>: Logarithmic to the size of the subtree.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673995"></a>

## boost::intrusive::bstree_algorithms::maximum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 555 · prototype

```
node_ptr boost::intrusive::bstree_algorithms::maximum(node_ptr n)
```

Комментарий исходника

```
! <b>Requires</b>: 'n' is a node of a tree but not the header.
!
! <b>Effects</b>: Returns the maximum node of the subtree starting at p.
!
! <b>Complexity</b>: Logarithmic to the size of the subtree.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1673996"></a>

## boost::intrusive::bstree_algorithms::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 567 · function

```
void boost::intrusive::bstree_algorithms::init(node_ptr n)
```

AST · строки 567–572

```
569 Вызывает NodeTraits::set_parent(n, node_ptr())
570 Вызывает NodeTraits::set_left(n, node_ptr())
571 Вызывает NodeTraits::set_right(n, node_ptr())
```

<a id="sym-1673997"></a>

## boost::intrusive::bstree_algorithms::inited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 579 · function

```
bool boost::intrusive::bstree_algorithms::inited(const_node_ptr n)
```

AST · строки 579–584

```
581 Возвращает !NodeTraits::get_parent(n) && !NodeTraits::get_left(n) && !NodeTraits::get_right(n)
```

<a id="sym-1673998"></a>

## boost::intrusive::bstree_algorithms::init_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 596 · function

```
void boost::intrusive::bstree_algorithms::init_header(node_ptr header)
```

AST · строки 596–601

```
598 Вызывает NodeTraits::set_parent(header, node_ptr())
599 Вызывает NodeTraits::set_left(header, header)
600 Вызывает NodeTraits::set_right(header, header)
```

<a id="sym-1673999"></a>

## boost::intrusive::bstree_algorithms::clear_and_dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 615 · function

```
void boost::intrusive::bstree_algorithms::clear_and_dispose(node_ptr header,Disposer disposer)
```

AST · строки 615–622

```
617 Объявляет — node_ptr source_root = NodeTraits::get_parent(header);
618 Если (!source_root)
619   Завершает вызов без значения
620 Вызывает dispose_subtree(source_root, disposer)
621 Вызывает init_header(header)
```

<a id="sym-1674000"></a>

## boost::intrusive::bstree_algorithms::unlink_leftmost_without_rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/intrusive/bstree_algorithms.hpp, строка 637 · function

```
node_ptr boost::intrusive::bstree_algorithms::unlink_leftmost_without_rebalance(node_ptr header)
```

AST · строки 637–665

```
639 Объявляет — node_ptr leftmost = NodeTraits::get_left(header);
640 Если (leftmost == header)
641   Возвращает node_ptr()
642 Объявляет — node_ptr leftmost_parent(NodeTraits::get_parent(leftmost));
643 Объявляет — node_ptr leftmost_right (NodeTraits::get_right(leftmost));
644 Объявляет — bool is_root = leftmost_parent == header;
646 Если (leftmost_right)
647   Вызывает NodeTraits::set_parent(leftmost_right, leftmost_parent)
648   Вызывает NodeTraits::set_left(header, base_type::minimum(leftmost_right))
650   Если (is_root)
651     Вызывает NodeTraits::set_parent(header, leftmost_right)
652   Иначе
653     Вызывает NodeTraits::set_left(NodeTraits::get_parent(header), leftmost_right)
655 Иначе
655   Если (is_root)
656     Вызывает NodeTraits::set_parent(header, node_ptr())
657     Вызывает NodeTraits::set_left(header, header)
658     Вызывает NodeTraits::set_right(header, header)
660   Иначе
661     Вызывает NodeTraits::set_left(leftmost_parent, node_ptr())
662     Вызывает NodeTraits::set_left(header, leftmost_parent)
664 Возвращает leftmost
```

