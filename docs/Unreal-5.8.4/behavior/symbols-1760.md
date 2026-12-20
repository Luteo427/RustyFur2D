# Записи 1759001–1760000

[По модулям](README.md) · [Предыдущий том](symbols-1759.md) · [Следующий том](symbols-1761.md)

<a id="sym-1759001"></a>

## boost::pthread::pthread_mutex_scoped_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_mutex_scoped_lock.hpp, строка 29 · function

```
void boost::pthread::pthread_mutex_scoped_lock::unlock()
```

Границы Ctags · строки 29–33

```
31 Вызывает BOOST_VERIFY(!posix::pthread_mutex_unlock(m))
32 Записывает в locked значение false
```

<a id="sym-1759002"></a>

## boost::pthread::pthread_mutex_scoped_lock::unlock_if_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_mutex_scoped_lock.hpp, строка 34 · function

```
void boost::pthread::pthread_mutex_scoped_lock::unlock_if_locked()
```

AST · строки 34–40

```
36 Если (locked)
38   Вызывает unlock()
```

<a id="sym-1759003"></a>

## boost::pthread::pthread_mutex_scoped_lock::~pthread_mutex_scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_mutex_scoped_lock.hpp, строка 41 · function

```
boost::pthread::pthread_mutex_scoped_lock::~pthread_mutex_scoped_lock()
```

AST · строки 41–47

```
43 Если (locked)
45   Вызывает unlock()
```

<a id="sym-1759004"></a>

## boost::pthread::pthread_mutex_scoped_unlock::pthread_mutex_scoped_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_mutex_scoped_lock.hpp, строка 55 · function

```
boost::pthread::pthread_mutex_scoped_unlock::pthread_mutex_scoped_unlock(pthread_mutex_t * m_)
```

AST · строки 55–59

```
55 Инициализирует — : m(m_)
58 Вызывает BOOST_VERIFY(!posix::pthread_mutex_unlock(m))
```

<a id="sym-1759005"></a>

## boost::pthread::pthread_mutex_scoped_unlock::~pthread_mutex_scoped_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/pthread_mutex_scoped_lock.hpp, строка 60 · function

```
boost::pthread::pthread_mutex_scoped_unlock::~pthread_mutex_scoped_unlock()
```

AST · строки 60–63

```
62 Вызывает BOOST_VERIFY(!posix::pthread_mutex_lock(m))
```

<a id="sym-1759006"></a>

## boost::recursive_mutex::recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 57 · function

```
recursive_mutex boost::recursive_mutex::recursive_mutex()
```

AST · строки 57–96

```
59 Ветка препроцессора — #ifdef BOOST_THREAD_HAS_PTHREAD_MUTEXATTR_SETTYPE
60   Объявляет — pthread_mutexattr_t attr;
62   Объявляет — int const init_attr_res=pthread_mutexattr_init(&attr);
63   Если (init_attr_res)
65     Вызывает boost::throw_exception(thread_resource_error(init_attr_res, "boost:: recursive_mutex constructor failed in pthread_mutexattr_init"))
67   Объявляет — int const set_attr_res=pthread_mutexattr_settype(&attr,PTHREAD_MUTEX_RECURSIVE);
68   Если (set_attr_res)
70     Вызывает BOOST_VERIFY(!pthread_mutexattr_destroy(&attr))
71     Вызывает boost::throw_exception(thread_resource_error(set_attr_res, "boost:: recursive_mutex constructor failed in pthread_mutexattr_settype"))
74   Объявляет — int const res=posix::pthread_mutex_init(&m,&attr);
75   Если (res)
77     Вызывает BOOST_VERIFY(!pthread_mutexattr_destroy(&attr))
78     Вызывает boost::throw_exception(thread_resource_error(res, "boost:: recursive_mutex constructor failed in pthread_mutex_init"))
80   Вызывает BOOST_VERIFY(!pthread_mutexattr_destroy(&attr))
81   Ветка препроцессора — #else
82     Объявляет — int const res=posix::pthread_mutex_init(&m);
83     Если (res)
85       Вызывает boost::throw_exception(thread_resource_error(res, "boost:: recursive_mutex constructor failed in pthread_mutex_init"))
87     Объявляет — int const res2=posix::pthread_cond_init(&cond);
88     Если (res2)
90       Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&m))
91       Вызывает boost::throw_exception(thread_resource_error(res2, "boost:: recursive_mutex constructor failed in pthread_cond_init"))
93     Записывает в is_locked значение false
94     Записывает в count значение 0
```

<a id="sym-1759007"></a>

## boost::recursive_mutex::~recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 97 · function

```
boost::recursive_mutex::~recursive_mutex()
```

AST · строки 97–103

```
99 Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&m))
100 Ветка препроцессора — #ifndef BOOST_THREAD_HAS_PTHREAD_MUTEXATTR_SETTYPE
101   Вызывает BOOST_VERIFY(!posix::pthread_cond_destroy(&cond))
```

<a id="sym-1759008"></a>

## boost::recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 106 · function

```
void boost::recursive_mutex::lock()
```

AST · строки 106–109

```
108 Вызывает BOOST_VERIFY(!posix::pthread_mutex_lock(&m))
```

<a id="sym-1759009"></a>

## boost::recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 111 · function

```
void boost::recursive_mutex::unlock()
```

AST · строки 111–114

```
113 Вызывает BOOST_VERIFY(!posix::pthread_mutex_unlock(&m))
```

<a id="sym-1759010"></a>

## boost::recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 116 · function

```
bool boost::recursive_mutex::try_lock()
```

Границы Ctags · строки 116–121

```
118 Объявляет — int const res=posix::pthread_mutex_trylock(&m);
119 Вызывает BOOST_ASSERT(!res || res==EBUSY)
120 Возвращает !res
```

<a id="sym-1759011"></a>

## boost::recursive_mutex::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 124 · function

```
native_handle_type boost::recursive_mutex::native_handle()
```

Применяет унарный оператор & к m и возвращает результат.

AST · строки 124–127

```
126 Возвращает &m
```

<a id="sym-1759012"></a>

## boost::recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 130 · function

```
void boost::recursive_mutex::lock()
```

AST · строки 130–146

```
132 Объявляет — boost::pthread::pthread_mutex_scoped_lock const local_lock(&m);
133 Если (is_locked && pthread_equal(owner,pthread_self()))
135   Операция — ++count
136   Завершает вызов без значения
139 Цикл с условием — while(is_locked)
141   Вызывает BOOST_VERIFY(!posix::pthread_cond_wait(&cond,&m))
143 Записывает в is_locked значение true
144 Операция — ++count
145 Записывает в owner значение pthread_self()
```

<a id="sym-1759013"></a>

## boost::recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 148 · function

```
void boost::recursive_mutex::unlock()
```

AST · строки 148–156

```
150 Объявляет — boost::pthread::pthread_mutex_scoped_lock const local_lock(&m);
151 Если (!--count)
153   Записывает в is_locked значение false
155 Вызывает BOOST_VERIFY(!posix::pthread_cond_signal(&cond))
```

<a id="sym-1759014"></a>

## boost::recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 158 · function

```
bool boost::recursive_mutex::try_lock()
```

AST · строки 158–169

```
160 Объявляет — boost::pthread::pthread_mutex_scoped_lock const local_lock(&m);
161 Если (is_locked && !pthread_equal(owner,pthread_self()))
163   Возвращает false
165 Записывает в is_locked значение true
166 Операция — ++count
167 Записывает в owner значение pthread_self()
168 Возвращает true
```

<a id="sym-1759015"></a>

## boost::recursive_timed_mutex::recursive_timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 193 · function

```
recursive_timed_mutex boost::recursive_timed_mutex::recursive_timed_mutex()
```

AST · строки 193–231

```
195 Ветка препроцессора — #ifdef BOOST_USE_PTHREAD_RECURSIVE_TIMEDLOCK
196   Объявляет — pthread_mutexattr_t attr;
198   Объявляет — int const init_attr_res=pthread_mutexattr_init(&attr);
199   Если (init_attr_res)
201     Вызывает boost::throw_exception(thread_resource_error(init_attr_res, "boost:: recursive_timed_mutex constructor failed in pthread_mutexattr_init"))
203   Объявляет — int const set_attr_res=pthread_mutexattr_settype(&attr,PTHREAD_MUTEX_RECURSIVE);
204   Если (set_attr_res)
206     Вызывает boost::throw_exception(thread_resource_error(set_attr_res, "boost:: recursive_timed_mutex constructor failed in pthread_mutexattr_settype"))
209   Объявляет — int const res=posix::pthread_mutex_init(&m,&attr);
210   Если (res)
212     Вызывает BOOST_VERIFY(!pthread_mutexattr_destroy(&attr))
213     Вызывает boost::throw_exception(thread_resource_error(res, "boost:: recursive_timed_mutex constructor failed in pthread_mutex_init"))
215   Вызывает BOOST_VERIFY(!pthread_mutexattr_destroy(&attr))
216   Ветка препроцессора — #else
217     Объявляет — int const res=posix::pthread_mutex_init(&m);
218     Если (res)
220       Вызывает boost::throw_exception(thread_resource_error(res, "boost:: recursive_timed_mutex constructor failed in pthread_mutex_init"))
222     Объявляет — int const res2=posix::pthread_cond_init(&cond);
223     Если (res2)
225       Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&m))
226       Вызывает boost::throw_exception(thread_resource_error(res2, "boost:: recursive_timed_mutex constructor failed in pthread_cond_init"))
228     Записывает в is_locked значение false
229     Записывает в count значение 0
```

<a id="sym-1759016"></a>

## boost::recursive_timed_mutex::~recursive_timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 232 · function

```
boost::recursive_timed_mutex::~recursive_timed_mutex()
```

AST · строки 232–238

```
234 Вызывает BOOST_VERIFY(!posix::pthread_mutex_destroy(&m))
235 Ветка препроцессора — #ifndef BOOST_USE_PTHREAD_RECURSIVE_TIMEDLOCK
236   Вызывает BOOST_VERIFY(!posix::pthread_cond_destroy(&cond))
```

<a id="sym-1759017"></a>

## boost::recursive_timed_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 242 · function

```
bool boost::recursive_timed_mutex::timed_lock(TimeDuration const & relative_time)
```

AST · строки 242–267

```
244 Если (relative_time.is_pos_infinity())
246   Вызывает lock()
247   Возвращает true
249 Если (relative_time.is_special())
251   Возвращает true
253 Объявляет — detail::platform_duration d(relative_time);
254 Ветка препроцессора — #if defined(BOOST_THREAD_HAS_MONO_CLOCK) && !defined(BOOST_THREAD_INTERNAL_CLOCK_IS_MONO)
255   Объявляет — const detail::mono_platform_timepoint ts(detail::mono_platform_clock::now() + d);
256   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
257   Цикл с условием — while ( ! do_try_lock_until(detail::internal_platform_clock::now() + d) )
259     Записывает в d значение ts - detail::mono_platform_clock::now()
260     Если ( d <= detail::platform_duration::zero() )
260       Возвращает false
261     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
263   Возвращает true
264   Ветка препроцессора — #else
265     Возвращает do_try_lock_until(detail::internal_platform_clock::now() + d)
```

<a id="sym-1759018"></a>

## boost::recursive_timed_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 271 · function

```
void boost::recursive_timed_mutex::lock()
```

AST · строки 271–274

```
273 Вызывает BOOST_VERIFY(!posix::pthread_mutex_lock(&m))
```

<a id="sym-1759019"></a>

## boost::recursive_timed_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 276 · function

```
void boost::recursive_timed_mutex::unlock()
```

AST · строки 276–279

```
278 Вызывает BOOST_VERIFY(!posix::pthread_mutex_unlock(&m))
```

<a id="sym-1759020"></a>

## boost::recursive_timed_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 281 · function

```
bool boost::recursive_timed_mutex::try_lock()
```

AST · строки 281–286

```
283 Объявляет — int const res=posix::pthread_mutex_trylock(&m);
284 Вызывает BOOST_ASSERT(!res || res==EBUSY)
285 Возвращает !res
```

<a id="sym-1759021"></a>

## boost::recursive_timed_mutex::do_try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 288 · function

```
bool boost::recursive_timed_mutex::do_try_lock_until(detail::internal_platform_timepoint const & timeout)
```

AST · строки 288–293

```
290 Объявляет — int const res=pthread_mutex_timedlock(&m,&timeout.getTs());
291 Вызывает BOOST_ASSERT(!res || res==ETIMEDOUT)
292 Возвращает !res
```

<a id="sym-1759022"></a>

## boost::recursive_timed_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 371 · function

```
bool boost::recursive_timed_mutex::timed_lock(system_time const & abs_time)
```

AST · строки 371–387

```
373 Объявляет — const detail::real_platform_timepoint ts(abs_time);
374 Ветка препроцессора — #if defined BOOST_THREAD_INTERNAL_CLOCK_IS_MONO
375   Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
376   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
377   Цикл с условием — while ( ! do_try_lock_until(detail::internal_platform_clock::now() + d) )
379     Записывает в d значение ts - detail::real_platform_clock::now()
380     Если ( d <= detail::platform_duration::zero() )
380       Возвращает false
381     Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
383   Возвращает true
384   Ветка препроцессора — #else
385     Возвращает do_try_lock_until(ts)
```

<a id="sym-1759023"></a>

## boost::recursive_timed_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 391 · function

```
bool boost::recursive_timed_mutex::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 391–394

```
393 Возвращает try_lock_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759024"></a>

## boost::recursive_timed_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 396 · function

```
bool boost::recursive_timed_mutex::try_lock_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 396–409

```
398 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
399 Объявляет — common_duration d(t - Clock::now());
400 Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
401 Цикл с условием — while ( ! try_lock_until(detail::internal_chrono_clock::now() + d))
403   Записывает в d значение t - Clock::now()
404   Если ( d <= common_duration::zero() )
404     Возвращает false
405   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
407 Возвращает true
```

<a id="sym-1759025"></a>

## boost::recursive_timed_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 411 · function

```
bool boost::recursive_timed_mutex::try_lock_until(const chrono::time_point<detail::internal_chrono_clock,Duration> & t)
```

AST · строки 411–415

```
413 Объявляет — detail::internal_platform_timepoint ts(t);
414 Возвращает do_try_lock_until(ts)
```

<a id="sym-1759026"></a>

## boost::recursive_timed_mutex::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/recursive_mutex.hpp, строка 420 · function

```
native_handle_type boost::recursive_timed_mutex::native_handle()
```

Применяет унарный оператор & к m и возвращает результат.

AST · строки 420–423

```
422 Возвращает &m
```

<a id="sym-1759027"></a>

## boost::shared_mutex::state_data::state_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 35 · function

```
boost::shared_mutex::state_data::state_data()
```

AST · строки 35–40

```
35 Инициализирует — : shared_count(0), exclusive(false), upgrade(false), exclusive_waiting_blocked(false)
40 Пустое тело функции.
```

<a id="sym-1759028"></a>

## boost::shared_mutex::state_data::assert_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 42 · function

```
void boost::shared_mutex::state_data::assert_free() const
```

AST · строки 42–47

```
44 Вызывает BOOST_ASSERT( ! exclusive )
45 Вызывает BOOST_ASSERT( ! upgrade )
46 Вызывает BOOST_ASSERT( shared_count==0 )
```

<a id="sym-1759029"></a>

## boost::shared_mutex::state_data::assert_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 49 · function

```
void boost::shared_mutex::state_data::assert_locked() const
```

AST · строки 49–54

```
51 Вызывает BOOST_ASSERT( exclusive )
52 Вызывает BOOST_ASSERT( shared_count==0 )
53 Вызывает BOOST_ASSERT( ! upgrade )
```

<a id="sym-1759030"></a>

## boost::shared_mutex::state_data::assert_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 56 · function

```
void boost::shared_mutex::state_data::assert_lock_shared() const
```

AST · строки 56–63

```
58 Вызывает BOOST_ASSERT( ! exclusive )
59 Вызывает BOOST_ASSERT( shared_count>0 )
```

<a id="sym-1759031"></a>

## boost::shared_mutex::state_data::assert_lock_upgraded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 65 · function

```
void boost::shared_mutex::state_data::assert_lock_upgraded() const
```

AST · строки 65–70

```
67 Вызывает BOOST_ASSERT( ! exclusive )
68 Вызывает BOOST_ASSERT( upgrade )
69 Вызывает BOOST_ASSERT( shared_count>0 )
```

<a id="sym-1759032"></a>

## boost::shared_mutex::state_data::assert_lock_not_upgraded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 72 · function

```
void boost::shared_mutex::state_data::assert_lock_not_upgraded() const
```

Передаёт управление BOOST_ASSERT с аргументами  ! upgrade . Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает BOOST_ASSERT( ! upgrade )
```

<a id="sym-1759033"></a>

## boost::shared_mutex::state_data::can_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 77 · function

```
bool boost::shared_mutex::state_data::can_lock() const
```

AST · строки 77–80

```
79 Возвращает ! (shared_count || exclusive)
```

<a id="sym-1759034"></a>

## boost::shared_mutex::state_data::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 82 · function

```
void boost::shared_mutex::state_data::lock()
```

Выполняет присваивание exclusive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в exclusive значение true
```

<a id="sym-1759035"></a>

## boost::shared_mutex::state_data::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 87 · function

```
void boost::shared_mutex::state_data::unlock()
```

AST · строки 87–91

```
89 Записывает в exclusive значение false
90 Записывает в exclusive_waiting_blocked значение false
```

<a id="sym-1759036"></a>

## boost::shared_mutex::state_data::can_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 93 · function

```
bool boost::shared_mutex::state_data::can_lock_shared() const
```

AST · строки 93–96

```
95 Возвращает ! (exclusive || exclusive_waiting_blocked)
```

<a id="sym-1759037"></a>

## boost::shared_mutex::state_data::no_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 98 · function

```
bool boost::shared_mutex::state_data::no_shared() const
```

Результат определяет оператор == для левого операнда shared_count и правого операнда 0.

AST · строки 98–101

```
100 Возвращает shared_count==0
```

<a id="sym-1759038"></a>

## boost::shared_mutex::state_data::one_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 103 · function

```
bool boost::shared_mutex::state_data::one_shared() const
```

Результат определяет оператор == для левого операнда shared_count и правого операнда 1.

AST · строки 103–106

```
105 Возвращает shared_count==1
```

<a id="sym-1759039"></a>

## boost::shared_mutex::state_data::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 108 · function

```
void boost::shared_mutex::state_data::lock_shared()
```

AST · строки 108–111

```
110 Операция — ++shared_count
```

<a id="sym-1759040"></a>

## boost::shared_mutex::state_data::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 114 · function

```
void boost::shared_mutex::state_data::unlock_shared()
```

AST · строки 114–117

```
116 Операция — --shared_count
```

<a id="sym-1759041"></a>

## boost::shared_mutex::state_data::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 119 · function

```
void boost::shared_mutex::state_data::lock_upgrade()
```

AST · строки 119–123

```
121 Операция — ++shared_count
122 Записывает в upgrade значение true
```

<a id="sym-1759042"></a>

## boost::shared_mutex::state_data::can_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 124 · function

```
bool boost::shared_mutex::state_data::can_lock_upgrade() const
```

AST · строки 124–127

```
126 Возвращает ! (exclusive || exclusive_waiting_blocked || upgrade)
```

<a id="sym-1759043"></a>

## boost::shared_mutex::state_data::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 129 · function

```
void boost::shared_mutex::state_data::unlock_upgrade()
```

AST · строки 129–133

```
131 Записывает в upgrade значение false
132 Операция — --shared_count
```

<a id="sym-1759044"></a>

## boost::shared_mutex::release_waiters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 150 · function

```
void boost::shared_mutex::release_waiters()
```

AST · строки 150–154

```
152 Вызывает exclusive_cond.notify_one()
153 Вызывает shared_cond.notify_all()
```

<a id="sym-1759045"></a>

## boost::shared_mutex::shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 160 · function

```
shared_mutex boost::shared_mutex::shared_mutex()
```

AST · строки 160–162

```
161 Пустое тело функции.
```

<a id="sym-1759046"></a>

## boost::shared_mutex::~shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 164 · function

```
boost::shared_mutex::~shared_mutex()
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-1759047"></a>

## boost::shared_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 168 · function

```
void boost::shared_mutex::lock_shared()
```

AST · строки 168–176

```
170 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
171   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
173 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
174 Вызывает shared_cond.wait(lk, boost::bind(&state_data::can_lock_shared, boost::ref(state)))
175 Вызывает state.lock_shared()
```

<a id="sym-1759048"></a>

## boost::shared_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 178 · function

```
bool boost::shared_mutex::try_lock_shared()
```

AST · строки 178–188

```
180 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
182 Если (!state.can_lock_shared())
184   Возвращает false
186 Вызывает state.lock_shared()
187 Возвращает true
```

<a id="sym-1759049"></a>

## boost::shared_mutex::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 191 · function

```
bool boost::shared_mutex::timed_lock_shared(system_time const & timeout)
```

AST · строки 191–203

```
193 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
194   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
196 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
197 Если (!shared_cond.timed_wait(lk, timeout, boost::bind(&state_data::can_lock_shared, boost::ref(state))))
199   Возвращает false
201 Вызывает state.lock_shared()
202 Возвращает true
```

<a id="sym-1759050"></a>

## boost::shared_mutex::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 206 · function

```
bool boost::shared_mutex::timed_lock_shared(TimeDuration const & relative_time)
```

AST · строки 206–218

```
208 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
209   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
211 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
212 Если (!shared_cond.timed_wait(lk, relative_time, boost::bind(&state_data::can_lock_shared, boost::ref(state))))
214   Возвращает false
216 Вызывает state.lock_shared()
217 Возвращает true
```

<a id="sym-1759051"></a>

## boost::shared_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 222 · function

```
bool boost::shared_mutex::try_lock_shared_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 222–225

```
224 Возвращает try_lock_shared_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759052"></a>

## boost::shared_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 227 · function

```
bool boost::shared_mutex::try_lock_shared_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 227–239

```
229 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
230   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
232 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
233 Если (!shared_cond.wait_until(lk, abs_time, boost::bind(&state_data::can_lock_shared, boost::ref(state))))
235   Возвращает false
237 Вызывает state.lock_shared()
238 Возвращает true
```

<a id="sym-1759053"></a>

## boost::shared_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 241 · function

```
void boost::shared_mutex::unlock_shared()
```

AST · строки 241–264

```
243 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
244 Вызывает state.assert_lock_shared()
245 Вызывает state.unlock_shared()
246 Если (state.no_shared())
248   Если (state.upgrade)
252     Записывает в state.upgrade значение false
253     Записывает в state.exclusive значение true
255     Вызывает upgrade_cond.notify_one()
257   Иначе
259     Записывает в state.exclusive_waiting_blocked значение false
262   Вызывает release_waiters()
```

<a id="sym-1759054"></a>

## boost::shared_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 266 · function

```
void boost::shared_mutex::lock()
```

AST · строки 266–275

```
268 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
269   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
271 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
272 Записывает в state.exclusive_waiting_blocked значение true
273 Вызывает exclusive_cond.wait(lk, boost::bind(&state_data::can_lock, boost::ref(state)))
274 Записывает в state.exclusive значение true
```

<a id="sym-1759055"></a>

## boost::shared_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 278 · function

```
bool boost::shared_mutex::timed_lock(system_time const & timeout)
```

AST · строки 278–293

```
280 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
281   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
283 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
284 Записывает в state.exclusive_waiting_blocked значение true
285 Если (!exclusive_cond.timed_wait(lk, timeout, boost::bind(&state_data::can_lock, boost::ref(state))))
287   Записывает в state.exclusive_waiting_blocked значение false
288   Вызывает release_waiters()
289   Возвращает false
291 Записывает в state.exclusive значение true
292 Возвращает true
```

<a id="sym-1759056"></a>

## boost::shared_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 296 · function

```
bool boost::shared_mutex::timed_lock(TimeDuration const & relative_time)
```

AST · строки 296–311

```
298 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
299   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
301 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
302 Записывает в state.exclusive_waiting_blocked значение true
303 Если (!exclusive_cond.timed_wait(lk, relative_time, boost::bind(&state_data::can_lock, boost::ref(state))))
305   Записывает в state.exclusive_waiting_blocked значение false
306   Вызывает release_waiters()
307   Возвращает false
309 Записывает в state.exclusive значение true
310 Возвращает true
```

<a id="sym-1759057"></a>

## boost::shared_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 315 · function

```
bool boost::shared_mutex::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 315–318

```
317 Возвращает try_lock_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759058"></a>

## boost::shared_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 320 · function

```
bool boost::shared_mutex::try_lock_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 320–335

```
322 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
323   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
325 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
326 Записывает в state.exclusive_waiting_blocked значение true
327 Если (!exclusive_cond.wait_until(lk, abs_time, boost::bind(&state_data::can_lock, boost::ref(state))))
329   Записывает в state.exclusive_waiting_blocked значение false
330   Вызывает release_waiters()
331   Возвращает false
333 Записывает в state.exclusive значение true
334 Возвращает true
```

<a id="sym-1759059"></a>

## boost::shared_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 338 · function

```
bool boost::shared_mutex::try_lock()
```

AST · строки 338–347

```
340 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
341 Если (!state.can_lock())
343   Возвращает false
345 Записывает в state.exclusive значение true
346 Возвращает true
```

<a id="sym-1759060"></a>

## boost::shared_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 349 · function

```
void boost::shared_mutex::unlock()
```

AST · строки 349–357

```
351 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
352 Вызывает state.assert_locked()
353 Записывает в state.exclusive значение false
354 Записывает в state.exclusive_waiting_blocked значение false
355 Вызывает state.assert_free()
356 Вызывает release_waiters()
```

<a id="sym-1759061"></a>

## boost::shared_mutex::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 359 · function

```
void boost::shared_mutex::lock_upgrade()
```

AST · строки 359–368

```
361 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
362   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
364 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
365 Вызывает shared_cond.wait(lk, boost::bind(&state_data::can_lock_upgrade, boost::ref(state)))
366 Вызывает state.lock_shared()
367 Записывает в state.upgrade значение true
```

<a id="sym-1759062"></a>

## boost::shared_mutex::timed_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 371 · function

```
bool boost::shared_mutex::timed_lock_upgrade(system_time const & timeout)
```

AST · строки 371–384

```
373 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
374   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
376 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
377 Если (!shared_cond.timed_wait(lk, timeout, boost::bind(&state_data::can_lock_upgrade, boost::ref(state))))
379   Возвращает false
381 Вызывает state.lock_shared()
382 Записывает в state.upgrade значение true
383 Возвращает true
```

<a id="sym-1759063"></a>

## boost::shared_mutex::timed_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 387 · function

```
bool boost::shared_mutex::timed_lock_upgrade(TimeDuration const & relative_time)
```

AST · строки 387–400

```
389 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
390   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
392 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
393 Если (!shared_cond.timed_wait(lk, relative_time, boost::bind(&state_data::can_lock_upgrade, boost::ref(state))))
395   Возвращает false
397 Вызывает state.lock_shared()
398 Записывает в state.upgrade значение true
399 Возвращает true
```

<a id="sym-1759064"></a>

## boost::shared_mutex::try_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 404 · function

```
bool boost::shared_mutex::try_lock_upgrade_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 404–407

```
406 Возвращает try_lock_upgrade_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759065"></a>

## boost::shared_mutex::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 409 · function

```
bool boost::shared_mutex::try_lock_upgrade_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 409–422

```
411 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
412   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
414 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
415 Если (!shared_cond.wait_until(lk, abs_time, boost::bind(&state_data::can_lock_upgrade, boost::ref(state))))
417   Возвращает false
419 Вызывает state.lock_shared()
420 Записывает в state.upgrade значение true
421 Возвращает true
```

<a id="sym-1759066"></a>

## boost::shared_mutex::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 424 · function

```
bool boost::shared_mutex::try_lock_upgrade()
```

AST · строки 424–435

```
426 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
427 Если (!state.can_lock_upgrade())
429   Возвращает false
431 Вызывает state.lock_shared()
432 Записывает в state.upgrade значение true
433 Вызывает state.assert_lock_upgraded()
434 Возвращает true
```

<a id="sym-1759067"></a>

## boost::shared_mutex::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 437 · function

```
void boost::shared_mutex::unlock_upgrade()
```

AST · строки 437–449

```
439 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
441 Вызывает state.unlock_upgrade()
442 Если (state.no_shared())
444   Записывает в state.exclusive_waiting_blocked значение false
445   Вызывает release_waiters()
446 Иначе
447   Вызывает shared_cond.notify_all()
```

<a id="sym-1759068"></a>

## boost::shared_mutex::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 452 · function

```
void boost::shared_mutex::unlock_upgrade_and_lock()
```

AST · строки 452–464

```
454 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
455   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
457 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
458 Вызывает state.assert_lock_upgraded()
459 Вызывает state.unlock_shared()
460 Вызывает upgrade_cond.wait(lk, boost::bind(&state_data::no_shared, boost::ref(state)))
461 Записывает в state.upgrade значение false
462 Записывает в state.exclusive значение true
463 Вызывает state.assert_locked()
```

<a id="sym-1759069"></a>

## boost::shared_mutex::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 466 · function

```
void boost::shared_mutex::unlock_and_lock_upgrade()
```

AST · строки 466–476

```
468 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
469 Вызывает state.assert_locked()
470 Записывает в state.exclusive значение false
471 Записывает в state.upgrade значение true
472 Вызывает state.lock_shared()
473 Записывает в state.exclusive_waiting_blocked значение false
474 Вызывает state.assert_lock_upgraded()
475 Вызывает release_waiters()
```

<a id="sym-1759070"></a>

## boost::shared_mutex::try_unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 478 · function

```
bool boost::shared_mutex::try_unlock_upgrade_and_lock()
```

AST · строки 478–494

```
480 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
481 Вызывает state.assert_lock_upgraded()
482 Если ( !state.exclusive && !state.exclusive_waiting_blocked && state.upgrade && state.shared_count==1)
487   Записывает в state.shared_count значение 0
488   Записывает в state.exclusive значение true
489   Записывает в state.upgrade значение false
490   Вызывает state.assert_locked()
491   Возвращает true
493 Возвращает false
```

<a id="sym-1759071"></a>

## boost::shared_mutex::try_unlock_upgrade_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 498 · function

```
bool boost::shared_mutex::try_unlock_upgrade_and_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 498–503

```
501 Возвращает try_unlock_upgrade_and_lock_until( chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759072"></a>

## boost::shared_mutex::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 506 · function

```
bool boost::shared_mutex::try_unlock_upgrade_and_lock_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 506–523

```
509 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
510   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
512 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
513 Вызывает state.assert_lock_upgraded()
514 Если (!shared_cond.wait_until(lk, abs_time, boost::bind(&state_data::one_shared, boost::ref(state))))
516   Возвращает false
518 Записывает в state.upgrade значение false
519 Записывает в state.exclusive значение true
520 Записывает в state.exclusive_waiting_blocked значение false
521 Записывает в state.shared_count значение 0
522 Возвращает true
```

<a id="sym-1759073"></a>

## boost::shared_mutex::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 527 · function

```
void boost::shared_mutex::unlock_and_lock_shared()
```

AST · строки 527–535

```
529 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
530 Вызывает state.assert_locked()
531 Записывает в state.exclusive значение false
532 Вызывает state.lock_shared()
533 Записывает в state.exclusive_waiting_blocked значение false
534 Вызывает release_waiters()
```

<a id="sym-1759074"></a>

## boost::shared_mutex::try_unlock_shared_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 538 · function

```
bool boost::shared_mutex::try_unlock_shared_and_lock()
```

AST · строки 538–552

```
540 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
541 Вызывает state.assert_lock_shared()
542 Если ( !state.exclusive && !state.exclusive_waiting_blocked && !state.upgrade && state.shared_count==1)
547   Записывает в state.shared_count значение 0
548   Записывает в state.exclusive значение true
549   Возвращает true
551 Возвращает false
```

<a id="sym-1759075"></a>

## boost::shared_mutex::try_unlock_shared_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 556 · function

```
bool boost::shared_mutex::try_unlock_shared_and_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 556–561

```
559 Возвращает try_unlock_shared_and_lock_until( chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759076"></a>

## boost::shared_mutex::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 564 · function

```
bool boost::shared_mutex::try_unlock_shared_and_lock_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 564–581

```
567 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
568   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
570 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
571 Вызывает state.assert_lock_shared()
572 Если (!shared_cond.wait_until(lk, abs_time, boost::bind(&state_data::one_shared, boost::ref(state))))
574   Возвращает false
576 Записывает в state.upgrade значение false
577 Записывает в state.exclusive значение true
578 Записывает в state.exclusive_waiting_blocked значение false
579 Записывает в state.shared_count значение 0
580 Возвращает true
```

<a id="sym-1759077"></a>

## boost::shared_mutex::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 586 · function

```
void boost::shared_mutex::unlock_upgrade_and_lock_shared()
```

AST · строки 586–593

```
588 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
589 Вызывает state.assert_lock_upgraded()
590 Записывает в state.upgrade значение false
591 Записывает в state.exclusive_waiting_blocked значение false
592 Вызывает release_waiters()
```

<a id="sym-1759078"></a>

## boost::shared_mutex::try_unlock_shared_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 596 · function

```
bool boost::shared_mutex::try_unlock_shared_and_lock_upgrade()
```

AST · строки 596–606

```
598 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
599 Вызывает state.assert_lock_shared()
600 Если (state.can_lock_upgrade())
602   Записывает в state.upgrade значение true
603   Возвращает true
605 Возвращает false
```

<a id="sym-1759079"></a>

## boost::shared_mutex::try_unlock_shared_and_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 610 · function

```
bool boost::shared_mutex::try_unlock_shared_and_lock_upgrade_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 610–615

```
613 Возвращает try_unlock_shared_and_lock_upgrade_until( chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759080"></a>

## boost::shared_mutex::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/shared_mutex.hpp, строка 618 · function

```
bool boost::shared_mutex::try_unlock_shared_and_lock_upgrade_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 618–632

```
621 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
622   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
624 Объявляет — boost::unique_lock<boost::mutex> lk(state_change);
625 Вызывает state.assert_lock_shared()
626 Если (!exclusive_cond.wait_until(lk, abs_time, boost::bind(&state_data::can_lock_upgrade, boost::ref(state))))
628   Возвращает false
630 Записывает в state.upgrade значение true
631 Возвращает true
```

<a id="sym-1759081"></a>

## boost::thread_attributes::thread_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 44 · function

```
boost::thread_attributes::thread_attributes()
```

Границы Ctags · строки 44–47

```
45 Объявляет — int res = pthread_attr_init(&val_);
46 Вызывает BOOST_VERIFY(!res && "pthread_attr_init failed")
```

<a id="sym-1759082"></a>

## boost::thread_attributes::~thread_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 48 · function

```
boost::thread_attributes::~thread_attributes()
```

AST · строки 48–51

```
49 Объявляет — int res = pthread_attr_destroy(&val_);
50 Вызывает BOOST_VERIFY(!res && "pthread_attr_destroy failed")
```

<a id="sym-1759083"></a>

## boost::thread_attributes::set_stack_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 53 · function

```
void boost::thread_attributes::set_stack_size(std::size_t size)
```

AST · строки 53–66

```
54 Если (size==0)
54   Завершает вызов без значения
55 Ветка препроцессора — #ifdef BOOST_THREAD_USES_GETPAGESIZE
56   Объявляет — std::size_t page_size = getpagesize();
57   Ветка препроцессора — #else
58     Объявляет — std::size_t page_size = ::sysconf( _SC_PAGESIZE);
60 Ветка препроцессора — #ifdef PTHREAD_STACK_MIN
61   Если (size<static_cast<std::size_t>(PTHREAD_STACK_MIN))
61     Записывает в size значение PTHREAD_STACK_MIN
63 Записывает в size значение ((size+page_size-1)/page_size)*page_size
64 Объявляет — int res = pthread_attr_setstacksize(&val_, size);
65 Вызывает BOOST_VERIFY(!res && "pthread_attr_setstacksize failed")
```

<a id="sym-1759084"></a>

## boost::thread_attributes::get_stack_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 68 · function

```
std::size_t boost::thread_attributes::get_stack_size() const
```

AST · строки 68–73

```
69 Объявляет — std::size_t size;
70 Объявляет — int res = pthread_attr_getstacksize(&val_, &size);
71 Вызывает BOOST_VERIFY(!res && "pthread_attr_getstacksize failed")
72 Возвращает size
```

<a id="sym-1759085"></a>

## boost::thread_attributes::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 77 · function

```
native_handle_type * boost::thread_attributes::native_handle()
```

Применяет унарный оператор & к val_ и возвращает результат.

Границы Ctags · строки 77–79

```
78 Возвращает &val_
```

<a id="sym-1759086"></a>

## boost::thread_attributes::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 80 · function

```
const native_handle_type * boost::thread_attributes::native_handle() const
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 80–82

```
81 Возвращает &val_
```

<a id="sym-1759087"></a>

## boost::detail::tss_data_node::tss_data_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 104 · function

```
boost::detail::tss_data_node::tss_data_node(cleanup_caller_t caller_,cleanup_func_t func_,void * value_)
```

AST · строки 104–106

```
104 Инициализирует — : caller(caller_),func(func_),value(value_)
106 Пустое тело функции.
```

<a id="sym-1759088"></a>

## boost::detail::thread_data_base::thread_data_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 148 · function

```
boost::detail::thread_data_base::thread_data_base()
```

AST · строки 148–164

```
148 Инициализирует — : thread_handle(0), done(false),join_started(false),joined(false), thread_exit_callbacks(0), //#if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS cond_mutex(0), current_cond(0), //#endif notify() //#ifndef BOOST_NO_EXCEPTIONS , async_states_() //#endif //#if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS , interrupt_enabled(true) , interrupt_requested(false)
164 Пустое тело функции.
```

<a id="sym-1759089"></a>

## boost::detail::thread_data_base::~thread_data_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 165 · prototype

```
boost::detail::thread_data_base::~thread_data_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759090"></a>

## boost::detail::thread_data_base::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 169 · prototype

```
void boost::detail::thread_data_base::run()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1759091"></a>

## boost::detail::thread_data_base::notify_all_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 170 · function

```
void boost::detail::thread_data_base::notify_all_at_thread_exit(condition_variable * cv,mutex * m)
```

AST · строки 170–173

```
172 Вызывает notify.push_back(std::pair<condition_variable*, mutex*>(cv, m))
```

<a id="sym-1759092"></a>

## boost::detail::thread_data_base::make_ready_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 176 · function

```
void boost::detail::thread_data_base::make_ready_at_thread_exit(shared_ptr<shared_state_base> as)
```

Передаёт управление async_states_.push_back с аргументами as. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает async_states_.push_back(as)
```

<a id="sym-1759093"></a>

## boost::detail::get_current_thread_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 183 · prototype

```
BOOST_THREAD_DECL thread_data_base * boost::detail::get_current_thread_data()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759094"></a>

## boost::detail::interruption_checker::check_for_interruption

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 193 · function

```
void boost::detail::interruption_checker::check_for_interruption()
```

AST · строки 193–202

```
195 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
196   Если (thread_info->interrupt_requested)
198     Записывает в thread_info->interrupt_requested значение false
199     Выбрасывает исключение — throw thread_interrupted();
```

<a id="sym-1759095"></a>

## boost::detail::interruption_checker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 204 · prototype

```
void boost::detail::interruption_checker::operator =(interruption_checker &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759096"></a>

## boost::detail::interruption_checker::interruption_checker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 206 · function

```
boost::detail::interruption_checker::interruption_checker(pthread_mutex_t * cond_mutex,pthread_cond_t * cond)
```

AST · строки 206–222

```
206 Инициализирует — : thread_info(detail::get_current_thread_data()),m(cond_mutex), set(thread_info && thread_info->interrupt_enabled), done(false)
210 Если (set)
212   Объявляет — lock_guard<mutex> guard(thread_info->data_mutex);
213   Вызывает check_for_interruption()
214   Записывает в thread_info->cond_mutex значение cond_mutex
215   Записывает в thread_info->current_cond значение cond
216   Вызывает BOOST_VERIFY(!posix::pthread_mutex_lock(m))
218 Иначе
220   Вызывает BOOST_VERIFY(!posix::pthread_mutex_lock(m))
```

<a id="sym-1759097"></a>

## boost::detail::interruption_checker::unlock_if_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 223 · function

```
void boost::detail::interruption_checker::unlock_if_locked()
```

AST · строки 223–239

```
225 Если ( ! done)
226   Если (set)
228     Вызывает BOOST_VERIFY(!posix::pthread_mutex_unlock(m))
229     Объявляет — lock_guard<mutex> guard(thread_info->data_mutex);
230     Записывает в thread_info->cond_mutex значение NULL
231     Записывает в thread_info->current_cond значение NULL
233   Иначе
235     Вызывает BOOST_VERIFY(!posix::pthread_mutex_unlock(m))
237   Записывает в done значение true
```

<a id="sym-1759098"></a>

## boost::detail::interruption_checker::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 241 · function

```
~interruption_checker () boost::detail::interruption_checker::BOOST_NOEXCEPT_IF(false)
```

Передаёт управление unlock_if_locked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает unlock_if_locked()
```

<a id="sym-1759099"></a>

## boost::this_thread::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 251 · prototype

```
void BOOST_THREAD_DECL boost::this_thread::yield()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759100"></a>

## boost::this_thread::hidden::always_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 255 · function

```
bool boost::this_thread::hidden::always_false()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 255–258

```
257 Возвращает false
```

<a id="sym-1759101"></a>

## boost::this_thread::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 266 · function

```
void boost::this_thread::sleep(system_time const & abs_time)
```

AST · строки 266–272

```
268 Объявляет — mutex mx;
269 Объявляет — unique_lock<mutex> lock(mx);
270 Объявляет — condition_variable cond;
271 Вызывает cond.timed_wait(lock, abs_time, hidden::always_false)
```

<a id="sym-1759102"></a>

## boost::this_thread::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 275 · function

```
void boost::this_thread::sleep(TimeDuration const & rel_time)
```

AST · строки 275–281

```
277 Объявляет — mutex mx;
278 Объявляет — unique_lock<mutex> lock(mx);
279 Объявляет — condition_variable cond;
280 Вызывает cond.timed_wait(lock, rel_time, hidden::always_false)
```

<a id="sym-1759103"></a>

## boost::this_thread::sleep_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 286 · function

```
void boost::this_thread::sleep_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 286–292

```
288 Объявляет — mutex mut;
289 Объявляет — unique_lock<mutex> lk(mut);
290 Объявляет — condition_variable cv;
291 Вызывает cv.wait_until(lk, t, hidden::always_false)
```

<a id="sym-1759104"></a>

## boost::this_thread::sleep_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 295 · function

```
void boost::this_thread::sleep_for(const chrono::duration<Rep,Period> & d)
```

AST · строки 295–301

```
297 Объявляет — mutex mut;
298 Объявляет — unique_lock<mutex> lk(mut);
299 Объявляет — condition_variable cv;
300 Вызывает cv.wait_for(lk, d, hidden::always_false)
```

<a id="sym-1759105"></a>

## boost::this_thread::no_interruption_point::hidden::sleep_for_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 312 · prototype

```
void BOOST_THREAD_DECL boost::this_thread::no_interruption_point::hidden::sleep_for_internal(const detail::platform_duration & ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759106"></a>

## boost::this_thread::no_interruption_point::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 320 · function

```
void boost::this_thread::no_interruption_point::sleep(system_time const & abs_time)
```

AST · строки 320–330

```
322 Объявляет — const detail::real_platform_timepoint ts(abs_time);
323 Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
324 Цикл с условием — while (d > detail::platform_duration::zero())
326   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
327   Вызывает hidden::sleep_for_internal(d)
328   Записывает в d значение ts - detail::real_platform_clock::now()
```

<a id="sym-1759107"></a>

## boost::this_thread::no_interruption_point::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 333 · function

```
void boost::this_thread::no_interruption_point::sleep(TimeDuration const & rel_time)
```

AST · строки 333–336

```
335 Вызывает hidden::sleep_for_internal(detail::platform_duration(rel_time))
```

<a id="sym-1759108"></a>

## boost::this_thread::no_interruption_point::sleep_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 341 · function

```
void boost::this_thread::no_interruption_point::sleep_for(const chrono::duration<Rep,Period> & d)
```

AST · строки 341–344

```
343 Вызывает hidden::sleep_for_internal(detail::platform_duration(d))
```

<a id="sym-1759109"></a>

## boost::this_thread::no_interruption_point::sleep_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 347 · function

```
void boost::this_thread::no_interruption_point::sleep_until(const chrono::time_point<chrono::steady_clock,Duration> & t)
```

AST · строки 347–350

```
349 Вызывает sleep_for(t - chrono::steady_clock::now())
```

<a id="sym-1759110"></a>

## boost::this_thread::no_interruption_point::sleep_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_data.hpp, строка 353 · function

```
void boost::this_thread::no_interruption_point::sleep_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 353–363

```
355 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
356 Объявляет — common_duration d(t - Clock::now());
357 Цикл с условием — while (d > common_duration::zero())
359   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
360   Вызывает hidden::sleep_for_internal(detail::platform_duration(d))
361   Записывает в d значение t - Clock::now()
```

<a id="sym-1759111"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 15 · function

```
T * boost::detail::heap_new()
```

AST · строки 15–18

```
17 Возвращает new T()
```

<a id="sym-1759112"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 21 · function

```
T * boost::detail::heap_new(Args &&...args)
```

AST · строки 21–24

```
23 Возвращает new T(static_cast<Args&&>(args)...)
```

<a id="sym-1759113"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 27 · function

```
T * boost::detail::heap_new(A1 && a1)
```

AST · строки 27–30

```
29 Возвращает new T(static_cast<A1&&>(a1))
```

<a id="sym-1759114"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 32 · function

```
T * boost::detail::heap_new(A1 && a1,A2 && a2)
```

AST · строки 32–35

```
34 Возвращает new T(static_cast<A1&&>(a1),static_cast<A2&&>(a2))
```

<a id="sym-1759115"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 37 · function

```
T * boost::detail::heap_new(A1 && a1,A2 && a2,A3 && a3)
```

AST · строки 37–41

```
39 Возвращает new T(static_cast<A1&&>(a1),static_cast<A2&&>(a2), static_cast<A3&&>(a3))
```

<a id="sym-1759116"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 43 · function

```
T * boost::detail::heap_new(A1 && a1,A2 && a2,A3 && a3,A4 && a4)
```

AST · строки 43–47

```
45 Возвращает new T(static_cast<A1&&>(a1),static_cast<A2&&>(a2), static_cast<A3&&>(a3),static_cast<A4&&>(a4))
```

<a id="sym-1759117"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 50 · function

```
T * boost::detail::heap_new_impl(A1 a1)
```

AST · строки 50–53

```
52 Возвращает new T(a1)
```

<a id="sym-1759118"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 55 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2)
```

AST · строки 55–58

```
57 Возвращает new T(a1,a2)
```

<a id="sym-1759119"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 60 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3)
```

AST · строки 60–63

```
62 Возвращает new T(a1,a2,a3)
```

<a id="sym-1759120"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 65 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 65–68

```
67 Возвращает new T(a1,a2,a3,a4)
```

<a id="sym-1759121"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 70 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 70–73

```
72 Возвращает new T(a1,a2,a3,a4,a5)
```

<a id="sym-1759122"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 75 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 75–78

```
77 Возвращает new T(a1,a2,a3,a4,a5,a6)
```

<a id="sym-1759123"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 80 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 80–83

```
82 Возвращает new T(a1,a2,a3,a4,a5,a6,a7)
```

<a id="sym-1759124"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 85 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 85–88

```
87 Возвращает new T(a1,a2,a3,a4,a5,a6,a7,a8)
```

<a id="sym-1759125"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 90 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 90–93

```
92 Возвращает new T(a1,a2,a3,a4,a5,a6,a7,a8,a9)
```

<a id="sym-1759126"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 96 · function

```
T * boost::detail::heap_new(A1 const & a1)
```

AST · строки 96–99

```
98 Возвращает heap_new_impl<T,A1 const&>(a1)
```

<a id="sym-1759127"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 101 · function

```
T * boost::detail::heap_new(A1 & a1)
```

AST · строки 101–104

```
103 Возвращает heap_new_impl<T,A1&>(a1)
```

<a id="sym-1759128"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 107 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2)
```

AST · строки 107–110

```
109 Возвращает heap_new_impl<T,A1 const&,A2 const&>(a1,a2)
```

<a id="sym-1759129"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 112 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2)
```

AST · строки 112–115

```
114 Возвращает heap_new_impl<T,A1&,A2 const&>(a1,a2)
```

<a id="sym-1759130"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 117 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2)
```

AST · строки 117–120

```
119 Возвращает heap_new_impl<T,A1 const&,A2&>(a1,a2)
```

<a id="sym-1759131"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 122 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2)
```

AST · строки 122–125

```
124 Возвращает heap_new_impl<T,A1&,A2&>(a1,a2)
```

<a id="sym-1759132"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 128 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 128–131

```
130 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3 const&>(a1,a2,a3)
```

<a id="sym-1759133"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 133 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 const & a3)
```

AST · строки 133–136

```
135 Возвращает heap_new_impl<T,A1&,A2 const&,A3 const&>(a1,a2,a3)
```

<a id="sym-1759134"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 138 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 const & a3)
```

AST · строки 138–141

```
140 Возвращает heap_new_impl<T,A1 const&,A2&,A3 const&>(a1,a2,a3)
```

<a id="sym-1759135"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 143 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 const & a3)
```

AST · строки 143–146

```
145 Возвращает heap_new_impl<T,A1&,A2&,A3 const&>(a1,a2,a3)
```

<a id="sym-1759136"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 149 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 & a3)
```

AST · строки 149–152

```
151 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3&>(a1,a2,a3)
```

<a id="sym-1759137"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 154 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 & a3)
```

AST · строки 154–157

```
156 Возвращает heap_new_impl<T,A1&,A2 const&,A3&>(a1,a2,a3)
```

<a id="sym-1759138"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 159 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 & a3)
```

AST · строки 159–162

```
161 Возвращает heap_new_impl<T,A1 const&,A2&,A3&>(a1,a2,a3)
```

<a id="sym-1759139"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 164 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 & a3)
```

AST · строки 164–167

```
166 Возвращает heap_new_impl<T,A1&,A2&,A3&>(a1,a2,a3)
```

<a id="sym-1759140"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 170 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 170–173

```
172 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3 const&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759141"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 175 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 175–178

```
177 Возвращает heap_new_impl<T,A1&,A2 const&,A3 const&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759142"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 180 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 const & a3,A4 const & a4)
```

AST · строки 180–183

```
182 Возвращает heap_new_impl<T,A1 const&,A2&,A3 const&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759143"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 185 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 const & a3,A4 const & a4)
```

AST · строки 185–188

```
187 Возвращает heap_new_impl<T,A1&,A2&,A3 const&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759144"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 191 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 & a3,A4 const & a4)
```

AST · строки 191–194

```
193 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759145"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 196 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 & a3,A4 const & a4)
```

AST · строки 196–199

```
198 Возвращает heap_new_impl<T,A1&,A2 const&,A3&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759146"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 201 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 & a3,A4 const & a4)
```

AST · строки 201–204

```
203 Возвращает heap_new_impl<T,A1 const&,A2&,A3&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759147"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 206 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 & a3,A4 const & a4)
```

AST · строки 206–209

```
208 Возвращает heap_new_impl<T,A1&,A2&,A3&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759148"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 211 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 const & a3,A4 & a4)
```

AST · строки 211–214

```
213 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3 const&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759149"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 216 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 const & a3,A4 & a4)
```

AST · строки 216–219

```
218 Возвращает heap_new_impl<T,A1&,A2 const&,A3 const&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759150"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 221 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 const & a3,A4 & a4)
```

AST · строки 221–224

```
223 Возвращает heap_new_impl<T,A1 const&,A2&,A3 const&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759151"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 226 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 const & a3,A4 & a4)
```

AST · строки 226–229

```
228 Возвращает heap_new_impl<T,A1&,A2&,A3 const&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759152"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 232 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 & a3,A4 & a4)
```

AST · строки 232–235

```
234 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759153"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 237 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 & a3,A4 & a4)
```

AST · строки 237–240

```
239 Возвращает heap_new_impl<T,A1&,A2 const&,A3&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759154"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 242 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 242–245

```
244 Возвращает heap_new_impl<T,A1 const&,A2&,A3&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759155"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 247 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 247–250

```
249 Возвращает heap_new_impl<T,A1&,A2&,A3&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759156"></a>

## boost::detail::heap_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 254 · function

```
void boost::detail::heap_delete(T * data)
```

AST · строки 254–257

```
256 Операция — delete data
```

<a id="sym-1759157"></a>

## boost::detail::do_heap_delete::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/pthread/thread_heap_alloc.hpp, строка 262 · function

```
void boost::detail::do_heap_delete::operator ()(T * data) const
```

Передаёт управление detail::heap_delete с аргументами data. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает detail::heap_delete(data)
```

<a id="sym-1759158"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/recursive_mutex.hpp, строка 32 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759159"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/recursive_mutex.hpp, строка 37 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759160"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/recursive_mutex.hpp, строка 42 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759161"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/recursive_mutex.hpp, строка 47 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759162"></a>

## boost::sync::is_recursive_mutex_sur_parolle::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/recursive_mutex.hpp, строка 54 · prototype

```
boost::sync::is_recursive_mutex_sur_parolle::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759163"></a>

## boost::sync::is_recursive_mutex_sur_parolle::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/recursive_mutex.hpp, строка 59 · prototype

```
boost::sync::is_recursive_mutex_sur_parolle::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759164"></a>

## boost::reverse_lock::reverse_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/reverse_lock.hpp, строка 24 · function

```
reverse_lock boost::reverse_lock::reverse_lock(Lock & m_)
```

AST · строки 24–32

```
25 Инициализирует — : m(m_), mtx(0)
27 Если (m.owns_lock())
29   Вызывает m.unlock()
31 Записывает в mtx значение m.release()
```

<a id="sym-1759165"></a>

## boost::reverse_lock::~reverse_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/reverse_lock.hpp, строка 33 · function

```
boost::reverse_lock::~reverse_lock()
```

AST · строки 33–39

```
35 Если (mtx)
36   Вызывает mtx->lock()
37   Записывает в m значение BOOST_THREAD_MAKE_RV_REF(Lock(*mtx, adopt_lock))
```

<a id="sym-1759166"></a>

## boost::is_mutex_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/reverse_lock.hpp, строка 51 · prototype

```
boost::is_mutex_type::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759167"></a>

## boost::strict_scoped_thread::strict_scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 52 · function

```
strict_scoped_thread boost::strict_scoped_thread::strict_scoped_thread(BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (Args)...args)
```

AST · строки 52–53

```
52 Инициализирует — : t_(boost::forward<F>(f), boost::forward<Args>(args)...)
53 Пустое тело функции.
```

<a id="sym-1759168"></a>

## boost::strict_scoped_thread::strict_scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 77 · function

```
boost::strict_scoped_thread::strict_scoped_thread(BOOST_THREAD_RV_REF (Thread)t)
```

AST · строки 77–80

```
77 Инициализирует — : t_(boost::move(t))
79 Пустое тело функции.
```

<a id="sym-1759169"></a>

## boost::strict_scoped_thread::~strict_scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 87 · function

```
boost::strict_scoped_thread::~strict_scoped_thread()
```

AST · строки 87–96

```
89 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
91   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
93 Объявляет — CallableThread on_destructor;
95 Вызывает on_destructor(t_)
```

<a id="sym-1759170"></a>

## boost::scoped_thread::scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 136 · function

```
scoped_thread boost::scoped_thread::scoped_thread()
```

Границы Ctags · строки 136–139

```
138 Пустое тело функции.
```

<a id="sym-1759171"></a>

## boost::scoped_thread::scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 147 · function

```
boost::scoped_thread::scoped_thread(BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (Args)...args)
```

AST · строки 147–148

```
147 Инициализирует — : t_(boost::forward<F>(f), boost::forward<Args>(args)...)
148 Пустое тело функции.
```

<a id="sym-1759172"></a>

## boost::scoped_thread::scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 151 · function

```
boost::scoped_thread::scoped_thread(BOOST_THREAD_FWD_REF (F)f,typename disable_if<is_same<typename decay<F>::type,Thread>,void * >::type=0)
```

AST · строки 151–153

```
152 Инициализирует — : t_(boost::forward<F>(f))
153 Пустое тело функции.
```

<a id="sym-1759173"></a>

## boost::scoped_thread::scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 155 · function

```
boost::scoped_thread::scoped_thread(BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (A1)a1)
```

Границы Ctags · строки 155–156

```
156 Пустое тело функции.
```

<a id="sym-1759174"></a>

## boost::scoped_thread::scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 158 · function

```
boost::scoped_thread::scoped_thread(BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (A1)a1,BOOST_THREAD_FWD_REF (A2)a2)
```

Границы Ctags · строки 158–159

```
159 Пустое тело функции.
```

<a id="sym-1759175"></a>

## boost::scoped_thread::scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 161 · function

```
boost::scoped_thread::scoped_thread(BOOST_THREAD_FWD_REF (F)f,BOOST_THREAD_FWD_REF (A1)a1,BOOST_THREAD_FWD_REF (A2)a2,BOOST_THREAD_FWD_REF (A3)a3)
```

Границы Ctags · строки 161–162

```
162 Пустое тело функции.
```

<a id="sym-1759176"></a>

## boost::scoped_thread::scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 172 · function

```
boost::scoped_thread::scoped_thread(BOOST_THREAD_RV_REF (Thread)t)
```

AST · строки 172–175

```
172 Инициализирует — : t_(boost::move(t))
174 Пустое тело функции.
```

<a id="sym-1759177"></a>

## boost::scoped_thread::scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 185 · function

```
boost::scoped_thread::scoped_thread(BOOST_RV_REF (scoped_thread)x)
```

Границы Ctags · строки 185–187

```
187 Пустое тело функции.
```

<a id="sym-1759178"></a>

## boost::scoped_thread::~scoped_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 194 · function

```
boost::scoped_thread::~scoped_thread()
```

AST · строки 194–203

```
196 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
198   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
200 Объявляет — CallableThread on_destructor;
202 Вызывает on_destructor(t_)
```

<a id="sym-1759179"></a>

## boost::scoped_thread::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 208 · function

```
scoped_thread & boost::scoped_thread::operator =(BOOST_RV_REF (scoped_thread)x)
```

Границы Ctags · строки 208–215

```
210 Объявляет — CallableThread on_destructor;
212 Вызывает on_destructor(t_)
213 Записывает в t_ значение boost::move(BOOST_THREAD_RV(x).t_)
214 Возвращает *this
```

<a id="sym-1759180"></a>

## boost::scoped_thread::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 220 · function

```
void boost::scoped_thread::swap(scoped_thread & x)
```

Передаёт управление t_.swap с аргументами x.t_. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает t_.swap(x.t_)
```

<a id="sym-1759181"></a>

## boost::scoped_thread::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 226 · function

```
id boost::scoped_thread::get_id() const
```

Возвращает результат t_.get_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает t_.get_id()
```

<a id="sym-1759182"></a>

## boost::scoped_thread::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 231 · function

```
void boost::scoped_thread::detach()
```

Передаёт управление t_.detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает t_.detach()
```

<a id="sym-1759183"></a>

## boost::scoped_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 236 · function

```
void boost::scoped_thread::join()
```

Передаёт управление t_.join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает t_.join()
```

<a id="sym-1759184"></a>

## boost::scoped_thread::try_join_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 243 · function

```
bool boost::scoped_thread::try_join_for(const chrono::duration<Rep,Period> & rel_time)
```

Возвращает результат t_.try_join_for с аргументами rel_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает t_.try_join_for(rel_time)
```

<a id="sym-1759185"></a>

## boost::scoped_thread::try_join_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 249 · function

```
bool boost::scoped_thread::try_join_until(const chrono::time_point<Clock,Duration> & abs_time)
```

Возвращает результат t_.try_join_until с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает t_.try_join_until(abs_time)
```

<a id="sym-1759186"></a>

## boost::scoped_thread::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 255 · function

```
native_handle_type boost::scoped_thread::native_handle()
```

Возвращает результат t_.native_handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает t_.native_handle()
```

<a id="sym-1759187"></a>

## boost::scoped_thread::joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 260 · function

```
bool boost::scoped_thread::joinable() const
```

Возвращает результат t_.joinable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает t_.joinable()
```

<a id="sym-1759188"></a>

## boost::scoped_thread::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 266 · function

```
void boost::scoped_thread::interrupt()
```

Передаёт управление t_.interrupt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает t_.interrupt()
```

<a id="sym-1759189"></a>

## boost::scoped_thread::interruption_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 271 · function

```
bool boost::scoped_thread::interruption_requested() const
```

Возвращает результат t_.interruption_requested без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает t_.interruption_requested()
```

<a id="sym-1759190"></a>

## boost::scoped_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 277 · function

```
unsigned boost::scoped_thread::hardware_concurrency()
```

Возвращает результат Thread::hardware_concurrency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает Thread::hardware_concurrency()
```

<a id="sym-1759191"></a>

## boost::scoped_thread::physical_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 283 · function

```
unsigned boost::scoped_thread::physical_concurrency()
```

Возвращает результат Thread::physical_concurrency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает Thread::physical_concurrency()
```

<a id="sym-1759192"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/scoped_thread.hpp, строка 294 · function

```
void boost::swap(scoped_thread<Destroyer,Thread> & lhs,scoped_thread<Destroyer,Thread> & rhs)
```

Возвращает результат lhs.swap с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает lhs.swap(rhs)
```

<a id="sym-1759193"></a>

## boost::shared_lock_guard::shared_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/shared_lock_guard.hpp, строка 25 · function

```
shared_lock_guard boost::shared_lock_guard::shared_lock_guard(SharedMutex & m_)
```

AST · строки 25–29

```
25 Инициализирует — : m(m_)
28 Вызывает m.lock_shared()
```

<a id="sym-1759194"></a>

## boost::shared_lock_guard::shared_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/shared_lock_guard.hpp, строка 30 · function

```
boost::shared_lock_guard::shared_lock_guard(SharedMutex & m_,adopt_lock_t)
```

AST · строки 30–32

```
30 Инициализирует — : m(m_)
32 Пустое тело функции.
```

<a id="sym-1759195"></a>

## boost::shared_lock_guard::~shared_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/shared_lock_guard.hpp, строка 33 · function

```
boost::shared_lock_guard::~shared_lock_guard()
```

Передаёт управление m.unlock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает m.unlock_shared()
```

<a id="sym-1759196"></a>

## boost::is_mutex_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/shared_lock_guard.hpp, строка 44 · prototype

```
boost::is_mutex_type::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759197"></a>

## boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/shared_mutex.hpp, строка 45 · prototype

```
boost::sync::is_basic_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759198"></a>

## boost::sync::is_lockable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/shared_mutex.hpp, строка 50 · prototype

```
boost::sync::is_lockable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759199"></a>

## boost::strict_lock::strict_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 47 · function

```
strict_lock boost::strict_lock::strict_lock(mutex_type & mtx)
```

AST · строки 47–51

```
47 Инициализирует — : mtx_(mtx)
50 Вызывает mtx.lock()
```

<a id="sym-1759200"></a>

## boost::strict_lock::strict_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 55 · function

```
boost::strict_lock::strict_lock(std::initializer_list<thread_detail::lockable_wrapper<Lockable>> l_)
```

AST · строки 55–59

```
55 Инициализирует — : mtx_(*(const_cast<thread_detail::lockable_wrapper<Lockable>*>(l_.begin())->m))
58 Вызывает mtx_.lock()
```

<a id="sym-1759201"></a>

## boost::strict_lock::~strict_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 69 · function

```
boost::strict_lock::~strict_lock()
```

Передаёт управление mtx_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает mtx_.unlock()
```

<a id="sym-1759202"></a>

## boost::strict_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 80 · function

```
mutex_type * boost::strict_lock::mutex() const
```

Применяет унарный оператор & к mtx_ и возвращает результат.

Границы Ctags · строки 80–83

```
82 Возвращает &mtx_
```

<a id="sym-1759203"></a>

## boost::strict_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 88 · function

```
bool boost::strict_lock::owns_lock() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–91

```
90 Возвращает true
```

<a id="sym-1759204"></a>

## boost::strict_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 96 · function

```
bool boost::strict_lock::owns_lock(const mutex_type * l) const
```

AST · строки 96–99

```
98 Возвращает l == mutex()
```

<a id="sym-1759205"></a>

## boost::nested_strict_lock::nested_strict_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 147 · function

```
nested_strict_lock boost::nested_strict_lock::nested_strict_lock(Lock & lk)
```

AST · строки 147–156

```
147 Инициализирует — : lk_(lk)
151 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk.mutex() != 0, lock_error() )
154 Если (!lk.owns_lock())
154   Вызывает lk.lock()
155 Записывает в tmp_lk_ значение move(lk)
```

<a id="sym-1759206"></a>

## boost::nested_strict_lock::nested_strict_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 159 · function

```
boost::nested_strict_lock::nested_strict_lock(std::initializer_list<thread_detail::lockable_wrapper<Lock>> l_)
```

AST · строки 159–168

```
159 Инициализирует — : lk_(*(const_cast<thread_detail::lockable_wrapper<Lock>*>(l_.begin())->m))
163 Вызывает BOOST_THREAD_ASSERT_PRECONDITION( lk_.mutex() != 0, lock_error() )
166 Если (!lk_.owns_lock())
166   Вызывает lk_.lock()
167 Записывает в tmp_lk_ значение move(lk_)
```

<a id="sym-1759207"></a>

## boost::nested_strict_lock::~nested_strict_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 176 · function

```
boost::nested_strict_lock::~nested_strict_lock()
```

AST · строки 176–179

```
178 Записывает в lk_ значение move(tmp_lk_)
```

<a id="sym-1759208"></a>

## boost::nested_strict_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 185 · function

```
mutex_type * boost::nested_strict_lock::mutex() const
```

Возвращает результат tmp_lk_.mutex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 185–188

```
187 Возвращает tmp_lk_.mutex()
```

<a id="sym-1759209"></a>

## boost::nested_strict_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 193 · function

```
bool boost::nested_strict_lock::owns_lock() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 193–196

```
195 Возвращает true
```

<a id="sym-1759210"></a>

## boost::nested_strict_lock::owns_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 201 · function

```
bool boost::nested_strict_lock::owns_lock(mutex_type const * l) const
```

AST · строки 201–204

```
203 Возвращает l == mutex()
```

<a id="sym-1759211"></a>

## boost::make_strict_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 222 · function

```
strict_lock<Lockable> boost::make_strict_lock(Lockable & mtx)
```

AST · строки 222–225

```
224 Возвращает { thread_detail::lockable_wrapper<Lockable>(mtx) }
```

<a id="sym-1759212"></a>

## boost::make_nested_strict_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/strict_lock.hpp, строка 227 · function

```
nested_strict_lock<Lock> boost::make_nested_strict_lock(Lock & lk)
```

AST · строки 227–230

```
229 Возвращает { thread_detail::lockable_wrapper<Lock>(lk) }
```

<a id="sym-1759213"></a>

## boost::const_strict_lock_ptr::const_strict_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 66 · function

```
const_strict_lock_ptr boost::const_strict_lock_ptr::const_strict_lock_ptr(T const & val,Lockable & mtx)
```

AST · строки 66–69

```
66 Инициализирует — : lk_(mtx), value_(val)
68 Пустое тело функции.
```

<a id="sym-1759214"></a>

## boost::const_strict_lock_ptr::const_strict_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 70 · function

```
boost::const_strict_lock_ptr::const_strict_lock_ptr(T const & val,Lockable & mtx,adopt_lock_t tag)
```

AST · строки 70–73

```
70 Инициализирует — : lk_(mtx, tag), value_(val)
72 Пустое тело функции.
```

<a id="sym-1759215"></a>

## boost::const_strict_lock_ptr::const_strict_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 78 · function

```
boost::const_strict_lock_ptr::const_strict_lock_ptr(BOOST_THREAD_RV_REF (const_strict_lock_ptr)other)
```

Границы Ctags · строки 78–81

```
80 Пустое тело функции.
```

<a id="sym-1759216"></a>

## boost::const_strict_lock_ptr::~const_strict_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 83 · function

```
boost::const_strict_lock_ptr::~const_strict_lock_ptr()
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-1759217"></a>

## boost::const_strict_lock_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 90 · function

```
const T * boost::const_strict_lock_ptr::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 90–93

```
92 Возвращает &value_
```

<a id="sym-1759218"></a>

## boost::const_strict_lock_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 98 · function

```
const T & boost::const_strict_lock_ptr::operator *() const
```

Границы Ctags · строки 98–101

```
100 Возвращает value_
```

<a id="sym-1759219"></a>

## boost::strict_lock_ptr::strict_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 123 · function

```
strict_lock_ptr boost::strict_lock_ptr::strict_lock_ptr(T & val,Lockable & mtx)
```

AST · строки 123–126

```
123 Инициализирует — : base_type(val, mtx)
125 Пустое тело функции.
```

<a id="sym-1759220"></a>

## boost::strict_lock_ptr::strict_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 127 · function

```
boost::strict_lock_ptr::strict_lock_ptr(T & val,Lockable & mtx,adopt_lock_t tag)
```

AST · строки 127–130

```
127 Инициализирует — : base_type(val, mtx, tag)
129 Пустое тело функции.
```

<a id="sym-1759221"></a>

## boost::strict_lock_ptr::strict_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 136 · function

```
boost::strict_lock_ptr::strict_lock_ptr(BOOST_THREAD_RV_REF (strict_lock_ptr)other)
```

Границы Ctags · строки 136–139

```
138 Пустое тело функции.
```

<a id="sym-1759222"></a>

## boost::strict_lock_ptr::~strict_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 141 · function

```
boost::strict_lock_ptr::~strict_lock_ptr()
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-1759223"></a>

## boost::strict_lock_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 148 · function

```
T * boost::strict_lock_ptr::operator ->()
```

AST · строки 148–151

```
150 Возвращает const_cast<T*>(&this->value_)
```

<a id="sym-1759224"></a>

## boost::strict_lock_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 156 · function

```
T & boost::strict_lock_ptr::operator *()
```

Границы Ctags · строки 156–159

```
158 Возвращает const_cast<T&>(this->value_)
```

<a id="sym-1759225"></a>

## boost::const_unique_lock_ptr::const_unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 214 · function

```
const_unique_lock_ptr boost::const_unique_lock_ptr::const_unique_lock_ptr(T const & val,Lockable & mtx)
```

AST · строки 214–217

```
215 Инициализирует — : base_type(mtx), value_(val)
216 Пустое тело функции.
```

<a id="sym-1759226"></a>

## boost::const_unique_lock_ptr::const_unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 225 · function

```
boost::const_unique_lock_ptr::const_unique_lock_ptr(T const & val,Lockable & mtx,adopt_lock_t)
```

AST · строки 225–228

```
226 Инициализирует — : base_type(mtx, adopt_lock), value_(val)
227 Пустое тело функции.
```

<a id="sym-1759227"></a>

## boost::const_unique_lock_ptr::const_unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 235 · function

```
boost::const_unique_lock_ptr::const_unique_lock_ptr(T const & val,Lockable & mtx,defer_lock_t)
```

AST · строки 235–238

```
236 Инициализирует — : base_type(mtx, defer_lock), value_(val)
237 Пустое тело функции.
```

<a id="sym-1759228"></a>

## boost::const_unique_lock_ptr::const_unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 246 · function

```
boost::const_unique_lock_ptr::const_unique_lock_ptr(T const & val,Lockable & mtx,try_to_lock_t)
```

AST · строки 246–249

```
247 Инициализирует — : base_type(mtx, try_to_lock), value_(val)
248 Пустое тело функции.
```

<a id="sym-1759229"></a>

## boost::const_unique_lock_ptr::const_unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 254 · function

```
boost::const_unique_lock_ptr::const_unique_lock_ptr(BOOST_THREAD_RV_REF (const_unique_lock_ptr)other)
```

Границы Ctags · строки 254–257

```
256 Пустое тело функции.
```

<a id="sym-1759230"></a>

## boost::const_unique_lock_ptr::~const_unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 262 · function

```
boost::const_unique_lock_ptr::~const_unique_lock_ptr()
```

AST · строки 262–264

```
263 Пустое тело функции.
```

<a id="sym-1759231"></a>

## boost::const_unique_lock_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 269 · function

```
const T * boost::const_unique_lock_ptr::operator ->() const
```

AST · строки 269–273

```
271 Вызывает BOOST_ASSERT (this->owns_lock())
272 Возвращает &value_
```

<a id="sym-1759232"></a>

## boost::const_unique_lock_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 278 · function

```
const T & boost::const_unique_lock_ptr::operator *() const
```

Границы Ctags · строки 278–282

```
280 Вызывает BOOST_ASSERT (this->owns_lock())
281 Возвращает value_
```

<a id="sym-1759233"></a>

## boost::unique_lock_ptr::unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 307 · function

```
unique_lock_ptr boost::unique_lock_ptr::unique_lock_ptr(T & val,Lockable & mtx)
```

AST · строки 307–310

```
308 Инициализирует — : base_type(val, mtx)
309 Пустое тело функции.
```

<a id="sym-1759234"></a>

## boost::unique_lock_ptr::unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 317 · function

```
boost::unique_lock_ptr::unique_lock_ptr(T & value,Lockable & mtx,adopt_lock_t)
```

AST · строки 317–320

```
318 Инициализирует — : base_type(value, mtx, adopt_lock)
319 Пустое тело функции.
```

<a id="sym-1759235"></a>

## boost::unique_lock_ptr::unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 327 · function

```
boost::unique_lock_ptr::unique_lock_ptr(T & value,Lockable & mtx,defer_lock_t)
```

AST · строки 327–330

```
328 Инициализирует — : base_type(value, mtx, defer_lock)
329 Пустое тело функции.
```

<a id="sym-1759236"></a>

## boost::unique_lock_ptr::unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 337 · function

```
boost::unique_lock_ptr::unique_lock_ptr(T & value,Lockable & mtx,try_to_lock_t)
```

AST · строки 337–340

```
338 Инициализирует — : base_type(value, mtx, try_to_lock)
339 Пустое тело функции.
```

<a id="sym-1759237"></a>

## boost::unique_lock_ptr::unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 345 · function

```
boost::unique_lock_ptr::unique_lock_ptr(BOOST_THREAD_RV_REF (unique_lock_ptr)other)
```

Границы Ctags · строки 345–348

```
347 Пустое тело функции.
```

<a id="sym-1759238"></a>

## boost::unique_lock_ptr::~unique_lock_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 350 · function

```
boost::unique_lock_ptr::~unique_lock_ptr()
```

AST · строки 350–352

```
351 Пустое тело функции.
```

<a id="sym-1759239"></a>

## boost::unique_lock_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 357 · function

```
T * boost::unique_lock_ptr::operator ->()
```

AST · строки 357–361

```
359 Вызывает BOOST_ASSERT (this->owns_lock())
360 Возвращает const_cast<T*>(&this->value_)
```

<a id="sym-1759240"></a>

## boost::unique_lock_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 366 · function

```
T & boost::unique_lock_ptr::operator *()
```

Границы Ctags · строки 366–370

```
368 Вызывает BOOST_ASSERT (this->owns_lock())
369 Возвращает const_cast<T&>(this->value_)
```

<a id="sym-1759241"></a>

## boost::synchronized_value::synchronized_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 429 · function

```
boost::synchronized_value::synchronized_value()
```

AST · строки 429–433

```
431 Инициализирует — : value_()
432 Пустое тело функции.
```

<a id="sym-1759242"></a>

## boost::synchronized_value::synchronized_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 440 · function

```
boost::synchronized_value::synchronized_value(T const & other)
```

AST · строки 440–444

```
442 Инициализирует — : value_(other)
443 Пустое тело функции.
```

<a id="sym-1759243"></a>

## boost::synchronized_value::synchronized_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 451 · function

```
boost::synchronized_value::synchronized_value(BOOST_THREAD_RV_REF (T)other)
```

Границы Ctags · строки 451–455

```
454 Пустое тело функции.
```

<a id="sym-1759244"></a>

## boost::synchronized_value::synchronized_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 463 · function

```
boost::synchronized_value::synchronized_value(synchronized_value const & rhs)
```

AST · строки 463–467

```
465 Объявляет — strict_lock<mutex_type> lk(rhs.mtx_);
466 Записывает в value_ значение rhs.value_
```

<a id="sym-1759245"></a>

## boost::synchronized_value::synchronized_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 473 · function

```
boost::synchronized_value::synchronized_value(BOOST_THREAD_RV_REF (synchronized_value)other)
```

Границы Ctags · строки 473–477

```
475 Объявляет — strict_lock<mutex_type> lk(BOOST_THREAD_RV(other).mtx_);
476 Записывает в value_ значение boost::move(BOOST_THREAD_RV(other).value_)
```

<a id="sym-1759246"></a>

## boost::synchronized_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 490 · function

```
synchronized_value & boost::synchronized_value::operator =(synchronized_value const & rhs)
```

Границы Ctags · строки 490–502

```
492 Если (&rhs != this)
495   Объявляет — unique_lock<mutex_type> lk1(mtx_, defer_lock);
496   Объявляет — unique_lock<mutex_type> lk2(rhs.mtx_, defer_lock);
497   Вызывает lock(lk1,lk2)
499   Записывает в value_ значение rhs.value_
501 Возвращает *this
```

<a id="sym-1759247"></a>

## boost::synchronized_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 508 · function

```
synchronized_value & boost::synchronized_value::operator =(value_type const & val)
```

Границы Ctags · строки 508–515

```
511 Объявляет — strict_lock<mutex_type> lk(mtx_);
512 Записывает в value_ значение val
514 Возвращает *this
```

<a id="sym-1759248"></a>

## boost::synchronized_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 525 · function

```
T boost::synchronized_value::get() const
```

AST · строки 525–529

```
527 Объявляет — strict_lock<mutex_type> lk(mtx_);
528 Возвращает value_
```

<a id="sym-1759249"></a>

## boost::synchronized_value::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 538 · function

```
boost::synchronized_value::operator T() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 538–541

```
540 Возвращает get()
```

<a id="sym-1759250"></a>

## boost::synchronized_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 552 · function

```
T const & boost::synchronized_value::value() const
```

Границы Ctags · строки 552–555

```
554 Возвращает value_
```

<a id="sym-1759251"></a>

## boost::synchronized_value::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 564 · function

```
mutex_type const & boost::synchronized_value::mutex() const
```

Границы Ctags · строки 564–567

```
566 Возвращает mtx_
```

<a id="sym-1759252"></a>

## boost::synchronized_value::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 576 · function

```
void boost::synchronized_value::swap(synchronized_value & rhs)
```

AST · строки 576–586

```
578 Если (this == &rhs)
579   Завершает вызов без значения
582 Объявляет — unique_lock<mutex_type> lk1(mtx_, defer_lock);
583 Объявляет — unique_lock<mutex_type> lk2(rhs.mtx_, defer_lock);
584 Вызывает lock(lk1,lk2)
585 Вызывает boost::core::invoke_swap(value_, rhs.value_)
```

<a id="sym-1759253"></a>

## boost::synchronized_value::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 592 · function

```
void boost::synchronized_value::swap(value_type & rhs)
```

AST · строки 592–596

```
594 Объявляет — strict_lock<mutex_type> lk(mtx_);
595 Вызывает boost::core::invoke_swap(value_, rhs)
```

<a id="sym-1759254"></a>

## boost::synchronized_value::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 602 · function

```
strict_lock_ptr<T,Lockable> boost::synchronized_value::operator ->()
```

AST · строки 602–605

```
604 Возвращает BOOST_THREAD_MAKE_RV_REF((strict_lock_ptr<T,Lockable>(value_, mtx_)))
```

<a id="sym-1759255"></a>

## boost::synchronized_value::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 611 · function

```
const_strict_lock_ptr<T,Lockable> boost::synchronized_value::operator ->() const
```

AST · строки 611–614

```
613 Возвращает BOOST_THREAD_MAKE_RV_REF((const_strict_lock_ptr<T,Lockable>(value_, mtx_)))
```

<a id="sym-1759256"></a>

## boost::synchronized_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 633 · function

```
boost::result_of<F (value_type &)>::type boost::synchronized_value::operator ()(BOOST_THREAD_RV_REF (F)fct)
```

AST · строки 633–637

```
635 Объявляет — strict_lock<mutex_type> lk(mtx_);
636 Возвращает fct(value_)
```

<a id="sym-1759257"></a>

## boost::synchronized_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 641 · function

```
boost::result_of<F (value_type const &)>::type boost::synchronized_value::operator ()(BOOST_THREAD_RV_REF (F)fct) const
```

AST · строки 641–645

```
643 Объявляет — strict_lock<mutex_type> lk(mtx_);
644 Возвращает fct(value_)
```

<a id="sym-1759258"></a>

## boost::synchronized_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 652 · function

```
boost::result_of<F (value_type &)>::type boost::synchronized_value::operator ()(F const & fct)
```

AST · строки 652–656

```
654 Объявляет — strict_lock<mutex_type> lk(mtx_);
655 Возвращает fct(value_)
```

<a id="sym-1759259"></a>

## boost::synchronized_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 660 · function

```
boost::result_of<F (value_type const &)>::type boost::synchronized_value::operator ()(F const & fct) const
```

AST · строки 660–664

```
662 Объявляет — strict_lock<mutex_type> lk(mtx_);
663 Возвращает fct(value_)
```

<a id="sym-1759260"></a>

## boost::synchronized_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 668 · function

```
R boost::synchronized_value::operator ()(R (* fct)(value_type &))
```

AST · строки 668–672

```
670 Объявляет — strict_lock<mutex_type> lk(mtx_);
671 Возвращает fct(value_)
```

<a id="sym-1759261"></a>

## boost::synchronized_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 675 · function

```
R boost::synchronized_value::operator ()(R (* fct)(value_type const &)) const
```

AST · строки 675–679

```
677 Объявляет — strict_lock<mutex_type> lk(mtx_);
678 Возвращает fct(value_)
```

<a id="sym-1759262"></a>

## boost::synchronized_value::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 695 · function

```
strict_lock_ptr<T,Lockable> boost::synchronized_value::synchronize()
```

AST · строки 695–698

```
697 Возвращает BOOST_THREAD_MAKE_RV_REF((strict_lock_ptr<T,Lockable>(value_, mtx_)))
```

<a id="sym-1759263"></a>

## boost::synchronized_value::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 699 · function

```
const_strict_lock_ptr<T,Lockable> boost::synchronized_value::synchronize() const
```

AST · строки 699–702

```
701 Возвращает BOOST_THREAD_MAKE_RV_REF((const_strict_lock_ptr<T,Lockable>(value_, mtx_)))
```

<a id="sym-1759264"></a>

## boost::synchronized_value::unique_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 704 · function

```
unique_lock_ptr<T,Lockable> boost::synchronized_value::unique_synchronize()
```

AST · строки 704–707

```
706 Возвращает BOOST_THREAD_MAKE_RV_REF((unique_lock_ptr<T,Lockable>(value_, mtx_)))
```

<a id="sym-1759265"></a>

## boost::synchronized_value::unique_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 708 · function

```
const_unique_lock_ptr<T,Lockable> boost::synchronized_value::unique_synchronize() const
```

AST · строки 708–711

```
710 Возвращает BOOST_THREAD_MAKE_RV_REF((const_unique_lock_ptr<T,Lockable>(value_, mtx_)))
```

<a id="sym-1759266"></a>

## boost::synchronized_value::unique_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 712 · function

```
unique_lock_ptr<T,Lockable> boost::synchronized_value::unique_synchronize(defer_lock_t tag)
```

AST · строки 712–715

```
714 Возвращает BOOST_THREAD_MAKE_RV_REF((unique_lock_ptr<T,Lockable>(value_, mtx_, tag)))
```

<a id="sym-1759267"></a>

## boost::synchronized_value::unique_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 716 · function

```
const_unique_lock_ptr<T,Lockable> boost::synchronized_value::unique_synchronize(defer_lock_t tag) const
```

AST · строки 716–719

```
718 Возвращает BOOST_THREAD_MAKE_RV_REF((const_unique_lock_ptr<T,Lockable>(value_, mtx_, tag)))
```

<a id="sym-1759268"></a>

## boost::synchronized_value::defer_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 720 · function

```
unique_lock_ptr<T,Lockable> boost::synchronized_value::defer_synchronize()
```

AST · строки 720–723

```
722 Возвращает BOOST_THREAD_MAKE_RV_REF((unique_lock_ptr<T,Lockable>(value_, mtx_, defer_lock)))
```

<a id="sym-1759269"></a>

## boost::synchronized_value::defer_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 724 · function

```
const_unique_lock_ptr<T,Lockable> boost::synchronized_value::defer_synchronize() const
```

AST · строки 724–727

```
726 Возвращает BOOST_THREAD_MAKE_RV_REF((const_unique_lock_ptr<T,Lockable>(value_, mtx_, defer_lock)))
```

<a id="sym-1759270"></a>

## boost::synchronized_value::try_to_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 728 · function

```
unique_lock_ptr<T,Lockable> boost::synchronized_value::try_to_synchronize()
```

AST · строки 728–731

```
730 Возвращает BOOST_THREAD_MAKE_RV_REF((unique_lock_ptr<T,Lockable>(value_, mtx_, try_to_lock)))
```

<a id="sym-1759271"></a>

## boost::synchronized_value::try_to_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 732 · function

```
const_unique_lock_ptr<T,Lockable> boost::synchronized_value::try_to_synchronize() const
```

AST · строки 732–735

```
734 Возвращает BOOST_THREAD_MAKE_RV_REF((const_unique_lock_ptr<T,Lockable>(value_, mtx_, try_to_lock)))
```

<a id="sym-1759272"></a>

## boost::synchronized_value::adopt_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 736 · function

```
unique_lock_ptr<T,Lockable> boost::synchronized_value::adopt_synchronize()
```

AST · строки 736–739

```
738 Возвращает BOOST_THREAD_MAKE_RV_REF((unique_lock_ptr<T,Lockable>(value_, mtx_, adopt_lock)))
```

<a id="sym-1759273"></a>

## boost::synchronized_value::adopt_synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 740 · function

```
const_unique_lock_ptr<T,Lockable> boost::synchronized_value::adopt_synchronize() const
```

AST · строки 740–743

```
742 Возвращает BOOST_THREAD_MAKE_RV_REF((const_unique_lock_ptr<T,Lockable>(value_, mtx_, adopt_lock)))
```

<a id="sym-1759274"></a>

## boost::synchronized_value::deref_value::deref_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 757 · function

```
boost::synchronized_value::deref_value::deref_value(synchronized_value & outer)
```

AST · строки 757–759

```
757 Инициализирует — : lk_(outer.mtx_),value_(outer.value_)
759 Пустое тело функции.
```

<a id="sym-1759275"></a>

## boost::synchronized_value::deref_value::deref_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 764 · function

```
deref_value boost::synchronized_value::deref_value::deref_value(BOOST_THREAD_RV_REF (deref_value)other)
```

Границы Ctags · строки 764–766

```
766 Пустое тело функции.
```

<a id="sym-1759276"></a>

## boost::synchronized_value::deref_value::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 767 · function

```
boost::synchronized_value::deref_value::operator T&()
```

Границы Ctags · строки 767–770

```
769 Возвращает value_
```

<a id="sym-1759277"></a>

## boost::synchronized_value::deref_value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 772 · function

```
deref_value & boost::synchronized_value::deref_value::operator =(T const & newVal)
```

Границы Ctags · строки 772–776

```
774 Записывает в value_ значение newVal
775 Возвращает *this
```

<a id="sym-1759278"></a>

## boost::synchronized_value::const_deref_value::const_deref_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 786 · function

```
boost::synchronized_value::const_deref_value::const_deref_value(synchronized_value const & outer)
```

AST · строки 786–788

```
786 Инициализирует — : lk_(outer.mtx_), value_(outer.value_)
788 Пустое тело функции.
```

<a id="sym-1759279"></a>

## boost::synchronized_value::const_deref_value::const_deref_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 793 · function

```
const_deref_value boost::synchronized_value::const_deref_value::const_deref_value(BOOST_THREAD_RV_REF (const_deref_value)other)
```

Границы Ctags · строки 793–795

```
795 Пустое тело функции.
```

<a id="sym-1759280"></a>

## boost::synchronized_value::const_deref_value::operator const T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 797 · function

```
boost::synchronized_value::const_deref_value::operator const T&()
```

Границы Ctags · строки 797–800

```
799 Возвращает value_
```

<a id="sym-1759281"></a>

## boost::synchronized_value::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 804 · function

```
deref_value boost::synchronized_value::operator *()
```

AST · строки 804–807

```
806 Возвращает BOOST_THREAD_MAKE_RV_REF(deref_value(*this))
```

<a id="sym-1759282"></a>

## boost::synchronized_value::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 809 · function

```
const_deref_value boost::synchronized_value::operator *() const
```

AST · строки 809–812

```
811 Возвращает BOOST_THREAD_MAKE_RV_REF(const_deref_value(*this))
```

<a id="sym-1759283"></a>

## boost::synchronized_value::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 820 · function

```
void boost::synchronized_value::save(OStream & os) const
```

AST · строки 820–824

```
822 Объявляет — strict_lock<mutex_type> lk(mtx_);
823 Операция — os << value_
```

<a id="sym-1759284"></a>

## boost::synchronized_value::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 830 · function

```
void boost::synchronized_value::load(IStream & is)
```

AST · строки 830–834

```
832 Объявляет — strict_lock<mutex_type> lk(mtx_);
833 Операция — is >> value_
```

<a id="sym-1759285"></a>

## boost::synchronized_value::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 841 · function

```
bool boost::synchronized_value::operator ==(synchronized_value const & rhs) const
```

AST · строки 841–848

```
843 Объявляет — unique_lock<mutex_type> lk1(mtx_, defer_lock);
844 Объявляет — unique_lock<mutex_type> lk2(rhs.mtx_, defer_lock);
845 Вызывает lock(lk1,lk2)
847 Возвращает value_ == rhs.value_
```

<a id="sym-1759286"></a>

## boost::synchronized_value::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 853 · function

```
bool boost::synchronized_value::operator <(synchronized_value const & rhs) const
```

AST · строки 853–860

```
855 Объявляет — unique_lock<mutex_type> lk1(mtx_, defer_lock);
856 Объявляет — unique_lock<mutex_type> lk2(rhs.mtx_, defer_lock);
857 Вызывает lock(lk1,lk2)
859 Возвращает value_ < rhs.value_
```

<a id="sym-1759287"></a>

## boost::synchronized_value::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 865 · function

```
bool boost::synchronized_value::operator >(synchronized_value const & rhs) const
```

AST · строки 865–872

```
867 Объявляет — unique_lock<mutex_type> lk1(mtx_, defer_lock);
868 Объявляет — unique_lock<mutex_type> lk2(rhs.mtx_, defer_lock);
869 Вызывает lock(lk1,lk2)
871 Возвращает value_ > rhs.value_
```

<a id="sym-1759288"></a>

## boost::synchronized_value::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 873 · function

```
bool boost::synchronized_value::operator <=(synchronized_value const & rhs) const
```

AST · строки 873–880

```
875 Объявляет — unique_lock<mutex_type> lk1(mtx_, defer_lock);
876 Объявляет — unique_lock<mutex_type> lk2(rhs.mtx_, defer_lock);
877 Вызывает lock(lk1,lk2)
879 Возвращает value_ <= rhs.value_
```

<a id="sym-1759289"></a>

## boost::synchronized_value::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 881 · function

```
bool boost::synchronized_value::operator >=(synchronized_value const & rhs) const
```

AST · строки 881–888

```
883 Объявляет — unique_lock<mutex_type> lk1(mtx_, defer_lock);
884 Объявляет — unique_lock<mutex_type> lk2(rhs.mtx_, defer_lock);
885 Вызывает lock(lk1,lk2)
887 Возвращает value_ >= rhs.value_
```

<a id="sym-1759290"></a>

## boost::synchronized_value::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 889 · function

```
bool boost::synchronized_value::operator ==(value_type const & rhs) const
```

AST · строки 889–894

```
891 Объявляет — unique_lock<mutex_type> lk1(mtx_);
893 Возвращает value_ == rhs
```

<a id="sym-1759291"></a>

## boost::synchronized_value::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 895 · function

```
bool boost::synchronized_value::operator !=(value_type const & rhs) const
```

AST · строки 895–900

```
897 Объявляет — unique_lock<mutex_type> lk1(mtx_);
899 Возвращает value_ != rhs
```

<a id="sym-1759292"></a>

## boost::synchronized_value::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 901 · function

```
bool boost::synchronized_value::operator <(value_type const & rhs) const
```

AST · строки 901–906

```
903 Объявляет — unique_lock<mutex_type> lk1(mtx_);
905 Возвращает value_ < rhs
```

<a id="sym-1759293"></a>

## boost::synchronized_value::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 907 · function

```
bool boost::synchronized_value::operator <=(value_type const & rhs) const
```

AST · строки 907–912

```
909 Объявляет — unique_lock<mutex_type> lk1(mtx_);
911 Возвращает value_ <= rhs
```

<a id="sym-1759294"></a>

## boost::synchronized_value::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 913 · function

```
bool boost::synchronized_value::operator >(value_type const & rhs) const
```

AST · строки 913–918

```
915 Объявляет — unique_lock<mutex_type> lk1(mtx_);
917 Возвращает value_ > rhs
```

<a id="sym-1759295"></a>

## boost::synchronized_value::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 919 · function

```
bool boost::synchronized_value::operator >=(value_type const & rhs) const
```

AST · строки 919–924

```
921 Объявляет — unique_lock<mutex_type> lk1(mtx_);
923 Возвращает value_ >= rhs
```

<a id="sym-1759296"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 933 · function

```
void boost::swap(synchronized_value<T,L> & lhs,synchronized_value<T,L> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 933–936

```
935 Вызывает lhs.swap(rhs)
```

<a id="sym-1759297"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 938 · function

```
void boost::swap(synchronized_value<T,L> & lhs,T & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 938–941

```
940 Вызывает lhs.swap(rhs)
```

<a id="sym-1759298"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 943 · function

```
void boost::swap(T & lhs,synchronized_value<T,L> & rhs)
```

Передаёт управление rhs.swap с аргументами lhs. Сам вызов записан как отдельная инструкция.

AST · строки 943–946

```
945 Вызывает rhs.swap(lhs)
```

<a id="sym-1759299"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 956 · function

```
bool boost::operator !=(synchronized_value<T,L> const & lhs,synchronized_value<T,L> const & rhs)
```

AST · строки 956–959

```
958 Возвращает ! (lhs==rhs)
```

<a id="sym-1759300"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 962 · function

```
bool boost::operator ==(T const & lhs,synchronized_value<T,L> const & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 962–965

```
964 Возвращает rhs==lhs
```

<a id="sym-1759301"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 967 · function

```
bool boost::operator !=(T const & lhs,synchronized_value<T,L> const & rhs)
```

Результат определяет оператор != для левого операнда rhs и правого операнда lhs.

AST · строки 967–970

```
969 Возвращает rhs!=lhs
```

<a id="sym-1759302"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 972 · function

```
bool boost::operator <(T const & lhs,synchronized_value<T,L> const & rhs)
```

Результат определяет оператор > для левого операнда rhs и правого операнда lhs.

AST · строки 972–975

```
974 Возвращает rhs>lhs
```

<a id="sym-1759303"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 977 · function

```
bool boost::operator <=(T const & lhs,synchronized_value<T,L> const & rhs)
```

Результат определяет оператор >= для левого операнда rhs и правого операнда lhs.

AST · строки 977–980

```
979 Возвращает rhs>=lhs
```

<a id="sym-1759304"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 982 · function

```
bool boost::operator >(T const & lhs,synchronized_value<T,L> const & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 982–985

```
984 Возвращает rhs<lhs
```

<a id="sym-1759305"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 987 · function

```
bool boost::operator >=(T const & lhs,synchronized_value<T,L> const & rhs)
```

Результат определяет оператор <= для левого операнда rhs и правого операнда lhs.

AST · строки 987–990

```
989 Возвращает rhs<=lhs
```

<a id="sym-1759306"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 996 · function

```
OStream & boost::operator <<(OStream & os,synchronized_value<T,L> const & rhs)
```

Границы Ctags · строки 996–1000

```
998 Вызывает rhs.save(os)
999 Возвращает os
```

<a id="sym-1759307"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 1002 · function

```
IStream & boost::operator >>(IStream & is,synchronized_value<T,L> & rhs)
```

Границы Ctags · строки 1002–1006

```
1004 Вызывает rhs.load(is)
1005 Возвращает is
```

<a id="sym-1759308"></a>

## boost::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 1012 · function

```
std::tuple<typename synchronized_value_strict_lock_ptr<SV>::type...> boost::synchronize(SV &...sv)
```

AST с фрагментами · строки 1012–1018

```
1014 Вызывает boost::lock(sv.mtx_ ...)
1015 Операция — typedef std::tuple<typename synchronized_value_strict_lock_ptr<SV>::type ...> t_type;
1017 Возвращает t_type(typename synchronized_value_strict_lock_ptr<SV>::type(sv.value_, sv.mtx_, adopt_lock) ...)
```

<a id="sym-1759309"></a>

## boost::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 1026 · function

```
std::tuple<typename synchronized_value_strict_lock_ptr<SV1>::type,typename synchronized_value_strict_lock_ptr<SV2>::type> boost::synchronize(SV1 & sv1,SV2 & sv2)
```

AST с фрагментами · строки 1026–1039

```
1028 Вызывает boost::lock(sv1.mtx_, sv2.mtx_)
1029 Операция — typedef std::tuple< typename synchronized_value_strict_lock_ptr<SV1>::type, typename synchronized_value_strict_lock_ptr<SV2>::type > t_type;
1034 Возвращает t_type( typename synchronized_value_strict_lock_ptr<SV1>::type(sv1.value_, sv1.mtx_, adopt_lock), typename synchronized_value_strict_lock_ptr<SV2>::type(sv2.value_, sv2.mtx_, adopt_lock) )
```

<a id="sym-1759310"></a>

## boost::synchronize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/synchronized_value.hpp, строка 1046 · function

```
std::tuple<typename synchronized_value_strict_lock_ptr<SV1>::type,typename synchronized_value_strict_lock_ptr<SV2>::type,typename synchronized_value_strict_lock_ptr<SV3>::type> boost::synchronize(SV1 & sv1,SV2 & sv2,SV3 & sv3)
```

AST с фрагментами · строки 1046–1061

```
1048 Вызывает boost::lock(sv1.mtx_, sv2.mtx_)
1049 Операция — typedef std::tuple< typename synchronized_value_strict_lock_ptr<SV1>::type, typename synchronized_value_strict_lock_ptr<SV2>::type, typename synchronized_value_strict_lock_ptr<SV3>::type > t_type;
1055 Возвращает t_type( typename synchronized_value_strict_lock_ptr<SV1>::type(sv1.value_, sv1.mtx_, adopt_lock), typename synchronized_value_strict_lock_ptr<SV2>::type(sv2.value_, sv2.mtx_, adopt_lock), typename synchronized_value_strict_lock_ptr<SV3>::type(sv3.value_, sv3.mtx_, adopt_lock) )
```

<a id="sym-1759311"></a>

## boost::testable_mutex::testable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 47 · function

```
testable_mutex boost::testable_mutex::testable_mutex()
```

AST · строки 47–47

```
47 Инициализирует — : id_(thread::id())
47 Пустое тело функции.
```

<a id="sym-1759312"></a>

## boost::testable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 49 · function

```
void boost::testable_mutex::lock()
```

AST · строки 49–54

```
51 Вызывает BOOST_ASSERT(! is_locked_by_this_thread())
52 Вызывает mtx_.lock()
53 Записывает в id_ значение this_thread::get_id()
```

<a id="sym-1759313"></a>

## boost::testable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 56 · function

```
void boost::testable_mutex::unlock()
```

AST · строки 56–61

```
58 Вызывает BOOST_ASSERT(is_locked_by_this_thread())
59 Записывает в id_ значение thread::id()
60 Вызывает mtx_.unlock()
```

<a id="sym-1759314"></a>

## boost::testable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 63 · function

```
bool boost::testable_mutex::try_lock()
```

AST · строки 63–75

```
65 Вызывает BOOST_ASSERT(! is_locked_by_this_thread())
66 Если (mtx_.try_lock())
68   Записывает в id_ значение this_thread::get_id()
69   Возвращает true
71 Иначе
73   Возвращает false
```

<a id="sym-1759315"></a>

## boost::testable_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 78 · function

```
bool boost::testable_mutex::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 78–90

```
80 Вызывает BOOST_ASSERT(! is_locked_by_this_thread())
81 Если (mtx_.try_lock_for(rel_time))
83   Записывает в id_ значение this_thread::get_id()
84   Возвращает true
86 Иначе
88   Возвращает false
```

<a id="sym-1759316"></a>

## boost::testable_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 92 · function

```
bool boost::testable_mutex::try_lock_until(const chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 92–104

```
94 Вызывает BOOST_ASSERT(! is_locked_by_this_thread())
95 Если (mtx_.try_lock_until(abs_time))
97   Записывает в id_ значение this_thread::get_id()
98   Возвращает true
100 Иначе
102   Возвращает false
```

<a id="sym-1759317"></a>

## boost::testable_mutex::is_locked_by_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 107 · function

```
bool boost::testable_mutex::is_locked_by_this_thread() const
```

AST · строки 107–110

```
109 Возвращает this_thread::get_id() == id_
```

<a id="sym-1759318"></a>

## boost::testable_mutex::is_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 111 · function

```
bool boost::testable_mutex::is_locked() const
```

AST · строки 111–114

```
113 Возвращает ! (thread::id() == id_)
```

<a id="sym-1759319"></a>

## boost::testable_mutex::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/testable_mutex.hpp, строка 116 · function

```
thread::id boost::testable_mutex::get_id() const
```

AST · строки 116–119

```
118 Возвращает id_
```

<a id="sym-1759320"></a>

## boost::detach::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_functors.hpp, строка 25 · function

```
void boost::detach::operator ()(Thread & t)
```

Передаёт управление t.detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает t.detach()
```

<a id="sym-1759321"></a>

## boost::detach_if_joinable::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_functors.hpp, строка 34 · function

```
void boost::detach_if_joinable::operator ()(Thread & t)
```

AST · строки 34–40

```
36 Если (t.joinable())
38   Вызывает t.detach()
```

<a id="sym-1759322"></a>

## boost::join_if_joinable::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_functors.hpp, строка 46 · function

```
void boost::join_if_joinable::operator ()(Thread & t)
```

AST · строки 46–52

```
48 Если (t.joinable())
50   Вызывает t.join()
```

<a id="sym-1759323"></a>

## boost::interrupt_and_join_if_joinable::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_functors.hpp, строка 59 · function

```
void boost::interrupt_and_join_if_joinable::operator ()(Thread & t)
```

AST · строки 59–66

```
61 Если (t.joinable())
63   Вызывает t.interrupt()
64   Вызывает t.join()
```

<a id="sym-1759324"></a>

## boost::thread_guard::thread_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_guard.hpp, строка 32 · function

```
thread_guard boost::thread_guard::thread_guard(Thread & t)
```

AST · строки 32–35

```
32 Инициализирует — : t_(t)
34 Пустое тело функции.
```

<a id="sym-1759325"></a>

## boost::thread_guard::~thread_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_guard.hpp, строка 36 · function

```
boost::thread_guard::~thread_guard()
```

AST · строки 36–45

```
38 Ветка препроцессора — #if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS
40   Объявляет — boost::this_thread::disable_interruption do_not_disturb;
42 Объявляет — CallableThread on_destructor;
44 Вызывает on_destructor(t_)
```

<a id="sym-1759326"></a>

## boost::get_system_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_time.hpp, строка 19 · function

```
system_time boost::get_system_time()
```

AST · строки 19–26

```
21 Ветка препроцессора — #if defined(BOOST_DATE_TIME_HAS_HIGH_PRECISION_CLOCK)
22   Возвращает boost::date_time::microsec_clock<system_time>::universal_time()
23   Ветка препроцессора — #else // defined(BOOST_DATE_TIME_HAS_HIGH_PRECISION_CLOCK)
24     Возвращает boost::date_time::second_clock<system_time>::universal_time()
```

<a id="sym-1759327"></a>

## boost::detail::get_system_time_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_time.hpp, строка 30 · function

```
system_time boost::detail::get_system_time_sentinel()
```

Возвращает результат system_time с аргументами boost::posix_time::pos_infin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает system_time(boost::posix_time::pos_infin)
```

<a id="sym-1759328"></a>

## boost::detail::get_milliseconds_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/thread_time.hpp, строка 35 · function

```
unsigned long boost::detail::get_milliseconds_until(system_time const & target_time)
```

AST · строки 35–47

```
37 Если (target_time.is_pos_infinity())
39   Возвращает ~(unsigned long)0
41 Объявляет — system_time const now=get_system_time();
42 Если (target_time<=now)
44   Возвращает 0
46 Возвращает static_cast<unsigned long>((target_time-now).total_milliseconds()+1)
```

<a id="sym-1759329"></a>

## boost::detail::set_tss_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 24 · prototype

```
BOOST_THREAD_DECL void boost::detail::set_tss_data(void const * key,detail::thread::cleanup_caller_t caller,detail::thread::cleanup_func_t func,void * tss_data,bool cleanup_existing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759330"></a>

## boost::detail::get_tss_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 25 · prototype

```
BOOST_THREAD_DECL void * boost::detail::get_tss_data(void const * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759331"></a>

## boost::thread_specific_ptr::thread_specific_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 32 · prototype

```
boost::thread_specific_ptr::thread_specific_ptr(thread_specific_ptr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759332"></a>

## boost::thread_specific_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 33 · prototype

```
thread_specific_ptr & boost::thread_specific_ptr::operator =(thread_specific_ptr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759333"></a>

## boost::thread_specific_ptr::default_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 37 · function

```
void boost::thread_specific_ptr::default_deleter(T * data)
```

AST · строки 37–40

```
39 Операция — delete data
```

<a id="sym-1759334"></a>

## boost::thread_specific_ptr::cleanup_caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 42 · function

```
void boost::thread_specific_ptr::cleanup_caller(detail::thread::cleanup_func_t cleanup_function,void * data)
```

AST · строки 42–45

```
44 Вызывает reinterpret_cast<original_cleanup_func_t>(cleanup_function)(static_cast<T*>(data))
```

<a id="sym-1759335"></a>

## boost::thread_specific_ptr::thread_specific_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 53 · function

```
boost::thread_specific_ptr::thread_specific_ptr()
```

AST · строки 53–55

```
53 Инициализирует — : cleanup(reinterpret_cast<detail::thread::cleanup_func_t>(&default_deleter))
55 Пустое тело функции.
```

<a id="sym-1759336"></a>

## boost::thread_specific_ptr::thread_specific_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 56 · function

```
boost::thread_specific_ptr::thread_specific_ptr(void (* func_)(T *))
```

AST · строки 56–58

```
57 Инициализирует — : cleanup(reinterpret_cast<detail::thread::cleanup_func_t>(func_))
58 Пустое тело функции.
```

<a id="sym-1759337"></a>

## boost::thread_specific_ptr::~thread_specific_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 59 · function

```
boost::thread_specific_ptr::~thread_specific_ptr()
```

Передаёт управление detail::set_tss_data с аргументами this,0,0,0,true. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает detail::set_tss_data(this,0,0,0,true)
```

<a id="sym-1759338"></a>

## boost::thread_specific_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 64 · function

```
T * boost::thread_specific_ptr::get() const
```

AST · строки 64–67

```
66 Возвращает static_cast<T*>(detail::get_tss_data(this))
```

<a id="sym-1759339"></a>

## boost::thread_specific_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 68 · function

```
T * boost::thread_specific_ptr::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает get()
```

<a id="sym-1759340"></a>

## boost::thread_specific_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 72 · function

```
add_reference<T>::type boost::thread_specific_ptr::operator *() const
```

AST · строки 72–75

```
74 Возвращает *get()
```

<a id="sym-1759341"></a>

## boost::thread_specific_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 76 · function

```
T * boost::thread_specific_ptr::release()
```

AST · строки 76–81

```
78 Объявляет — T* const temp=get();
79 Вызывает detail::set_tss_data(this,0,0,0,false)
80 Возвращает temp
```

<a id="sym-1759342"></a>

## boost::thread_specific_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/tss.hpp, строка 82 · function

```
void boost::thread_specific_ptr::reset(T * new_value=0)
```

AST · строки 82–89

```
84 Объявляет — T* const current_value=get();
85 Если (current_value!=new_value)
87   Вызывает detail::set_tss_data(this,&cleanup_caller,cleanup,new_value,true)
```

<a id="sym-1759343"></a>

## boost::user_scheduler::try_executing_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 39 · function

```
bool boost::user_scheduler::try_executing_one()
```

AST · строки 39–59

```
41 Объявляет — work task;
42 Защищённый блок — try
44   Если (work_queue.try_pull(task) == queue_op_status::success)
46     Вызывает task()
47     Возвращает true
49   Возвращает false
51   Обработчик исключения — catch (std::exception& )
53     Возвращает false
55   Обработчик исключения — catch (...)
57     Возвращает false
```

<a id="sym-1759344"></a>

## boost::user_scheduler::schedule_one_or_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 65 · function

```
void boost::user_scheduler::schedule_one_or_yield()
```

AST · строки 65–71

```
67 Если ( ! try_executing_one())
69   Вызывает this_thread::yield()
```

<a id="sym-1759345"></a>

## boost::user_scheduler::worker_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 77 · function

```
void boost::user_scheduler::worker_thread()
```

AST · строки 77–86

```
79 Цикл с условием — while (!closed())
81   Вызывает schedule_one_or_yield()
83 Цикл с условием — while (try_executing_one())
```

<a id="sym-1759346"></a>

## boost::user_scheduler::user_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 97 · function

```
user_scheduler boost::user_scheduler::user_scheduler()
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-1759347"></a>

## boost::user_scheduler::~user_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 105 · function

```
boost::user_scheduler::~user_scheduler()
```

Передаёт управление close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–109

```
108 Вызывает close()
```

<a id="sym-1759348"></a>

## boost::user_scheduler::loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 114 · function

```
void boost::user_scheduler::loop()
```

Передаёт управление worker_thread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает worker_thread()
```

<a id="sym-1759349"></a>

## boost::user_scheduler::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 119 · function

```
void boost::user_scheduler::close()
```

Передаёт управление work_queue.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает work_queue.close()
```

<a id="sym-1759350"></a>

## boost::user_scheduler::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 127 · function

```
bool boost::user_scheduler::closed()
```

Возвращает результат work_queue.closed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает work_queue.closed()
```

<a id="sym-1759351"></a>

## boost::user_scheduler::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 146 · function

```
void boost::user_scheduler::submit(Closure & closure)
```

AST · строки 146–151

```
148 Объявляет — work w ((closure));
149 Вызывает work_queue.push(boost::move(w))
```

<a id="sym-1759352"></a>

## boost::user_scheduler::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 153 · function

```
void boost::user_scheduler::submit(void (* closure)())
```

AST · строки 153–158

```
155 Объявляет — work w ((closure));
156 Вызывает work_queue.push(boost::move(w))
```

<a id="sym-1759353"></a>

## boost::user_scheduler::submit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 161 · function

```
void boost::user_scheduler::submit(BOOST_THREAD_RV_REF (Closure)closure)
```

AST · строки 161–166

```
163 Объявляет — work w =boost::move(closure);
164 Вызывает work_queue.push(boost::move(w))
```

<a id="sym-1759354"></a>

## boost::user_scheduler::reschedule_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 174 · function

```
bool boost::user_scheduler::reschedule_until(Pred const & pred)
```

AST · строки 174–183

```
176 Тело цикла — do
177   Если ( ! try_executing_one())
179     Возвращает false
176 Условие продолжения — (! pred())
182 Возвращает true
```

<a id="sym-1759355"></a>

## boost::user_scheduler::run_queued_closures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/user_scheduler.hpp, строка 187 · function

```
void boost::user_scheduler::run_queued_closures()
```

AST · строки 187–196

```
189 Объявляет — sync_queue<work>::underlying_queue_type q = work_queue.underlying_queue();
190 Цикл с условием — while (q.empty())
192   Объявляет — work task = q.front();
193   Вызывает q.pop_front()
194   Вызывает task()
```

<a id="sym-1759356"></a>

## boost::thread_v2::shared_mutex::no_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 182 · function

```
bool boost::thread_v2::shared_mutex::no_writer() const
```

AST · строки 182–185

```
184 Возвращает (state_ & write_entered_) == 0
```

<a id="sym-1759357"></a>

## boost::thread_v2::shared_mutex::one_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 187 · function

```
bool boost::thread_v2::shared_mutex::one_writer() const
```

AST · строки 187–190

```
189 Возвращает (state_ & write_entered_) != 0
```

<a id="sym-1759358"></a>

## boost::thread_v2::shared_mutex::no_writer_no_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 192 · function

```
bool boost::thread_v2::shared_mutex::no_writer_no_readers() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда 0.

AST · строки 192–197

```
196 Возвращает state_ == 0
```

<a id="sym-1759359"></a>

## boost::thread_v2::shared_mutex::no_writer_no_max_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 199 · function

```
bool boost::thread_v2::shared_mutex::no_writer_no_max_readers() const
```

AST · строки 199–203

```
201 Возвращает (state_ & write_entered_) == 0 && (state_ & n_readers_) != n_readers_
```

<a id="sym-1759360"></a>

## boost::thread_v2::shared_mutex::no_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 205 · function

```
bool boost::thread_v2::shared_mutex::no_readers() const
```

AST · строки 205–208

```
207 Возвращает (state_ & n_readers_) == 0
```

<a id="sym-1759361"></a>

## boost::thread_v2::shared_mutex::one_or_more_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 210 · function

```
bool boost::thread_v2::shared_mutex::one_or_more_readers() const
```

AST · строки 210–213

```
212 Возвращает (state_ & n_readers_) > 0
```

<a id="sym-1759362"></a>

## boost::thread_v2::shared_mutex::shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 215 · prototype

```
boost::thread_v2::shared_mutex::shared_mutex(shared_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759363"></a>

## boost::thread_v2::shared_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 216 · prototype

```
shared_mutex & boost::thread_v2::shared_mutex::operator =(shared_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759364"></a>

## boost::thread_v2::shared_mutex::shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 219 · prototype

```
boost::thread_v2::shared_mutex::shared_mutex()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759378)

<a id="sym-1759365"></a>

## boost::thread_v2::shared_mutex::~shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 220 · prototype

```
boost::thread_v2::shared_mutex::~shared_mutex()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759379)

<a id="sym-1759366"></a>

## boost::thread_v2::shared_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 224 · prototype

```
void boost::thread_v2::shared_mutex::lock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759380)

<a id="sym-1759367"></a>

## boost::thread_v2::shared_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 225 · prototype

```
bool boost::thread_v2::shared_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759381)

<a id="sym-1759368"></a>

## boost::thread_v2::shared_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 228 · function

```
bool boost::thread_v2::shared_mutex::try_lock_for(const boost::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 228–231

```
230 Возвращает try_lock_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759369"></a>

## boost::thread_v2::shared_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 233 · prototype

```
bool boost::thread_v2::shared_mutex::try_lock_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759382)

<a id="sym-1759370"></a>

## boost::thread_v2::shared_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 238 · prototype

```
bool boost::thread_v2::shared_mutex::timed_lock(T const & abs_or_rel_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759383)

<a id="sym-1759371"></a>

## boost::thread_v2::shared_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 240 · prototype

```
void boost::thread_v2::shared_mutex::unlock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759384)

<a id="sym-1759372"></a>

## boost::thread_v2::shared_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 244 · prototype

```
void boost::thread_v2::shared_mutex::lock_shared()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759385)

<a id="sym-1759373"></a>

## boost::thread_v2::shared_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 245 · prototype

```
bool boost::thread_v2::shared_mutex::try_lock_shared()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759386)

<a id="sym-1759374"></a>

## boost::thread_v2::shared_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 248 · function

```
bool boost::thread_v2::shared_mutex::try_lock_shared_for(const boost::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 248–251

```
250 Возвращает try_lock_shared_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759375"></a>

## boost::thread_v2::shared_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 253 · prototype

```
bool boost::thread_v2::shared_mutex::try_lock_shared_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759387)

<a id="sym-1759376"></a>

## boost::thread_v2::shared_mutex::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 258 · prototype

```
bool boost::thread_v2::shared_mutex::timed_lock_shared(T const & abs_or_rel_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759388)

<a id="sym-1759377"></a>

## boost::thread_v2::shared_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 260 · prototype

```
void boost::thread_v2::shared_mutex::unlock_shared()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759389)

<a id="sym-1759378"></a>

## boost::thread_v2::shared_mutex::shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 263 · function

```
boost::thread_v2::shared_mutex::shared_mutex()
```

AST · строки 263–266

```
264 Инициализирует — : state_(0)
265 Пустое тело функции.
```

<a id="sym-1759379"></a>

## boost::thread_v2::shared_mutex::~shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 268 · function

```
boost::thread_v2::shared_mutex::~shared_mutex()
```

AST · строки 268–271

```
270 Объявляет — boost::lock_guard<mutex_t> _(mut_);
```

<a id="sym-1759380"></a>

## boost::thread_v2::shared_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 275 · function

```
void boost::thread_v2::shared_mutex::lock()
```

AST · строки 275–281

```
277 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
278 Вызывает gate1_.wait(lk, boost::bind(&shared_mutex::no_writer, boost::ref(*this)))
279 Обновляет state_ операцией |= с write_entered_
280 Вызывает gate2_.wait(lk, boost::bind(&shared_mutex::no_readers, boost::ref(*this)))
```

<a id="sym-1759381"></a>

## boost::thread_v2::shared_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 283 · function

```
bool boost::thread_v2::shared_mutex::try_lock()
```

AST · строки 283–292

```
285 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
286 Если (!no_writer_no_readers())
288   Возвращает false
290 Записывает в state_ значение write_entered_
291 Возвращает true
```

<a id="sym-1759382"></a>

## boost::thread_v2::shared_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 296 · function

```
bool boost::thread_v2::shared_mutex::try_lock_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 296–313

```
299 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
300 Если (!gate1_.wait_until(lk, abs_time, boost::bind( &shared_mutex::no_writer, boost::ref(*this))))
303   Возвращает false
305 Обновляет state_ операцией |= с write_entered_
306 Если (!gate2_.wait_until(lk, abs_time, boost::bind( &shared_mutex::no_readers, boost::ref(*this))))
309   Обновляет state_ операцией &= с ~write_entered_
310   Возвращает false
312 Возвращает true
```

<a id="sym-1759383"></a>

## boost::thread_v2::shared_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 318 · function

```
bool boost::thread_v2::shared_mutex::timed_lock(T const & abs_or_rel_time)
```

AST · строки 318–334

```
320 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
321 Если (!gate1_.timed_wait(lk, abs_or_rel_time, boost::bind( &shared_mutex::no_writer, boost::ref(*this))))
324   Возвращает false
326 Обновляет state_ операцией |= с write_entered_
327 Если (!gate2_.timed_wait(lk, abs_or_rel_time, boost::bind( &shared_mutex::no_readers, boost::ref(*this))))
330   Обновляет state_ операцией &= с ~write_entered_
331   Возвращает false
333 Возвращает true
```

<a id="sym-1759384"></a>

## boost::thread_v2::shared_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 337 · function

```
void boost::thread_v2::shared_mutex::unlock()
```

AST · строки 337–346

```
339 Объявляет — boost::lock_guard<mutex_t> _(mut_);
340 Вызывает BOOST_ASSERT(one_writer())
341 Вызывает BOOST_ASSERT(no_readers())
342 Записывает в state_ значение 0
345 Вызывает gate1_.notify_all()
```

<a id="sym-1759385"></a>

## boost::thread_v2::shared_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 350 · function

```
void boost::thread_v2::shared_mutex::lock_shared()
```

AST · строки 350–357

```
352 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
353 Вызывает gate1_.wait(lk, boost::bind(&shared_mutex::no_writer_no_max_readers, boost::ref(*this)))
354 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
355 Обновляет state_ операцией &= с ~n_readers_
356 Обновляет state_ операцией |= с num_readers
```

<a id="sym-1759386"></a>

## boost::thread_v2::shared_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 359 · function

```
bool boost::thread_v2::shared_mutex::try_lock_shared()
```

AST · строки 359–370

```
361 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
362 Если (!no_writer_no_max_readers())
364   Возвращает false
366 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
367 Обновляет state_ операцией &= с ~n_readers_
368 Обновляет state_ операцией |= с num_readers
369 Возвращает true
```

<a id="sym-1759387"></a>

## boost::thread_v2::shared_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 374 · function

```
bool boost::thread_v2::shared_mutex::try_lock_shared_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 374–387

```
377 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
378 Если (!gate1_.wait_until(lk, abs_time, boost::bind( &shared_mutex::no_writer_no_max_readers, boost::ref(*this))))
381   Возвращает false
383 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
384 Обновляет state_ операцией &= с ~n_readers_
385 Обновляет state_ операцией |= с num_readers
386 Возвращает true
```

<a id="sym-1759388"></a>

## boost::thread_v2::shared_mutex::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 392 · function

```
bool boost::thread_v2::shared_mutex::timed_lock_shared(T const & abs_or_rel_time)
```

AST · строки 392–404

```
394 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
395 Если (!gate1_.timed_wait(lk, abs_or_rel_time, boost::bind( &shared_mutex::no_writer_no_max_readers, boost::ref(*this))))
398   Возвращает false
400 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
401 Обновляет state_ операцией &= с ~n_readers_
402 Обновляет state_ операцией |= с num_readers
403 Возвращает true
```

<a id="sym-1759389"></a>

## boost::thread_v2::shared_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 407 · function

```
void boost::thread_v2::shared_mutex::unlock_shared()
```

AST · строки 407–424

```
409 Объявляет — boost::lock_guard<mutex_t> _(mut_);
410 Вызывает BOOST_ASSERT(one_or_more_readers())
411 Объявляет — count_t num_readers = (state_ & n_readers_) - 1;
412 Обновляет state_ операцией &= с ~n_readers_
413 Обновляет state_ операцией |= с num_readers
414 Если (no_writer())
416   Если (num_readers == n_readers_ - 1)
417     Вызывает gate1_.notify_one()
419 Иначе
421   Если (num_readers == 0)
422     Вызывает gate2_.notify_one()
```

<a id="sym-1759390"></a>

## boost::thread_v2::upgrade_mutex::no_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 449 · function

```
bool boost::thread_v2::upgrade_mutex::no_writer() const
```

AST · строки 449–452

```
451 Возвращает (state_ & write_entered_) == 0
```

<a id="sym-1759391"></a>

## boost::thread_v2::upgrade_mutex::one_writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 454 · function

```
bool boost::thread_v2::upgrade_mutex::one_writer() const
```

AST · строки 454–457

```
456 Возвращает (state_ & write_entered_) != 0
```

<a id="sym-1759392"></a>

## boost::thread_v2::upgrade_mutex::no_writer_no_max_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 459 · function

```
bool boost::thread_v2::upgrade_mutex::no_writer_no_max_readers() const
```

AST · строки 459–463

```
461 Возвращает (state_ & write_entered_) == 0 && (state_ & n_readers_) != n_readers_
```

<a id="sym-1759393"></a>

## boost::thread_v2::upgrade_mutex::no_writer_no_upgrader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 465 · function

```
bool boost::thread_v2::upgrade_mutex::no_writer_no_upgrader() const
```

AST · строки 465–468

```
467 Возвращает (state_ & (write_entered_ | upgradable_entered_)) == 0
```

<a id="sym-1759394"></a>

## boost::thread_v2::upgrade_mutex::no_writer_no_upgrader_no_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 470 · function

```
bool boost::thread_v2::upgrade_mutex::no_writer_no_upgrader_no_readers() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда 0.

AST · строки 470–475

```
474 Возвращает state_ == 0
```

<a id="sym-1759395"></a>

## boost::thread_v2::upgrade_mutex::no_writer_no_upgrader_one_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 477 · function

```
bool boost::thread_v2::upgrade_mutex::no_writer_no_upgrader_one_reader() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда 1.

AST · строки 477–482

```
481 Возвращает state_ == 1
```

<a id="sym-1759396"></a>

## boost::thread_v2::upgrade_mutex::no_writer_no_upgrader_no_max_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 484 · function

```
bool boost::thread_v2::upgrade_mutex::no_writer_no_upgrader_no_max_readers() const
```

AST · строки 484–488

```
486 Возвращает (state_ & (write_entered_ | upgradable_entered_)) == 0 && (state_ & n_readers_) != n_readers_
```

<a id="sym-1759397"></a>

## boost::thread_v2::upgrade_mutex::no_upgrader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 490 · function

```
bool boost::thread_v2::upgrade_mutex::no_upgrader() const
```

AST · строки 490–493

```
492 Возвращает (state_ & upgradable_entered_) == 0
```

<a id="sym-1759398"></a>

## boost::thread_v2::upgrade_mutex::one_upgrader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 495 · function

```
bool boost::thread_v2::upgrade_mutex::one_upgrader() const
```

AST · строки 495–498

```
497 Возвращает (state_ & upgradable_entered_) != 0
```

<a id="sym-1759399"></a>

## boost::thread_v2::upgrade_mutex::no_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 500 · function

```
bool boost::thread_v2::upgrade_mutex::no_readers() const
```

AST · строки 500–503

```
502 Возвращает (state_ & n_readers_) == 0
```

<a id="sym-1759400"></a>

## boost::thread_v2::upgrade_mutex::one_reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 505 · function

```
bool boost::thread_v2::upgrade_mutex::one_reader() const
```

AST · строки 505–508

```
507 Возвращает (state_ & n_readers_) == 1
```

<a id="sym-1759401"></a>

## boost::thread_v2::upgrade_mutex::one_or_more_readers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 510 · function

```
bool boost::thread_v2::upgrade_mutex::one_or_more_readers() const
```

AST · строки 510–513

```
512 Возвращает (state_ & n_readers_) > 0
```

<a id="sym-1759402"></a>

## boost::thread_v2::upgrade_mutex::upgrade_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 515 · prototype

```
boost::thread_v2::upgrade_mutex::upgrade_mutex(const upgrade_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759403"></a>

## boost::thread_v2::upgrade_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 516 · prototype

```
upgrade_mutex & boost::thread_v2::upgrade_mutex::operator =(const upgrade_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759404"></a>

## boost::thread_v2::upgrade_mutex::upgrade_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 519 · prototype

```
boost::thread_v2::upgrade_mutex::upgrade_mutex()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759437)

<a id="sym-1759405"></a>

## boost::thread_v2::upgrade_mutex::~upgrade_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 520 · prototype

```
boost::thread_v2::upgrade_mutex::~upgrade_mutex()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759438)

<a id="sym-1759406"></a>

## boost::thread_v2::upgrade_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 524 · prototype

```
void boost::thread_v2::upgrade_mutex::lock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759439)

<a id="sym-1759407"></a>

## boost::thread_v2::upgrade_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 525 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759440)

<a id="sym-1759408"></a>

## boost::thread_v2::upgrade_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 528 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock_for(const boost::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 528–531

```
530 Возвращает try_lock_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759409"></a>

## boost::thread_v2::upgrade_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 533 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_lock_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759441)

<a id="sym-1759410"></a>

## boost::thread_v2::upgrade_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 538 · prototype

```
bool boost::thread_v2::upgrade_mutex::timed_lock(T const & abs_or_rel_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759442)

<a id="sym-1759411"></a>

## boost::thread_v2::upgrade_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 540 · prototype

```
void boost::thread_v2::upgrade_mutex::unlock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759443)

<a id="sym-1759412"></a>

## boost::thread_v2::upgrade_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 544 · prototype

```
void boost::thread_v2::upgrade_mutex::lock_shared()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759444)

<a id="sym-1759413"></a>

## boost::thread_v2::upgrade_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 545 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_lock_shared()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759445)

<a id="sym-1759414"></a>

## boost::thread_v2::upgrade_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 548 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock_shared_for(const boost::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 548–551

```
550 Возвращает try_lock_shared_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759415"></a>

## boost::thread_v2::upgrade_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 553 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_lock_shared_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759446)

<a id="sym-1759416"></a>

## boost::thread_v2::upgrade_mutex::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 558 · prototype

```
bool boost::thread_v2::upgrade_mutex::timed_lock_shared(T const & abs_or_rel_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759447)

<a id="sym-1759417"></a>

## boost::thread_v2::upgrade_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 560 · prototype

```
void boost::thread_v2::upgrade_mutex::unlock_shared()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759448)

<a id="sym-1759418"></a>

## boost::thread_v2::upgrade_mutex::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 564 · prototype

```
void boost::thread_v2::upgrade_mutex::lock_upgrade()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759449)

<a id="sym-1759419"></a>

## boost::thread_v2::upgrade_mutex::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 565 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_lock_upgrade()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759450)

<a id="sym-1759420"></a>

## boost::thread_v2::upgrade_mutex::try_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 568 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock_upgrade_for(const boost::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 568–572

```
571 Возвращает try_lock_upgrade_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759421"></a>

## boost::thread_v2::upgrade_mutex::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 574 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_lock_upgrade_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759451)

<a id="sym-1759422"></a>

## boost::thread_v2::upgrade_mutex::timed_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 579 · prototype

```
bool boost::thread_v2::upgrade_mutex::timed_lock_upgrade(T const & abs_or_rel_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759452)

<a id="sym-1759423"></a>

## boost::thread_v2::upgrade_mutex::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 581 · prototype

```
void boost::thread_v2::upgrade_mutex::unlock_upgrade()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759453)

<a id="sym-1759424"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 587 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759454)

Комментарий исходника

```
bool unlock_shared_and_lock(); // can cause a deadlock if used
```

<a id="sym-1759425"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 590 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_for(const boost::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 590–594

```
593 Возвращает try_unlock_shared_and_lock_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759426"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 596 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759455)

<a id="sym-1759427"></a>

## boost::thread_v2::upgrade_mutex::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 600 · prototype

```
void boost::thread_v2::upgrade_mutex::unlock_and_lock_shared()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759456)

<a id="sym-1759428"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 606 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759457)

Комментарий исходника

```
bool unlock_shared_and_lock_upgrade(); // can cause a deadlock if used
```

<a id="sym-1759429"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 609 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade_for(const boost::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 609–613

```
612 Возвращает try_unlock_shared_and_lock_upgrade_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759430"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 615 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759458)

<a id="sym-1759431"></a>

## boost::thread_v2::upgrade_mutex::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 619 · prototype

```
void boost::thread_v2::upgrade_mutex::unlock_upgrade_and_lock_shared()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759459)

<a id="sym-1759432"></a>

## boost::thread_v2::upgrade_mutex::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 623 · prototype

```
void boost::thread_v2::upgrade_mutex::unlock_upgrade_and_lock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759460)

<a id="sym-1759433"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 624 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759461)

<a id="sym-1759434"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 627 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock_for(const boost::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 627–631

```
630 Возвращает try_unlock_upgrade_and_lock_until(chrono::steady_clock::now() + rel_time)
```

<a id="sym-1759435"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 633 · prototype

```
bool boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759462)

<a id="sym-1759436"></a>

## boost::thread_v2::upgrade_mutex::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 636 · prototype

```
void boost::thread_v2::upgrade_mutex::unlock_and_lock_upgrade()
```

[Разбор связанной реализации](symbols-1760.md#sym-1759463)

<a id="sym-1759437"></a>

## boost::thread_v2::upgrade_mutex::upgrade_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 639 · function

```
boost::thread_v2::upgrade_mutex::upgrade_mutex()
```

AST · строки 639–644

```
640 Инициализирует — : gate1_(), gate2_(), state_(0)
643 Пустое тело функции.
```

<a id="sym-1759438"></a>

## boost::thread_v2::upgrade_mutex::~upgrade_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 646 · function

```
boost::thread_v2::upgrade_mutex::~upgrade_mutex()
```

AST · строки 646–649

```
648 Объявляет — boost::lock_guard<mutex_t> _(mut_);
```

<a id="sym-1759439"></a>

## boost::thread_v2::upgrade_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 653 · function

```
void boost::thread_v2::upgrade_mutex::lock()
```

AST · строки 653–659

```
655 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
656 Вызывает gate1_.wait(lk, boost::bind(&upgrade_mutex::no_writer_no_upgrader, boost::ref(*this)))
657 Обновляет state_ операцией |= с write_entered_
658 Вызывает gate2_.wait(lk, boost::bind(&upgrade_mutex::no_readers, boost::ref(*this)))
```

<a id="sym-1759440"></a>

## boost::thread_v2::upgrade_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 661 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock()
```

AST · строки 661–670

```
663 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
664 Если (!no_writer_no_upgrader_no_readers())
666   Возвращает false
668 Записывает в state_ значение write_entered_
669 Возвращает true
```

<a id="sym-1759441"></a>

## boost::thread_v2::upgrade_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 674 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 674–691

```
677 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
678 Если (!gate1_.wait_until(lk, abs_time, boost::bind( &upgrade_mutex::no_writer_no_upgrader, boost::ref(*this))))
681   Возвращает false
683 Обновляет state_ операцией |= с write_entered_
684 Если (!gate2_.wait_until(lk, abs_time, boost::bind( &upgrade_mutex::no_readers, boost::ref(*this))))
687   Обновляет state_ операцией &= с ~write_entered_
688   Возвращает false
690 Возвращает true
```

<a id="sym-1759442"></a>

## boost::thread_v2::upgrade_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 696 · function

```
bool boost::thread_v2::upgrade_mutex::timed_lock(T const & abs_or_rel_time)
```

AST · строки 696–712

```
698 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
699 Если (!gate1_.timed_wait(lk, abs_or_rel_time, boost::bind( &upgrade_mutex::no_writer_no_upgrader, boost::ref(*this))))
702   Возвращает false
704 Обновляет state_ операцией |= с write_entered_
705 Если (!gate2_.timed_wait(lk, abs_or_rel_time, boost::bind( &upgrade_mutex::no_readers, boost::ref(*this))))
708   Обновляет state_ операцией &= с ~write_entered_
709   Возвращает false
711 Возвращает true
```

<a id="sym-1759443"></a>

## boost::thread_v2::upgrade_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 715 · function

```
void boost::thread_v2::upgrade_mutex::unlock()
```

AST · строки 715–725

```
717 Объявляет — boost::lock_guard<mutex_t> _(mut_);
718 Вызывает BOOST_ASSERT(one_writer())
719 Вызывает BOOST_ASSERT(no_upgrader())
720 Вызывает BOOST_ASSERT(no_readers())
721 Записывает в state_ значение 0
724 Вызывает gate1_.notify_all()
```

<a id="sym-1759444"></a>

## boost::thread_v2::upgrade_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 729 · function

```
void boost::thread_v2::upgrade_mutex::lock_shared()
```

AST · строки 729–736

```
731 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
732 Вызывает gate1_.wait(lk, boost::bind(&upgrade_mutex::no_writer_no_max_readers, boost::ref(*this)))
733 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
734 Обновляет state_ операцией &= с ~n_readers_
735 Обновляет state_ операцией |= с num_readers
```

<a id="sym-1759445"></a>

## boost::thread_v2::upgrade_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 738 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock_shared()
```

AST · строки 738–749

```
740 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
741 Если (!no_writer_no_max_readers())
743   Возвращает false
745 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
746 Обновляет state_ операцией &= с ~n_readers_
747 Обновляет state_ операцией |= с num_readers
748 Возвращает true
```

<a id="sym-1759446"></a>

## boost::thread_v2::upgrade_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 753 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock_shared_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 753–766

```
756 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
757 Если (!gate1_.wait_until(lk, abs_time, boost::bind( &upgrade_mutex::no_writer_no_max_readers, boost::ref(*this))))
760   Возвращает false
762 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
763 Обновляет state_ операцией &= с ~n_readers_
764 Обновляет state_ операцией |= с num_readers
765 Возвращает true
```

<a id="sym-1759447"></a>

## boost::thread_v2::upgrade_mutex::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 771 · function

```
bool boost::thread_v2::upgrade_mutex::timed_lock_shared(T const & abs_or_rel_time)
```

AST · строки 771–783

```
773 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
774 Если (!gate1_.timed_wait(lk, abs_or_rel_time, boost::bind( &upgrade_mutex::no_writer_no_max_readers, boost::ref(*this))))
777   Возвращает false
779 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
780 Обновляет state_ операцией &= с ~n_readers_
781 Обновляет state_ операцией |= с num_readers
782 Возвращает true
```

<a id="sym-1759448"></a>

## boost::thread_v2::upgrade_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 786 · function

```
void boost::thread_v2::upgrade_mutex::unlock_shared()
```

AST · строки 786–803

```
788 Объявляет — boost::lock_guard<mutex_t> _(mut_);
789 Вызывает BOOST_ASSERT(one_or_more_readers())
790 Объявляет — count_t num_readers = (state_ & n_readers_) - 1;
791 Обновляет state_ операцией &= с ~n_readers_
792 Обновляет state_ операцией |= с num_readers
793 Если (no_writer())
795   Если (num_readers == n_readers_ - 1)
796     Вызывает gate1_.notify_one()
798 Иначе
800   Если (num_readers == 0)
801     Вызывает gate2_.notify_one()
```

<a id="sym-1759449"></a>

## boost::thread_v2::upgrade_mutex::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 807 · function

```
void boost::thread_v2::upgrade_mutex::lock_upgrade()
```

AST · строки 807–814

```
809 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
810 Вызывает gate1_.wait(lk, boost::bind(&upgrade_mutex::no_writer_no_upgrader_no_max_readers, boost::ref(*this)))
811 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
812 Обновляет state_ операцией &= с ~n_readers_
813 Обновляет state_ операцией |= с upgradable_entered_ | num_readers
```

<a id="sym-1759450"></a>

## boost::thread_v2::upgrade_mutex::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 816 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock_upgrade()
```

AST · строки 816–827

```
818 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
819 Если (!no_writer_no_upgrader_no_max_readers())
821   Возвращает false
823 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
824 Обновляет state_ операцией &= с ~n_readers_
825 Обновляет state_ операцией |= с upgradable_entered_ | num_readers
826 Возвращает true
```

<a id="sym-1759451"></a>

## boost::thread_v2::upgrade_mutex::try_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 831 · function

```
bool boost::thread_v2::upgrade_mutex::try_lock_upgrade_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 831–844

```
834 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
835 Если (!gate1_.wait_until(lk, abs_time, boost::bind( &upgrade_mutex::no_writer_no_upgrader_no_max_readers, boost::ref(*this))))
838   Возвращает false
840 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
841 Обновляет state_ операцией &= с ~n_readers_
842 Обновляет state_ операцией |= с upgradable_entered_ | num_readers
843 Возвращает true
```

<a id="sym-1759452"></a>

## boost::thread_v2::upgrade_mutex::timed_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 849 · function

```
bool boost::thread_v2::upgrade_mutex::timed_lock_upgrade(T const & abs_or_rel_time)
```

AST · строки 849–861

```
851 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
852 Если (!gate1_.timed_wait(lk, abs_or_rel_time, boost::bind( &upgrade_mutex::no_writer_no_upgrader_no_max_readers, boost::ref(*this))))
855   Возвращает false
857 Объявляет — count_t num_readers = (state_ & n_readers_) + 1;
858 Обновляет state_ операцией &= с ~n_readers_
859 Обновляет state_ операцией |= с upgradable_entered_ | num_readers
860 Возвращает true
```

<a id="sym-1759453"></a>

## boost::thread_v2::upgrade_mutex::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 864 · function

```
void boost::thread_v2::upgrade_mutex::unlock_upgrade()
```

AST · строки 864–876

```
866 Объявляет — boost::lock_guard<mutex_t> _(mut_);
867 Вызывает BOOST_ASSERT(no_writer())
868 Вызывает BOOST_ASSERT(one_upgrader())
869 Вызывает BOOST_ASSERT(one_or_more_readers())
870 Объявляет — count_t num_readers = (state_ & n_readers_) - 1;
871 Обновляет state_ операцией &= с ~(upgradable_entered_ | n_readers_)
872 Обновляет state_ операцией |= с num_readers
875 Вызывает gate1_.notify_all()
```

<a id="sym-1759454"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 881 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock()
```

AST · строки 881–891

```
883 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
884 Вызывает BOOST_ASSERT(one_or_more_readers())
885 Если (!no_writer_no_upgrader_one_reader())
887   Возвращает false
889 Записывает в state_ значение write_entered_
890 Возвращает true
```

<a id="sym-1759455"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 895 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 895–917

```
898 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
899 Вызывает BOOST_ASSERT(one_or_more_readers())
900 Если (!gate1_.wait_until(lk, abs_time, boost::bind( &upgrade_mutex::no_writer_no_upgrader, boost::ref(*this))))
903   Возвращает false
905 Объявляет — count_t num_readers = (state_ & n_readers_) - 1;
906 Обновляет state_ операцией &= с ~n_readers_
907 Обновляет state_ операцией |= с (write_entered_ | num_readers)
908 Если (!gate2_.wait_until(lk, abs_time, boost::bind( &upgrade_mutex::no_readers, boost::ref(*this))))
911   Операция — ++num_readers
912   Обновляет state_ операцией &= с ~(write_entered_ | n_readers_)
913   Обновляет state_ операцией |= с num_readers
914   Возвращает false
916 Возвращает true
```

<a id="sym-1759456"></a>

## boost::thread_v2::upgrade_mutex::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 921 · function

```
void boost::thread_v2::upgrade_mutex::unlock_and_lock_shared()
```

AST · строки 921–931

```
923 Объявляет — boost::lock_guard<mutex_t> _(mut_);
924 Вызывает BOOST_ASSERT(one_writer())
925 Вызывает BOOST_ASSERT(no_upgrader())
926 Вызывает BOOST_ASSERT(no_readers())
927 Записывает в state_ значение 1
930 Вызывает gate1_.notify_all()
```

<a id="sym-1759457"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 936 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade()
```

AST · строки 936–946

```
938 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
939 Вызывает BOOST_ASSERT(one_or_more_readers())
940 Если (!no_writer_no_upgrader())
942   Возвращает false
944 Обновляет state_ операцией |= с upgradable_entered_
945 Возвращает true
```

<a id="sym-1759458"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 950 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_shared_and_lock_upgrade_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 950–962

```
953 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
954 Вызывает BOOST_ASSERT(one_or_more_readers())
955 Если (!gate1_.wait_until(lk, abs_time, boost::bind( &upgrade_mutex::no_writer_no_upgrader, boost::ref(*this))))
958   Возвращает false
960 Обновляет state_ операцией |= с upgradable_entered_
961 Возвращает true
```

<a id="sym-1759459"></a>

## boost::thread_v2::upgrade_mutex::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 966 · function

```
void boost::thread_v2::upgrade_mutex::unlock_upgrade_and_lock_shared()
```

AST · строки 966–977

```
968 Объявляет — boost::lock_guard<mutex_t> _(mut_);
969 Вызывает BOOST_ASSERT(no_writer())
970 Вызывает BOOST_ASSERT(one_upgrader())
971 Вызывает BOOST_ASSERT(one_or_more_readers())
972 Обновляет state_ операцией &= с ~upgradable_entered_
976 Вызывает gate1_.notify_all()
```

<a id="sym-1759460"></a>

## boost::thread_v2::upgrade_mutex::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 981 · function

```
void boost::thread_v2::upgrade_mutex::unlock_upgrade_and_lock()
```

AST · строки 981–991

```
983 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
984 Вызывает BOOST_ASSERT(no_writer())
985 Вызывает BOOST_ASSERT(one_upgrader())
986 Вызывает BOOST_ASSERT(one_or_more_readers())
987 Объявляет — count_t num_readers = (state_ & n_readers_) - 1;
988 Обновляет state_ операцией &= с ~(upgradable_entered_ | n_readers_)
989 Обновляет state_ операцией |= с write_entered_ | num_readers
990 Вызывает gate2_.wait(lk, boost::bind(&upgrade_mutex::no_readers, boost::ref(*this)))
```

<a id="sym-1759461"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 993 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock()
```

AST · строки 993–1005

```
995 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
996 Вызывает BOOST_ASSERT(no_writer())
997 Вызывает BOOST_ASSERT(one_upgrader())
998 Вызывает BOOST_ASSERT(one_or_more_readers())
999 Если (!one_reader())
1001   Возвращает false
1003 Записывает в state_ значение write_entered_
1004 Возвращает true
```

<a id="sym-1759462"></a>

## boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 1009 · function

```
bool boost::thread_v2::upgrade_mutex::try_unlock_upgrade_and_lock_until(const boost::chrono::time_point<Clock,Duration> & abs_time)
```

AST · строки 1009–1028

```
1012 Объявляет — boost::unique_lock<mutex_t> lk(mut_);
1013 Вызывает BOOST_ASSERT(no_writer())
1014 Вызывает BOOST_ASSERT(one_upgrader())
1015 Вызывает BOOST_ASSERT(one_or_more_readers())
1016 Объявляет — count_t num_readers = (state_ & n_readers_) - 1;
1017 Обновляет state_ операцией &= с ~(upgradable_entered_ | n_readers_)
1018 Обновляет state_ операцией |= с (write_entered_ | num_readers)
1019 Если (!gate2_.wait_until(lk, abs_time, boost::bind( &upgrade_mutex::no_readers, boost::ref(*this))))
1022   Операция — ++num_readers
1023   Обновляет state_ операцией &= с ~(write_entered_ | n_readers_)
1024   Обновляет state_ операцией |= с (upgradable_entered_ | num_readers)
1025   Возвращает false
1027 Возвращает true
```

<a id="sym-1759463"></a>

## boost::thread_v2::upgrade_mutex::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/v2/shared_mutex.hpp, строка 1031 · function

```
void boost::thread_v2::upgrade_mutex::unlock_and_lock_upgrade()
```

AST · строки 1031–1041

```
1033 Объявляет — boost::lock_guard<mutex_t> _(mut_);
1034 Вызывает BOOST_ASSERT(one_writer())
1035 Вызывает BOOST_ASSERT(no_upgrader())
1036 Вызывает BOOST_ASSERT(no_readers())
1037 Записывает в state_ значение upgradable_entered_ | 1
1040 Вызывает gate1_.notify_all()
```

<a id="sym-1759464"></a>

## boost::detail::basic_recursive_mutex_impl::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 33 · function

```
void boost::detail::basic_recursive_mutex_impl::initialize()
```

AST · строки 33–38

```
35 Записывает в recursion_count значение 0
36 Записывает в locking_thread_id значение 0
37 Вызывает mutex.initialize()
```

<a id="sym-1759465"></a>

## boost::detail::basic_recursive_mutex_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 40 · function

```
void boost::detail::basic_recursive_mutex_impl::destroy()
```

Передаёт управление mutex.destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает mutex.destroy()
```

<a id="sym-1759466"></a>

## boost::detail::basic_recursive_mutex_impl::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 45 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_lock()
```

Границы Ctags · строки 45–49

```
47 Объявляет — long const current_thread_id=boost::winapi::GetCurrentThreadId();
48 Возвращает try_recursive_lock(current_thread_id) || try_basic_lock(current_thread_id)
```

<a id="sym-1759467"></a>

## boost::detail::basic_recursive_mutex_impl::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 51 · function

```
void boost::detail::basic_recursive_mutex_impl::lock()
```

AST · строки 51–60

```
53 Объявляет — long const current_thread_id=boost::winapi::GetCurrentThreadId();
54 Если (!try_recursive_lock(current_thread_id))
56   Вызывает mutex.lock()
57   Вызывает BOOST_INTERLOCKED_EXCHANGE(&locking_thread_id,current_thread_id)
58   Записывает в recursion_count значение 1
```

<a id="sym-1759468"></a>

## boost::detail::basic_recursive_mutex_impl::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 62 · function

```
bool boost::detail::basic_recursive_mutex_impl::timed_lock(::boost::system_time const & target)
```

AST · строки 62–66

```
64 Объявляет — long const current_thread_id=boost::winapi::GetCurrentThreadId();
65 Возвращает try_recursive_lock(current_thread_id) || try_timed_lock(current_thread_id,target)
```

<a id="sym-1759469"></a>

## boost::detail::basic_recursive_mutex_impl::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 68 · function

```
bool boost::detail::basic_recursive_mutex_impl::timed_lock(Duration const & target)
```

AST · строки 68–72

```
70 Объявляет — long const current_thread_id=boost::winapi::GetCurrentThreadId();
71 Возвращает try_recursive_lock(current_thread_id) || try_timed_lock(current_thread_id,target)
```

<a id="sym-1759470"></a>

## boost::detail::basic_recursive_mutex_impl::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 77 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 77–81

```
79 Объявляет — long const current_thread_id=boost::winapi::GetCurrentThreadId();
80 Возвращает try_recursive_lock(current_thread_id) || try_timed_lock_for(current_thread_id,rel_time)
```

<a id="sym-1759471"></a>

## boost::detail::basic_recursive_mutex_impl::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 83 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_lock_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 83–87

```
85 Объявляет — long const current_thread_id=boost::winapi::GetCurrentThreadId();
86 Возвращает try_recursive_lock(current_thread_id) || try_timed_lock_until(current_thread_id,t)
```

<a id="sym-1759472"></a>

## boost::detail::basic_recursive_mutex_impl::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 89 · function

```
void boost::detail::basic_recursive_mutex_impl::unlock()
```

AST · строки 89–96

```
91 Если (!--recursion_count)
93   Вызывает BOOST_INTERLOCKED_EXCHANGE(&locking_thread_id,0)
94   Вызывает mutex.unlock()
```

<a id="sym-1759473"></a>

## boost::detail::basic_recursive_mutex_impl::try_recursive_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 99 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_recursive_lock(long current_thread_id)
```

AST · строки 99–107

```
101 Если (::boost::detail::interlocked_read_acquire(&locking_thread_id)==current_thread_id)
103   Операция — ++recursion_count
104   Возвращает true
106 Возвращает false
```

<a id="sym-1759474"></a>

## boost::detail::basic_recursive_mutex_impl::try_basic_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 109 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_basic_lock(long current_thread_id)
```

AST · строки 109–118

```
111 Если (mutex.try_lock())
113   Вызывает BOOST_INTERLOCKED_EXCHANGE(&locking_thread_id,current_thread_id)
114   Записывает в recursion_count значение 1
115   Возвращает true
117 Возвращает false
```

<a id="sym-1759475"></a>

## boost::detail::basic_recursive_mutex_impl::try_timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 121 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_timed_lock(long current_thread_id,::boost::system_time const & target)
```

AST · строки 121–130

```
123 Если (mutex.timed_lock(target))
125   Вызывает BOOST_INTERLOCKED_EXCHANGE(&locking_thread_id,current_thread_id)
126   Записывает в recursion_count значение 1
127   Возвращает true
129 Возвращает false
```

<a id="sym-1759476"></a>

## boost::detail::basic_recursive_mutex_impl::try_timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 132 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_timed_lock(long current_thread_id,Duration const & target)
```

AST · строки 132–141

```
134 Если (mutex.timed_lock(target))
136   Вызывает BOOST_INTERLOCKED_EXCHANGE(&locking_thread_id,current_thread_id)
137   Записывает в recursion_count значение 1
138   Возвращает true
140 Возвращает false
```

<a id="sym-1759477"></a>

## boost::detail::basic_recursive_mutex_impl::try_timed_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 144 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_timed_lock_until(long current_thread_id,TP const & target)
```

AST · строки 144–153

```
146 Если (mutex.try_lock_until(target))
148   Вызывает BOOST_INTERLOCKED_EXCHANGE(&locking_thread_id,current_thread_id)
149   Записывает в recursion_count значение 1
150   Возвращает true
152 Возвращает false
```

<a id="sym-1759478"></a>

## boost::detail::basic_recursive_mutex_impl::try_timed_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_recursive_mutex.hpp, строка 155 · function

```
bool boost::detail::basic_recursive_mutex_impl::try_timed_lock_for(long current_thread_id,D const & target)
```

AST · строки 155–164

```
157 Если (mutex.try_lock_for(target))
159   Вызывает BOOST_INTERLOCKED_EXCHANGE(&locking_thread_id,current_thread_id)
160   Записывает в recursion_count значение 1
161   Возвращает true
163 Возвращает false
```

<a id="sym-1759479"></a>

## boost::detail::basic_timed_mutex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 35 · prototype

```
boost::detail::basic_timed_mutex::BOOST_STATIC_CONSTANT(unsigned char,lock_flag_bit=31)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759480"></a>

## boost::detail::basic_timed_mutex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 36 · prototype

```
boost::detail::basic_timed_mutex::BOOST_STATIC_CONSTANT(unsigned char,event_set_flag_bit=30)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759481"></a>

## boost::detail::basic_timed_mutex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 37 · prototype

```
boost::detail::basic_timed_mutex::BOOST_STATIC_CONSTANT(long,lock_flag_value=1<<lock_flag_bit)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759482"></a>

## boost::detail::basic_timed_mutex::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 38 · prototype

```
boost::detail::basic_timed_mutex::BOOST_STATIC_CONSTANT(long,event_set_flag_value=1<<event_set_flag_bit)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1759483"></a>

## boost::detail::basic_timed_mutex::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 42 · function

```
void boost::detail::basic_timed_mutex::initialize()
```

AST · строки 42–46

```
44 Записывает в active_count значение 0
45 Записывает в event значение 0
```

<a id="sym-1759484"></a>

## boost::detail::basic_timed_mutex::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 48 · function

```
void boost::detail::basic_timed_mutex::destroy()
```

AST · строки 48–62

```
50 Ветка препроцессора — #ifdef BOOST_MSVC
51   Операция — #pragma warning(push)
52   Операция — #pragma warning(disable:4312)
54 Объявляет — void* const old_event=BOOST_INTERLOCKED_EXCHANGE_POINTER(&event,0);
55 Ветка препроцессора — #ifdef BOOST_MSVC
56   Операция — #pragma warning(pop)
58 Если (old_event)
60   Вызывает winapi::CloseHandle(old_event)
```

<a id="sym-1759485"></a>

## boost::detail::basic_timed_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 65 · function

```
bool boost::detail::basic_timed_mutex::try_lock()
```

Границы Ctags · строки 65–68

```
67 Возвращает !win32::interlocked_bit_test_and_set(&active_count,lock_flag_bit)
```

<a id="sym-1759486"></a>

## boost::detail::basic_timed_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 70 · function

```
void boost::detail::basic_timed_mutex::lock()
```

Границы Ctags · строки 70–92

```
72 Если (try_lock())
74   Завершает вызов без значения
76 Объявляет — long old_count=active_count;
77 Вызывает mark_waiting_and_try_lock(old_count)
79 Если (old_count&lock_flag_value)
81   Объявляет — void* const sem=get_event();
83   Тело цикла — do
85     Если (winapi::WaitForSingleObjectEx(sem,::boost::detail::win32::infinite,0)==0)
87       Вызывает clear_waiting_and_try_lock(old_count)
83   Условие продолжения — (old_count&lock_flag_value)
```

<a id="sym-1759487"></a>

## boost::detail::basic_timed_mutex::mark_waiting_and_try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 96 · function

```
void boost::detail::basic_timed_mutex::mark_waiting_and_try_lock(long & old_count)
```

Границы Ctags · строки 96–114

```
98 Цикл — for(;;)
100   Объявляет — bool const was_locked=(old_count&lock_flag_value) ? true : false;
101   Объявляет — long const new_count=was_locked?(old_count+1):(old_count|lock_flag_value);
102   Объявляет — long const current=BOOST_INTERLOCKED_COMPARE_EXCHANGE(&active_count,new_count,old_count);
103   Если (current==old_count)
105     Если (was_locked)
106       Записывает в old_count значение new_count
110     Выходит из ближайшего цикла или switch — break;
112   Записывает в old_count значение current
```

<a id="sym-1759488"></a>

## boost::detail::basic_timed_mutex::clear_waiting_and_try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 120 · function

```
void boost::detail::basic_timed_mutex::clear_waiting_and_try_lock(long & old_count)
```

Границы Ctags · строки 120–140

```
122 Обновляет old_count операцией &= с ~lock_flag_value
123 Обновляет old_count операцией |= с event_set_flag_value
124 Цикл — for(;;)
126   Объявляет — long const new_count=((old_count&lock_flag_value)?old_count:((old_count-1)|lock_flag_value))&~event_set_flag_value;
127   Объявляет — long const current=BOOST_INTERLOCKED_COMPARE_EXCHANGE(&active_count,new_count,old_count);
128   Если (current==old_count)
136     Выходит из ближайшего цикла или switch — break;
138   Записывает в old_count значение current
```

<a id="sym-1759489"></a>

## boost::detail::basic_timed_mutex::getMs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 143 · function

```
unsigned long boost::detail::basic_timed_mutex::getMs(detail::platform_duration const & d)
```

AST · строки 143–146

```
145 Возвращает static_cast<unsigned long>(d.getMs())
```

<a id="sym-1759490"></a>

## boost::detail::basic_timed_mutex::getMs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 149 · function

```
unsigned long boost::detail::basic_timed_mutex::getMs(Duration const & d)
```

AST · строки 149–152

```
151 Возвращает static_cast<unsigned long>(chrono::ceil<chrono::milliseconds>(d).count())
```

<a id="sym-1759491"></a>

## boost::detail::basic_timed_mutex::do_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 155 · function

```
bool boost::detail::basic_timed_mutex::do_lock_until(Timepoint const & t,Duration const & max)
```

Границы Ctags · строки 155–193

```
157 Если (try_lock())
159   Возвращает true
162 Объявляет — long old_count=active_count;
163 Вызывает mark_waiting_and_try_lock(old_count)
165 Если (old_count&lock_flag_value)
167   Объявляет — void* const sem=get_event();
173   Тело цикла — do
175     Объявляет — Duration d(t - Clock::now());
176     Если (d <= Duration::zero())
178       Вызывает BOOST_INTERLOCKED_DECREMENT(&active_count)
179       Возвращает false
181     Если (max != Duration::zero())
183       Записывает в d значение (std::min)(d, max)
185     Если (winapi::WaitForSingleObjectEx(sem,getMs(d),0)==0)
187       Вызывает clear_waiting_and_try_lock(old_count)
173   Условие продолжения — (old_count&lock_flag_value)
192 Возвращает true
```

<a id="sym-1759492"></a>

## boost::detail::basic_timed_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 197 · function

```
bool boost::detail::basic_timed_mutex::timed_lock(::boost::system_time const & wait_until)
```

AST · строки 197–201

```
199 Объявляет — const detail::real_platform_timepoint t(wait_until);
200 Возвращает do_lock_until<detail::real_platform_clock>(t, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
```

<a id="sym-1759493"></a>

## boost::detail::basic_timed_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 204 · function

```
bool boost::detail::basic_timed_mutex::timed_lock(Duration const & timeout)
```

AST · строки 204–209

```
206 Объявляет — const detail::mono_platform_timepoint t(detail::mono_platform_clock::now() + detail::platform_duration(timeout));
208 Возвращает do_lock_until<detail::mono_platform_clock>(t, detail::platform_duration::zero())
```

<a id="sym-1759494"></a>

## boost::detail::basic_timed_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 211 · function

```
bool boost::detail::basic_timed_mutex::timed_lock(boost::xtime const & timeout)
```

AST · строки 211–214

```
213 Возвращает timed_lock(boost::system_time(timeout))
```

<a id="sym-1759495"></a>

## boost::detail::basic_timed_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 218 · function

```
bool boost::detail::basic_timed_mutex::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 218–225

```
220 Объявляет — const chrono::steady_clock::time_point t(chrono::steady_clock::now() + rel_time);
221 Операция — typedef typename chrono::duration<Rep, Period> Duration;
222 Операция — typedef typename common_type<Duration, typename chrono::steady_clock::duration>::type common_duration;
224 Возвращает do_lock_until<chrono::steady_clock>(t, common_duration::zero())
```

<a id="sym-1759496"></a>

## boost::detail::basic_timed_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 227 · function

```
bool boost::detail::basic_timed_mutex::try_lock_until(const chrono::time_point<chrono::steady_clock,Duration> & t)
```

AST · строки 227–232

```
229 Операция — typedef typename common_type<Duration, typename chrono::steady_clock::duration>::type common_duration;
231 Возвращает do_lock_until<chrono::steady_clock>(t, common_duration::zero())
```

<a id="sym-1759497"></a>

## boost::detail::basic_timed_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 234 · function

```
bool boost::detail::basic_timed_mutex::try_lock_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 234–238

```
236 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
237 Возвращает do_lock_until<Clock>(t, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
```

<a id="sym-1759498"></a>

## boost::detail::basic_timed_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 241 · function

```
void boost::detail::basic_timed_mutex::unlock()
```

Границы Ctags · строки 241–254

```
244 Объявляет — long const old_count=BOOST_INTERLOCKED_EXCHANGE_ADD(&active_count,lock_flag_value);
247 Если (!(old_count&event_set_flag_value) && (old_count>lock_flag_value))
249   Если (!win32::interlocked_bit_test_and_set(&active_count,event_set_flag_bit))
251     Вызывает winapi::SetEvent(get_event())
```

<a id="sym-1759499"></a>

## boost::detail::basic_timed_mutex::get_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/basic_timed_mutex.hpp, строка 259 · function

```
void * boost::detail::basic_timed_mutex::get_event()
```

AST · строки 259–286

```
261 Объявляет — void* current_event=::boost::detail::interlocked_read_acquire(&event);
263 Если (!current_event)
265   Объявляет — void* const new_event=win32::create_anonymous_event(win32::auto_reset_event,win32::event_initially_reset);
266   Ветка препроцессора — #ifdef BOOST_MSVC
267     Операция — #pragma warning(push)
268     Операция — #pragma warning(disable:4311)
269     Операция — #pragma warning(disable:4312)
271   Объявляет — void* const old_event=BOOST_INTERLOCKED_COMPARE_EXCHANGE_POINTER(&event,new_event,0);
272   Ветка препроцессора — #ifdef BOOST_MSVC
273     Операция — #pragma warning(pop)
275   Если (old_event!=0)
277     Вызывает winapi::CloseHandle(new_event)
278     Возвращает old_event
280   Иначе
282     Возвращает new_event
285 Возвращает current_event
```

<a id="sym-1759500"></a>

## boost::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 42 · prototype

```
void boost::detail::intrusive_ptr_add_ref(basic_cv_list_entry * p)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759511)

<a id="sym-1759501"></a>

## boost::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 43 · prototype

```
void boost::detail::intrusive_ptr_release(basic_cv_list_entry * p)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759512)

<a id="sym-1759502"></a>

## boost::detail::basic_cv_list_entry::basic_cv_list_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 56 · function

```
basic_cv_list_entry boost::detail::basic_cv_list_entry::basic_cv_list_entry(detail::win32::handle_manager const & wake_sem_)
```

AST · строки 56–60

```
56 Инициализирует — : semaphore(detail::win32::create_anonymous_semaphore(0,LONG_MAX)), wake_sem(wake_sem_.duplicate()), waiters(1),notified(false),references(0)
60 Пустое тело функции.
```

<a id="sym-1759503"></a>

## boost::detail::basic_cv_list_entry::no_waiters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 62 · function

```
bool boost::detail::basic_cv_list_entry::no_waiters(boost::intrusive_ptr<basic_cv_list_entry> const & entry)
```

AST · строки 62–65

```
64 Возвращает !detail::interlocked_read_acquire(&entry->waiters)
```

<a id="sym-1759504"></a>

## boost::detail::basic_cv_list_entry::add_waiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 67 · function

```
void boost::detail::basic_cv_list_entry::add_waiter()
```

Передаёт управление BOOST_INTERLOCKED_INCREMENT с аргументами &waiters. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает BOOST_INTERLOCKED_INCREMENT(&waiters)
```

<a id="sym-1759505"></a>

## boost::detail::basic_cv_list_entry::remove_waiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 72 · function

```
void boost::detail::basic_cv_list_entry::remove_waiter()
```

Передаёт управление BOOST_INTERLOCKED_DECREMENT с аргументами &waiters. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает BOOST_INTERLOCKED_DECREMENT(&waiters)
```

<a id="sym-1759506"></a>

## boost::detail::basic_cv_list_entry::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 77 · function

```
void boost::detail::basic_cv_list_entry::release(unsigned count_to_release)
```

AST · строки 77–81

```
79 Записывает в notified значение true
80 Вызывает winapi::ReleaseSemaphore(semaphore,count_to_release,0)
```

<a id="sym-1759507"></a>

## boost::detail::basic_cv_list_entry::release_waiters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 83 · function

```
void boost::detail::basic_cv_list_entry::release_waiters()
```

AST · строки 83–86

```
85 Вызывает release(detail::interlocked_read_acquire(&waiters))
```

<a id="sym-1759508"></a>

## boost::detail::basic_cv_list_entry::is_notified

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 88 · function

```
bool boost::detail::basic_cv_list_entry::is_notified() const
```

AST · строки 88–91

```
90 Возвращает notified
```

<a id="sym-1759509"></a>

## boost::detail::basic_cv_list_entry::interruptible_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 93 · function

```
bool boost::detail::basic_cv_list_entry::interruptible_wait(detail::internal_platform_timepoint const & timeout)
```

Возвращает результат this_thread::interruptible_wait с аргументами semaphore, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает this_thread::interruptible_wait(semaphore, timeout)
```

<a id="sym-1759510"></a>

## boost::detail::basic_cv_list_entry::woken

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 98 · function

```
bool boost::detail::basic_cv_list_entry::woken()
```

AST · строки 98–103

```
100 Объявляет — unsigned long const woken_result=winapi::WaitForSingleObjectEx(wake_sem,0,0);
101 Вызывает BOOST_ASSERT((woken_result==detail::win32::timeout) || (woken_result==0))
102 Возвращает woken_result==0
```

<a id="sym-1759511"></a>

## boost::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 109 · function

```
void boost::detail::intrusive_ptr_add_ref(basic_cv_list_entry * p)
```

Передаёт управление BOOST_INTERLOCKED_INCREMENT с аргументами &p->references. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает BOOST_INTERLOCKED_INCREMENT(&p->references)
```

<a id="sym-1759512"></a>

## boost::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 114 · function

```
void boost::detail::intrusive_ptr_release(basic_cv_list_entry * p)
```

AST · строки 114–120

```
116 Если (!BOOST_INTERLOCKED_DECREMENT(&p->references))
118   Операция — delete p
```

<a id="sym-1759513"></a>

## boost::detail::basic_condition_variable::wake_waiters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 136 · function

```
void boost::detail::basic_condition_variable::wake_waiters(long count_to_wake)
```

AST · строки 136–140

```
138 Вызывает detail::interlocked_write_release(&total_count,total_count-count_to_wake)
139 Вызывает winapi::ReleaseSemaphore(wake_sem,count_to_wake,0)
```

<a id="sym-1759514"></a>

## boost::detail::basic_condition_variable::relocker::BOOST_THREAD_NO_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 145 · prototype

```
boost::detail::basic_condition_variable::relocker::BOOST_THREAD_NO_COPYABLE(relocker)
```

[Одноимённые определения макроса](macros.md#macro-148)

<a id="sym-1759515"></a>

## boost::detail::basic_condition_variable::relocker::relocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 149 · function

```
boost::detail::basic_condition_variable::relocker::relocker(lock_type & lock_)
```

AST · строки 149–151

```
149 Инициализирует — : _lock(lock_), _unlocked(false)
151 Пустое тело функции.
```

<a id="sym-1759516"></a>

## boost::detail::basic_condition_variable::relocker::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 152 · function

```
void boost::detail::basic_condition_variable::relocker::unlock()
```

AST · строки 152–159

```
154 Если ( ! _unlocked )
156   Вызывает _lock.unlock()
157   Записывает в _unlocked значение true
```

<a id="sym-1759517"></a>

## boost::detail::basic_condition_variable::relocker::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 160 · function

```
void boost::detail::basic_condition_variable::relocker::lock()
```

AST · строки 160–167

```
162 Если ( _unlocked )
164   Вызывает _lock.lock()
165   Записывает в _unlocked значение false
```

<a id="sym-1759518"></a>

## boost::detail::basic_condition_variable::relocker::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 168 · function

```
~relocker () boost::detail::basic_condition_variable::relocker::BOOST_NOEXCEPT_IF(false)
```

Передаёт управление lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает lock()
```

<a id="sym-1759519"></a>

## boost::detail::basic_condition_variable::get_wait_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 175 · function

```
entry_ptr boost::detail::basic_condition_variable::get_wait_entry()
```

AST · строки 175–196

```
177 Объявляет — boost::lock_guard<boost::mutex> lk(internal_mutex);
178 Если (!wake_sem)
180   Записывает в wake_sem значение detail::win32::create_anonymous_semaphore(0,LONG_MAX)
181   Вызывает BOOST_ASSERT(wake_sem)
184 Вызывает detail::interlocked_write_release(&total_count,total_count+1)
185 Если (generations.empty() || generations.back()->is_notified())
187   Объявляет — entry_ptr new_entry(new list_entry(wake_sem));
188   Вызывает generations.push_back(new_entry)
189   Возвращает new_entry
191 Иначе
193   Вызывает generations.back()->add_waiter()
194   Возвращает generations.back()
```

<a id="sym-1759520"></a>

## boost::detail::basic_condition_variable::entry_manager::entry_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 206 · function

```
entry_manager boost::detail::basic_condition_variable::entry_manager::entry_manager(entry_ptr && entry_,boost::mutex & mutex_)
```

AST · строки 206–208

```
206 Инициализирует — : entry(static_cast< entry_ptr&& >(entry_)), internal_mutex(mutex_)
208 Пустое тело функции.
```

<a id="sym-1759521"></a>

## boost::detail::basic_condition_variable::entry_manager::remove_waiter_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 215 · function

```
void boost::detail::basic_condition_variable::entry_manager::remove_waiter_and_reset()
```

AST · строки 215–222

```
217 Если (entry)
218   Объявляет — boost::lock_guard<boost::mutex> internal_lock(internal_mutex);
219   Вызывает entry->remove_waiter()
220   Вызывает entry.reset()
```

<a id="sym-1759522"></a>

## boost::detail::basic_condition_variable::entry_manager::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 223 · function

```
~entry_manager () boost::detail::basic_condition_variable::entry_manager::BOOST_NOEXCEPT_IF(false)
```

Передаёт управление remove_waiter_and_reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает remove_waiter_and_reset()
```

<a id="sym-1759523"></a>

## boost::detail::basic_condition_variable::entry_manager::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 228 · function

```
list_entry * boost::detail::basic_condition_variable::entry_manager::operator ->()
```

Возвращает результат entry.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает entry.get()
```

<a id="sym-1759524"></a>

## boost::detail::basic_condition_variable::basic_condition_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 235 · prototype

```
boost::detail::basic_condition_variable::basic_condition_variable(const basic_condition_variable & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759525"></a>

## boost::detail::basic_condition_variable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 236 · prototype

```
basic_condition_variable & boost::detail::basic_condition_variable::operator =(const basic_condition_variable & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759526"></a>

## boost::detail::basic_condition_variable::basic_condition_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 239 · function

```
boost::detail::basic_condition_variable::basic_condition_variable()
```

AST · строки 239–241

```
239 Инициализирует — : total_count(0),active_generation_count(0),wake_sem(0)
241 Пустое тело функции.
```

<a id="sym-1759527"></a>

## boost::detail::basic_condition_variable::~basic_condition_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 243 · function

```
boost::detail::basic_condition_variable::~basic_condition_variable()
```

AST · строки 243–244

```
244 Пустое тело функции.
```

<a id="sym-1759528"></a>

## boost::detail::basic_condition_variable::do_wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 256 · function

```
bool boost::detail::basic_condition_variable::do_wait_until(lock_type & lock,detail::internal_platform_timepoint const & timeout)
```

AST · строки 256–276

```
258 Объявляет — relocker<lock_type> locker(lock);
259 Объявляет — entry_manager entry(get_wait_entry(), internal_mutex);
260 Вызывает locker.unlock()
262 Объявляет — bool woken=false;
263 Цикл с условием — while(!woken)
265   Если (!entry->interruptible_wait(timeout))
267     Возвращает false
270   Записывает в woken значение entry->woken()
273 Вызывает entry.remove_waiter_and_reset()
274 Вызывает locker.lock()
275 Возвращает true
```

<a id="sym-1759529"></a>

## boost::detail::basic_condition_variable::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 278 · function

```
void boost::detail::basic_condition_variable::notify_one()
```

Границы Ctags · строки 278–297

```
280 Если (detail::interlocked_read_acquire(&total_count))
282   Объявляет — boost::lock_guard<boost::mutex> internal_lock(internal_mutex);
283   Если (!total_count)
285     Завершает вызов без значения
287   Вызывает wake_waiters(1)
289   Цикл — for(generation_list::iterator it=generations.begin(), end=generations.end(); it!=end;++it)
293     Вызывает (*it)->release(1)
295   Вызывает generations.erase(std::remove_if(generations.begin(),generations.end(),&basic_cv_list_entry::no_waiters),generations.end())
```

<a id="sym-1759530"></a>

## boost::detail::basic_condition_variable::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 299 · function

```
void boost::detail::basic_condition_variable::notify_all()
```

Границы Ctags · строки 299–318

```
301 Если (detail::interlocked_read_acquire(&total_count))
303   Объявляет — boost::lock_guard<boost::mutex> internal_lock(internal_mutex);
304   Если (!total_count)
306     Завершает вызов без значения
308   Вызывает wake_waiters(total_count)
309   Цикл — for(generation_list::iterator it=generations.begin(), end=generations.end(); it!=end;++it)
313     Вызывает (*it)->release_waiters()
315   Вызывает generations.clear()
316   Записывает в wake_sem значение detail::win32::handle(0)
```

<a id="sym-1759531"></a>

## boost::condition_variable::condition_variable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 328 · function

```
condition_variable boost::condition_variable::condition_variable()
```

AST · строки 328–329

```
329 Пустое тело функции.
```

<a id="sym-1759532"></a>

## boost::condition_variable::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 335 · function

```
void boost::condition_variable::wait(unique_lock<mutex> & m)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_CONDITION_VARIABLE_WIN32_HPP
```

AST · строки 335–338

```
337 Вызывает do_wait_until(m, detail::internal_platform_timepoint::getMax())
```

<a id="sym-1759533"></a>

## boost::condition_variable::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 341 · function

```
void boost::condition_variable::wait(unique_lock<mutex> & m,predicate_type pred)
```

AST · строки 341–347

```
343 Цикл с условием — while (!pred())
345   Вызывает wait(m)
```

<a id="sym-1759534"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 350 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,boost::system_time const & abs_time)
```

AST · строки 350–363

```
359 Объявляет — const detail::real_platform_timepoint ts(abs_time);
360 Объявляет — const detail::platform_duration d(ts - detail::real_platform_clock::now());
361 Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
362 Возвращает ts > detail::real_platform_clock::now()
```

<a id="sym-1759535"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 364 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,boost::xtime const & abs_time)
```

AST · строки 364–367

```
366 Возвращает timed_wait(m, system_time(abs_time))
```

<a id="sym-1759536"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 369 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,duration_type const & wait_duration)
```

AST · строки 369–382

```
371 Если (wait_duration.is_pos_infinity())
373   Вызывает wait(m)
374   Возвращает true
376 Если (wait_duration.is_special())
378   Возвращает true
380 Объявляет — const detail::platform_duration d(wait_duration);
381 Возвращает do_wait_until(m, detail::internal_platform_clock::now() + d)
```

<a id="sym-1759537"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 385 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,boost::system_time const & abs_time,predicate_type pred)
```

AST · строки 385–399

```
390 Объявляет — const detail::real_platform_timepoint ts(abs_time);
391 Цикл с условием — while (!pred())
393   Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
394   Если (d <= detail::platform_duration::zero())
394     Выходит из ближайшего цикла или switch — break;
395   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
396   Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
398 Возвращает pred()
```

<a id="sym-1759538"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 401 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,boost::xtime const & abs_time,predicate_type pred)
```

AST · строки 401–404

```
403 Возвращает timed_wait(m, system_time(abs_time), pred)
```

<a id="sym-1759539"></a>

## boost::condition_variable::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 406 · function

```
bool boost::condition_variable::timed_wait(unique_lock<mutex> & m,duration_type const & wait_duration,predicate_type pred)
```

AST · строки 406–427

```
408 Если (wait_duration.is_pos_infinity())
410   Цикл с условием — while (!pred())
412     Вызывает wait(m)
414   Возвращает true
416 Если (wait_duration.is_special())
418   Возвращает pred()
420 Объявляет — const detail::platform_duration d(wait_duration);
421 Объявляет — const detail::internal_platform_timepoint ts(detail::internal_platform_clock::now() + d);
422 Цикл с условием — while (!pred())
424   Если (!do_wait_until(m, ts))
424     Выходит из ближайшего цикла или switch — break;
426 Возвращает pred()
```

<a id="sym-1759540"></a>

## boost::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 432 · function

```
cv_status boost::condition_variable::wait_until(unique_lock<mutex> & lock,const chrono::time_point<detail::internal_chrono_clock,Duration> & t)
```

AST · строки 432–439

```
436 Объявляет — const detail::internal_platform_timepoint ts(t);
437 Если (do_wait_until(lock, ts))
437   Возвращает cv_status::no_timeout
438 Иначе
438   Возвращает cv_status::timeout
```

<a id="sym-1759541"></a>

## boost::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 443 · function

```
cv_status boost::condition_variable::wait_until(unique_lock<mutex> & lock,const chrono::time_point<Clock,Duration> & t)
```

AST · строки 443–459

```
454 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
455 Объявляет — common_duration d(t - Clock::now());
456 Вызывает do_wait_until(lock, detail::internal_chrono_clock::now() + d)
457 Если (t > Clock::now())
457   Возвращает cv_status::no_timeout
458 Иначе
458   Возвращает cv_status::timeout
```

<a id="sym-1759542"></a>

## boost::condition_variable::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 463 · function

```
cv_status boost::condition_variable::wait_for(unique_lock<mutex> & lock,const chrono::duration<Rep,Period> & d)
```

AST · строки 463–468

```
467 Возвращает wait_until(lock, chrono::steady_clock::now() + d)
```

<a id="sym-1759543"></a>

## boost::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 472 · function

```
bool boost::condition_variable::wait_until(unique_lock<mutex> & lock,const chrono::time_point<detail::internal_chrono_clock,Duration> & t,Predicate pred)
```

AST · строки 472–483

```
477 Объявляет — const detail::internal_platform_timepoint ts(t);
478 Цикл с условием — while (!pred())
480   Если (!do_wait_until(lock, ts))
480     Выходит из ближайшего цикла или switch — break;
482 Возвращает pred()
```

<a id="sym-1759544"></a>

## boost::condition_variable::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 487 · function

```
bool boost::condition_variable::wait_until(unique_lock<mutex> & lock,const chrono::time_point<Clock,Duration> & t,Predicate pred)
```

AST · строки 487–504

```
495 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
496 Цикл с условием — while (!pred())
498   Объявляет — common_duration d(t - Clock::now());
499   Если (d <= common_duration::zero())
499     Выходит из ближайшего цикла или switch — break;
500   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
501   Вызывает do_wait_until(lock, detail::internal_platform_clock::now() + detail::platform_duration(d))
503 Возвращает pred()
```

<a id="sym-1759545"></a>

## boost::condition_variable::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 508 · function

```
bool boost::condition_variable::wait_for(unique_lock<mutex> & lock,const chrono::duration<Rep,Period> & d,Predicate pred)
```

AST · строки 508–514

```
513 Возвращает wait_until(lock, chrono::steady_clock::now() + d, boost::move(pred))
```

<a id="sym-1759546"></a>

## boost::condition_variable_any::condition_variable_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 523 · function

```
condition_variable_any boost::condition_variable_any::condition_variable_any()
```

AST · строки 523–524

```
524 Пустое тело функции.
```

<a id="sym-1759547"></a>

## boost::condition_variable_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 531 · function

```
void boost::condition_variable_any::wait(lock_type & m)
```

AST · строки 531–534

```
533 Вызывает do_wait_until(m, detail::internal_platform_timepoint::getMax())
```

<a id="sym-1759548"></a>

## boost::condition_variable_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 537 · function

```
void boost::condition_variable_any::wait(lock_type & m,predicate_type pred)
```

AST · строки 537–543

```
539 Цикл с условием — while (!pred())
541   Вызывает wait(m)
```

<a id="sym-1759549"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 547 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,boost::system_time const & abs_time)
```

AST · строки 547–560

```
556 Объявляет — const detail::real_platform_timepoint ts(abs_time);
557 Объявляет — const detail::platform_duration d(ts - detail::real_platform_clock::now());
558 Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
559 Возвращает ts > detail::real_platform_clock::now()
```

<a id="sym-1759550"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 563 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,boost::xtime const & abs_time)
```

AST · строки 563–566

```
565 Возвращает timed_wait(m, system_time(abs_time))
```

<a id="sym-1759551"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 569 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,duration_type const & wait_duration)
```

AST · строки 569–582

```
571 Если (wait_duration.is_pos_infinity())
573   Вызывает wait(m)
574   Возвращает true
576 Если (wait_duration.is_special())
578   Возвращает true
580 Объявляет — const detail::platform_duration d(wait_duration);
581 Возвращает do_wait_until(m, detail::internal_platform_clock::now() + d)
```

<a id="sym-1759552"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 585 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,boost::system_time const & abs_time,predicate_type pred)
```

AST · строки 585–599

```
590 Объявляет — const detail::real_platform_timepoint ts(abs_time);
591 Цикл с условием — while (!pred())
593   Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
594   Если (d <= detail::platform_duration::zero())
594     Выходит из ближайшего цикла или switch — break;
595   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
596   Вызывает do_wait_until(m, detail::internal_platform_clock::now() + d)
598 Возвращает pred()
```

<a id="sym-1759553"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 602 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,boost::xtime const & abs_time,predicate_type pred)
```

AST · строки 602–605

```
604 Возвращает timed_wait(m, system_time(abs_time), pred)
```

<a id="sym-1759554"></a>

## boost::condition_variable_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 608 · function

```
bool boost::condition_variable_any::timed_wait(lock_type & m,duration_type const & wait_duration,predicate_type pred)
```

AST · строки 608–629

```
610 Если (wait_duration.is_pos_infinity())
612   Цикл с условием — while (!pred())
614     Вызывает wait(m)
616   Возвращает true
618 Если (wait_duration.is_special())
620   Возвращает pred()
622 Объявляет — const detail::platform_duration d(wait_duration);
623 Объявляет — const detail::internal_platform_timepoint ts(detail::internal_platform_clock::now() + d);
624 Цикл с условием — while (!pred())
626   Если (!do_wait_until(m, ts))
626     Выходит из ближайшего цикла или switch — break;
628 Возвращает pred()
```

<a id="sym-1759555"></a>

## boost::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 634 · function

```
cv_status boost::condition_variable_any::wait_until(lock_type & lock,const chrono::time_point<detail::internal_chrono_clock,Duration> & t)
```

AST · строки 634–641

```
638 Объявляет — const detail::internal_platform_timepoint ts(t);
639 Если (do_wait_until(lock, ts))
639   Возвращает cv_status::no_timeout
640 Иначе
640   Возвращает cv_status::timeout
```

<a id="sym-1759556"></a>

## boost::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 645 · function

```
cv_status boost::condition_variable_any::wait_until(lock_type & lock,const chrono::time_point<Clock,Duration> & t)
```

AST · строки 645–661

```
656 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
657 Объявляет — common_duration d(t - Clock::now());
658 Вызывает do_wait_until(lock, detail::internal_chrono_clock::now() + d)
659 Если (t > Clock::now())
659   Возвращает cv_status::no_timeout
660 Иначе
660   Возвращает cv_status::timeout
```

<a id="sym-1759557"></a>

## boost::condition_variable_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 665 · function

```
cv_status boost::condition_variable_any::wait_for(lock_type & lock,const chrono::duration<Rep,Period> & d)
```

AST · строки 665–670

```
669 Возвращает wait_until(lock, chrono::steady_clock::now() + d)
```

<a id="sym-1759558"></a>

## boost::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 674 · function

```
bool boost::condition_variable_any::wait_until(lock_type & lock,const chrono::time_point<detail::internal_chrono_clock,Duration> & t,Predicate pred)
```

AST · строки 674–685

```
679 Объявляет — const detail::internal_platform_timepoint ts(t);
680 Цикл с условием — while (!pred())
682   Если (!do_wait_until(lock, ts))
682     Выходит из ближайшего цикла или switch — break;
684 Возвращает pred()
```

<a id="sym-1759559"></a>

## boost::condition_variable_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 689 · function

```
bool boost::condition_variable_any::wait_until(lock_type & lock,const chrono::time_point<Clock,Duration> & t,Predicate pred)
```

AST · строки 689–706

```
697 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
698 Цикл с условием — while (!pred())
700   Объявляет — common_duration d(t - Clock::now());
701   Если (d <= common_duration::zero())
701     Выходит из ближайшего цикла или switch — break;
702   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
703   Вызывает do_wait_until(lock, detail::internal_platform_clock::now() + detail::platform_duration(d))
705 Возвращает pred()
```

<a id="sym-1759560"></a>

## boost::condition_variable_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 710 · function

```
bool boost::condition_variable_any::wait_for(lock_type & lock,const chrono::duration<Rep,Period> & d,Predicate pred)
```

AST · строки 710–716

```
715 Возвращает wait_until(lock, chrono::steady_clock::now() + d, boost::move(pred))
```

<a id="sym-1759561"></a>

## boost::notify_all_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/condition_variable.hpp, строка 720 · prototype

```
BOOST_THREAD_DECL void boost::notify_all_at_thread_exit(condition_variable & cond,unique_lock<mutex> lk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759562"></a>

## _ReadWriteBarrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 25 · prototype

```
void _ReadWriteBarrier(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759563"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 46 · function

```
long boost::detail::interlocked_read_acquire(long volatile * x)
```

AST · строки 46–51

```
48 Объявляет — long const res=*x;
49 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
50 Возвращает res
```

<a id="sym-1759564"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 52 · function

```
void * boost::detail::interlocked_read_acquire(void * volatile * x)
```

AST · строки 52–57

```
54 Объявляет — void* const res=*x;
55 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
56 Возвращает res
```

<a id="sym-1759565"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 59 · function

```
void boost::detail::interlocked_write_release(long volatile * x,long value)
```

AST · строки 59–63

```
61 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
62 Записывает в *x значение value
```

<a id="sym-1759566"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 64 · function

```
void boost::detail::interlocked_write_release(void * volatile * x,void * value)
```

AST · строки 64–68

```
66 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
67 Записывает в *x значение value
```

<a id="sym-1759567"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 80 · function

```
long boost::detail::interlocked_read_acquire(long volatile * x)
```

AST · строки 80–87

```
82 Объявляет — long const res=__iso_volatile_load32((const volatile __int32*)x);
83 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
84 Вызывает __dmb(0xB)
85 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
86 Возвращает res
```

<a id="sym-1759568"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 88 · function

```
void * boost::detail::interlocked_read_acquire(void * volatile * x)
```

AST с фрагментами · строки 88–100

```
90 Фрагмент с неоднозначным синтаксисом — void* const res=
91 Ветка препроцессора — #if defined(_M_ARM64)
92   Операция — (void*)__iso_volatile_load64((const volatile __int64*)x)
93   Ветка препроцессора — #else
94     Операция — (void*)__iso_volatile_load32((const volatile __int32*)x)
96 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
97 Вызывает __dmb(0xB)
98 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
99 Возвращает res
```

<a id="sym-1759569"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 102 · function

```
void boost::detail::interlocked_write_release(long volatile * x,long value)
```

AST · строки 102–108

```
104 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
105 Вызывает __dmb(0xB)
106 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
107 Вызывает __iso_volatile_store32((volatile __int32*)x, (__int32)value)
```

<a id="sym-1759570"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 109 · function

```
void boost::detail::interlocked_write_release(void * volatile * x,void * value)
```

AST · строки 109–119

```
111 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
112 Вызывает __dmb(0xB)
113 Вызывает BOOST_THREAD_DETAIL_COMPILER_BARRIER()
114 Ветка препроцессора — #if defined(_M_ARM64)
115   Вызывает __iso_volatile_store64((volatile __int64*)x, (__int64)value)
116   Ветка препроцессора — #else
117     Вызывает __iso_volatile_store32((volatile __int32*)x, (__int32)value)
```

<a id="sym-1759571"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 129 · function

```
long boost::detail::interlocked_read_acquire(long volatile * x)
```

AST · строки 129–132

```
131 Возвращает __atomic_load_n((long*)x, __ATOMIC_ACQUIRE)
```

<a id="sym-1759572"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 133 · function

```
void * boost::detail::interlocked_read_acquire(void * volatile * x)
```

AST · строки 133–136

```
135 Возвращает __atomic_load_n((void**)x, __ATOMIC_ACQUIRE)
```

<a id="sym-1759573"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 138 · function

```
void boost::detail::interlocked_write_release(long volatile * x,long value)
```

AST · строки 138–141

```
140 Вызывает __atomic_store_n((long*)x, value, __ATOMIC_RELEASE)
```

<a id="sym-1759574"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 142 · function

```
void boost::detail::interlocked_write_release(void * volatile * x,void * value)
```

AST · строки 142–145

```
144 Вызывает __atomic_store_n((void**)x, value, __ATOMIC_RELEASE)
```

<a id="sym-1759575"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 155 · function

```
long boost::detail::interlocked_read_acquire(long volatile * x)
```

AST · строки 155–160

```
157 Объявляет — long res;
158 Операция — __asm__ __volatile__ ("movl %1, %0" : "=r" (res) : "m" (*x) : "memory")
159 Возвращает res
```

<a id="sym-1759576"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 161 · function

```
void * boost::detail::interlocked_read_acquire(void * volatile * x)
```

AST · строки 161–170

```
163 Объявляет — void* res;
164 Ветка препроцессора — #if defined(__x86_64__)
165   Операция — __asm__ __volatile__ ("movq %1, %0" : "=r" (res) : "m" (*x) : "memory")
166   Ветка препроцессора — #else
167     Операция — __asm__ __volatile__ ("movl %1, %0" : "=r" (res) : "m" (*x) : "memory")
169 Возвращает res
```

<a id="sym-1759577"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 172 · function

```
void boost::detail::interlocked_write_release(long volatile * x,long value)
```

AST · строки 172–175

```
174 Операция — __asm__ __volatile__ ("movl %1, %0" : "=m" (*x) : "r" (value) : "memory")
```

<a id="sym-1759578"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 176 · function

```
void boost::detail::interlocked_write_release(void * volatile * x,void * value)
```

AST · строки 176–183

```
178 Ветка препроцессора — #if defined(__x86_64__)
179   Операция — __asm__ __volatile__ ("movq %1, %0" : "=m" (*x) : "r" (value) : "memory")
180   Ветка препроцессора — #else
181     Операция — __asm__ __volatile__ ("movl %1, %0" : "=m" (*x) : "r" (value) : "memory")
```

<a id="sym-1759579"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 193 · function

```
long boost::detail::interlocked_read_acquire(long volatile * x)
```

AST · строки 193–196

```
195 Возвращает BOOST_INTERLOCKED_COMPARE_EXCHANGE((long*)x,0,0)
```

<a id="sym-1759580"></a>

## boost::detail::interlocked_read_acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 197 · function

```
void * boost::detail::interlocked_read_acquire(void * volatile * x)
```

AST · строки 197–200

```
199 Возвращает BOOST_INTERLOCKED_COMPARE_EXCHANGE_POINTER((void**)x,0,0)
```

<a id="sym-1759581"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 201 · function

```
void boost::detail::interlocked_write_release(long volatile * x,long value)
```

AST · строки 201–204

```
203 Вызывает BOOST_INTERLOCKED_EXCHANGE((long*)x,value)
```

<a id="sym-1759582"></a>

## boost::detail::interlocked_write_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/interlocked_read.hpp, строка 205 · function

```
void boost::detail::interlocked_write_release(void * volatile * x,void * value)
```

AST · строки 205–208

```
207 Вызывает BOOST_INTERLOCKED_EXCHANGE_POINTER((void**)x,value)
```

<a id="sym-1759583"></a>

## ExtRawDllMain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/mfc_thread_init.hpp, строка 16 · function

```
BOOL WINAPI ExtRawDllMain(HINSTANCE,DWORD dwReason,LPVOID)
```

AST · строки 16–28

```
18 Если (dwReason == DLL_PROCESS_ATTACH)
21   Объявляет — AFX_MODULE_STATE* pModuleState = AfxGetModuleState();
22   Записывает в pModuleState->m_pClassInit значение pModuleState->m_classList
23   Записывает в pModuleState->m_pFactoryInit значение pModuleState->m_factoryList
24   Записывает в pModuleState->m_classList.m_pHead значение NULL
25   Записывает в pModuleState->m_factoryList.m_pHead значение NULL
27 Возвращает TRUE
```

<a id="sym-1759584"></a>

## BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/mfc_thread_init.hpp, строка 30 · prototype

```
BOOL(WINAPI * const _pRawDllMainOrig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759585"></a>

## RawDllMain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/mfc_thread_init.hpp, строка 34 · prototype

```
BOOL WINAPI RawDllMain(HINSTANCE,DWORD dwReason,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759586"></a>

## BOOL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/mfc_thread_init.hpp, строка 35 · prototype

```
BOOL(WINAPI * const _pRawDllMainOrig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759587"></a>

## boost::mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/mutex.hpp, строка 30 · function

```
mutex boost::mutex::mutex()
```

Передаёт управление initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает initialize()
```

<a id="sym-1759588"></a>

## boost::mutex::~mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/mutex.hpp, строка 34 · function

```
boost::mutex::~mutex()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает destroy()
```

<a id="sym-1759589"></a>

## boost::timed_mutex::timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/mutex.hpp, строка 52 · function

```
timed_mutex boost::timed_mutex::timed_mutex()
```

Передаёт управление initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает initialize()
```

<a id="sym-1759590"></a>

## boost::timed_mutex::~timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/mutex.hpp, строка 57 · function

```
boost::timed_mutex::~timed_mutex()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает destroy()
```

<a id="sym-1759591"></a>

## boost::detail::enter_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 44 · prototype

```
bool boost::detail::enter_once_region(once_flag & flag,once_context & ctx)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759600)

<a id="sym-1759592"></a>

## boost::detail::commit_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 45 · prototype

```
void boost::detail::commit_once_region(once_flag & flag,once_context & ctx)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759601)

<a id="sym-1759593"></a>

## boost::detail::rollback_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 46 · prototype

```
void boost::detail::rollback_once_region(once_flag & flag,once_context & ctx)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759602)

<a id="sym-1759594"></a>

## boost::once_flag::BOOST_THREAD_NO_COPYABLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 53 · function

```
boost::once_flag::BOOST_THREAD_NO_COPYABLE(once_flag)
```

Границы Ctags · строки 53–56

```
56 Пустое тело функции.
```

<a id="sym-1759595"></a>

## boost::detail::int_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 100 · function

```
void boost::detail::int_to_string(I p,once_char_type * buf)
```

AST · строки 100–112

```
102 Цикл — for(unsigned i=0; i < sizeof(I)*2; ++i,++buf)
104   Ветка препроцессора — #ifdef BOOST_NO_ANSI_APIS
105     Объявляет — once_char_type const a=L'A';
106     Ветка препроцессора — #else
107       Объявляет — once_char_type const a='A';
109   Записывает в *buf значение a + static_cast<once_char_type>((p >> (i*4)) & 0x0f)
111 Записывает в *buf значение 0
```

<a id="sym-1759596"></a>

## boost::detail::name_once_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 114 · function

```
void boost::detail::name_once_mutex(once_char_type * mutex_name,void * flag_address)
```

AST · строки 114–129

```
116 Ветка препроцессора — #ifdef BOOST_NO_ANSI_APIS
117   Объявляет — static const once_char_type fixed_mutex_name[]=L"Local\\{C15730E2-145C-4c5e-B005-3BC753F42475}-once-flag";
118   Ветка препроцессора — #else
119     Объявляет — static const once_char_type fixed_mutex_name[]="Local\\{C15730E2-145C-4c5e-B005-3BC753F42475}-once-flag";
121 Вызывает BOOST_STATIC_ASSERT(sizeof(fixed_mutex_name) == (sizeof(once_char_type)*(once_mutex_name_fixed_length+1)))
124 Вызывает std::memcpy(mutex_name,fixed_mutex_name,sizeof(fixed_mutex_name))
125 Вызывает detail::int_to_string(reinterpret_cast<std::ptrdiff_t>(flag_address), mutex_name + once_mutex_name_fixed_length)
127 Вызывает detail::int_to_string(winapi::GetCurrentProcessId(), mutex_name + once_mutex_name_fixed_length + sizeof(void*)*2)
```

<a id="sym-1759597"></a>

## boost::detail::open_once_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 131 · function

```
void * boost::detail::open_once_event(once_char_type * mutex_name,void * flag_address)
```

AST с фрагментами · строки 131–147

```
133 Если (!*mutex_name)
135   Вызывает name_once_mutex(mutex_name,flag_address)
138 Фрагмент с неоднозначным синтаксисом — #ifdef BOOST_NO_ANSI_APIS return ::boost::winapi::OpenEventW( #else return ::boost::winapi::OpenEventA( #endif ::boost::detail::win32::synchronize | ::boost::detail::win32::event_modify_state, false, mutex_name);
```

<a id="sym-1759598"></a>

## boost::detail::create_once_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 149 · function

```
void * boost::detail::create_once_event(once_char_type * mutex_name,void * flag_address)
```

AST · строки 149–160

```
151 Если (!*mutex_name)
153   Вызывает name_once_mutex(mutex_name,flag_address)
156 Возвращает ::boost::detail::win32::create_event( mutex_name, ::boost::detail::win32::manual_reset_event, ::boost::detail::win32::event_initially_reset)
```

<a id="sym-1759599"></a>

## boost::detail::once_context::once_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 168 · function

```
boost::detail::once_context::once_context()
```

AST · строки 168–174

```
168 Инициализирует — : function_complete_flag_value(0xc15730e2), running_value(0x7f0725e3), counted(false)
173 Записывает в mutex_name[0] значение 0
```

<a id="sym-1759600"></a>

## boost::detail::enter_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 178 · function

```
bool boost::detail::enter_once_region(once_flag & flag,once_context & ctx)
```

AST · строки 178–194

```
180 Объявляет — long status=BOOST_INTERLOCKED_COMPARE_EXCHANGE(&flag.status,ctx.running_value,0);
181 Если (!status)
183   Если (!ctx.event_handle)
185     Записывает в ctx.event_handle значение detail::open_once_event(ctx.mutex_name,&flag)
187   Если (ctx.event_handle)
189     Вызывает ::boost::winapi::ResetEvent(ctx.event_handle)
191   Возвращает true
193 Возвращает false
```

<a id="sym-1759601"></a>

## boost::detail::commit_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 195 · function

```
void boost::detail::commit_once_region(once_flag & flag,once_context & ctx)
```

AST · строки 195–212

```
197 Если (!ctx.counted)
199   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
200   Записывает в ctx.counted значение true
202 Вызывает BOOST_INTERLOCKED_EXCHANGE(&flag.status,ctx.function_complete_flag_value)
203 Если (!ctx.event_handle && (::boost::detail::interlocked_read_acquire(&flag.count)>1))
206   Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
208 Если (ctx.event_handle)
210   Вызывает ::boost::winapi::SetEvent(ctx.event_handle)
```

<a id="sym-1759602"></a>

## boost::detail::rollback_once_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 213 · function

```
void boost::detail::rollback_once_region(once_flag & flag,once_context & ctx)
```

AST · строки 213–224

```
215 Вызывает BOOST_INTERLOCKED_EXCHANGE(&flag.status,0)
216 Если (!ctx.event_handle)
218   Записывает в ctx.event_handle значение detail::open_once_event(ctx.mutex_name,&flag)
220 Если (ctx.event_handle)
222   Вызывает ::boost::winapi::SetEvent(ctx.event_handle)
```

<a id="sym-1759603"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 229 · function

```
void boost::call_once(once_flag & flag,void (* f)())
```

AST с фрагментами · строки 229–270

```
233 Объявляет — detail::once_context ctx;
234 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
237   Если (detail::enter_once_region(flag, ctx))
239     Операция — BOOST_TRY { f()
243   Вложенное определение — BOOST_CATCH(...)
248   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
250   Выходит из ближайшего цикла или switch — break;
252 Если (!ctx.counted)
254   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
255   Записывает в ctx.counted значение true
256   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
257   Если (status==ctx.function_complete_flag_value)
259     Выходит из ближайшего цикла или switch — break;
261   Если (!ctx.event_handle)
263     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
264     Переходит к следующей итерации — continue;
267 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite, 0))
```

<a id="sym-1759604"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 273 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f)
```

AST с фрагментами · строки 273–314

```
277 Объявляет — detail::once_context ctx;
278 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
281   Если (detail::enter_once_region(flag, ctx))
283     Операция — BOOST_TRY { f()
287   Вложенное определение — BOOST_CATCH(...)
292   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
294   Выходит из ближайшего цикла или switch — break;
296 Если (!ctx.counted)
298   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
299   Записывает в ctx.counted значение true
300   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
301   Если (status==ctx.function_complete_flag_value)
303     Выходит из ближайшего цикла или switch — break;
305   Если (!ctx.event_handle)
307     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
308     Переходит к следующей итерации — continue;
311 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759605"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 316 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (A)a,BOOST_THREAD_RV_REF (ArgTypes)...args)
```

AST с фрагментами · строки 316–361

```
320 Объявляет — detail::once_context ctx;
321 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
324   Если (detail::enter_once_region(flag, ctx))
326     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<A>(a)), thread_detail::decay_copy(boost::forward<ArgTypes>(args))... ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
334     Вложенное определение — BOOST_CATCH(...)
339     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
341     Выходит из ближайшего цикла или switch — break;
343   Если (!ctx.counted)
345     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
346     Записывает в ctx.counted значение true
347     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
348     Если (status==ctx.function_complete_flag_value)
350       Выходит из ближайшего цикла или switch — break;
352     Если (!ctx.event_handle)
354       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
355       Переходит к следующей итерации — continue;
358   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759606"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 365 · function

```
void boost::call_once(once_flag & flag,Function f)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_WIN32_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
#if ! defined(BOOST_MSVC) && ! defined(BOOST_INTEL)
```

AST с фрагментами · строки 365–406

```
369 Объявляет — detail::once_context ctx;
370 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
373   Если (detail::enter_once_region(flag, ctx))
375     Операция — BOOST_TRY { f()
379   Вложенное определение — BOOST_CATCH(...)
384   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
386   Выходит из ближайшего цикла или switch — break;
388 Если (!ctx.counted)
390   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
391   Записывает в ctx.counted значение true
392   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
393   Если (status==ctx.function_complete_flag_value)
395     Выходит из ближайшего цикла или switch — break;
397   Если (!ctx.event_handle)
399     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
400     Переходит к следующей итерации — continue;
403 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759607"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 408 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_WIN32_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
#if ! defined(BOOST_MSVC) && ! defined(BOOST_INTEL)
```

AST с фрагментами · строки 408–449

```
412 Объявляет — detail::once_context ctx;
413 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
416   Если (detail::enter_once_region(flag, ctx))
418     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f,p1) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
422     Вложенное определение — BOOST_CATCH(...)
427     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
429     Выходит из ближайшего цикла или switch — break;
431   Если (!ctx.counted)
433     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
434     Записывает в ctx.counted значение true
435     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
436     Если (status==ctx.function_complete_flag_value)
438       Выходит из ближайшего цикла или switch — break;
440     Если (!ctx.event_handle)
442       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
443       Переходит к следующей итерации — continue;
446   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759608"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 451 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1,T2 p2)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_WIN32_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
#if ! defined(BOOST_MSVC) && ! defined(BOOST_INTEL)
```

AST с фрагментами · строки 451–492

```
455 Объявляет — detail::once_context ctx;
456 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
459   Если (detail::enter_once_region(flag, ctx))
461     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f,p1,p2) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
465     Вложенное определение — BOOST_CATCH(...)
470     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
472     Выходит из ближайшего цикла или switch — break;
474   Если (!ctx.counted)
476     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
477     Записывает в ctx.counted значение true
478     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
479     Если (status==ctx.function_complete_flag_value)
481       Выходит из ближайшего цикла или switch — break;
483     Если (!ctx.event_handle)
485       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
486       Переходит к следующей итерации — continue;
489   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759609"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 494 · function

```
void boost::call_once(once_flag & flag,Function f,T1 p1,T2 p2,T3 p3)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_WIN32_ONCE_HPP
#if !defined(BOOST_NO_CXX11_VARIADIC_TEMPLATES) && !defined(BOOST_NO_CXX11_RVALUE_REFERENCES) → #else
#if ! defined(BOOST_MSVC) && ! defined(BOOST_INTEL)
```

AST с фрагментами · строки 494–535

```
498 Объявляет — detail::once_context ctx;
499 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
502   Если (detail::enter_once_region(flag, ctx))
504     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f,p1,p2,p3) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
508     Вложенное определение — BOOST_CATCH(...)
513     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
515     Выходит из ближайшего цикла или switch — break;
517   Если (!ctx.counted)
519     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
520     Записывает в ctx.counted значение true
521     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
522     Если (status==ctx.function_complete_flag_value)
524       Выходит из ближайшего цикла или switch — break;
526     Если (!ctx.event_handle)
528       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
529       Переходит к следующей итерации — continue;
532   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759610"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 539 · function

```
void boost::call_once(once_flag & flag,Function const & f)
```

AST с фрагментами · строки 539–580

```
543 Объявляет — detail::once_context ctx;
544 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
547   Если (detail::enter_once_region(flag, ctx))
549     Операция — BOOST_TRY { f()
553   Вложенное определение — BOOST_CATCH(...)
558   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
560   Выходит из ближайшего цикла или switch — break;
562 Если (!ctx.counted)
564   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
565   Записывает в ctx.counted значение true
566   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
567   Если (status==ctx.function_complete_flag_value)
569     Выходит из ближайшего цикла или switch — break;
571   Если (!ctx.event_handle)
573     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
574     Переходит к следующей итерации — continue;
577 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759611"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 582 · function

```
void boost::call_once(once_flag & flag,Function const & f,T1 const & p1)
```

AST с фрагментами · строки 582–623

```
586 Объявляет — detail::once_context ctx;
587 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
590   Если (detail::enter_once_region(flag, ctx))
592     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f,p1) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
596     Вложенное определение — BOOST_CATCH(...)
601     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
603     Выходит из ближайшего цикла или switch — break;
605   Если (!ctx.counted)
607     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
608     Записывает в ctx.counted значение true
609     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
610     Если (status==ctx.function_complete_flag_value)
612       Выходит из ближайшего цикла или switch — break;
614     Если (!ctx.event_handle)
616       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
617       Переходит к следующей итерации — continue;
620   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759612"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 625 · function

```
void boost::call_once(once_flag & flag,Function const & f,T1 const & p1,T2 const & p2)
```

AST с фрагментами · строки 625–666

```
629 Объявляет — detail::once_context ctx;
630 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
633   Если (detail::enter_once_region(flag, ctx))
635     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f,p1,p2) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
639     Вложенное определение — BOOST_CATCH(...)
644     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
646     Выходит из ближайшего цикла или switch — break;
648   Если (!ctx.counted)
650     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
651     Записывает в ctx.counted значение true
652     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
653     Если (status==ctx.function_complete_flag_value)
655       Выходит из ближайшего цикла или switch — break;
657     Если (!ctx.event_handle)
659       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
660       Переходит к следующей итерации — continue;
663   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759613"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 668 · function

```
void boost::call_once(once_flag & flag,Function const & f,T1 const & p1,T2 const & p2,T3 const & p3)
```

AST с фрагментами · строки 668–709

```
672 Объявляет — detail::once_context ctx;
673 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
676   Если (detail::enter_once_region(flag, ctx))
678     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID(f,p1,p2,p3) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
682     Вложенное определение — BOOST_CATCH(...)
687     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
689     Выходит из ближайшего цикла или switch — break;
691   Если (!ctx.counted)
693     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
694     Записывает в ctx.counted значение true
695     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
696     Если (status==ctx.function_complete_flag_value)
698       Выходит из ближайшего цикла или switch — break;
700     Если (!ctx.event_handle)
702       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
703       Переходит к следующей итерации — continue;
706   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759614"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 713 · function

```
void boost::call_once(once_flag & flag,void (* f)())
```

AST с фрагментами · строки 713–754

```
717 Объявляет — detail::once_context ctx;
718 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
721   Если (detail::enter_once_region(flag, ctx))
723     Операция — BOOST_TRY { f()
727   Вложенное определение — BOOST_CATCH(...)
732   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
734   Выходит из ближайшего цикла или switch — break;
736 Если (!ctx.counted)
738   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
739   Записывает в ctx.counted значение true
740   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
741   Если (status==ctx.function_complete_flag_value)
743     Выходит из ближайшего цикла или switch — break;
745   Если (!ctx.event_handle)
747     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
748     Переходит к следующей итерации — continue;
751 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759615"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 756 · function

```
void boost::call_once(once_flag & flag,void (* f)(BOOST_THREAD_RV_REF (T1)),BOOST_THREAD_RV_REF (T1)p1)
```

Границы Ctags с фрагментами · строки 756–799

```
760 Объявляет — detail::once_context ctx;
761 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
764   Если (detail::enter_once_region(flag, ctx))
766     Операция — BOOST_TRY { f( thread_detail::decay_copy(boost::forward<T1>(p1)) )
772   Вложенное определение — BOOST_CATCH(...)
777   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
779   Выходит из ближайшего цикла или switch — break;
781 Если (!ctx.counted)
783   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
784   Записывает в ctx.counted значение true
785   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
786   Если (status==ctx.function_complete_flag_value)
788     Выходит из ближайшего цикла или switch — break;
790   Если (!ctx.event_handle)
792     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
793     Переходит к следующей итерации — continue;
796 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759616"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 801 · function

```
void boost::call_once(once_flag & flag,void (* f)(BOOST_THREAD_RV_REF (T1),BOOST_THREAD_RV_REF (T2)),BOOST_THREAD_RV_REF (T1)p1,BOOST_THREAD_RV_REF (T2)p2)
```

Границы Ctags с фрагментами · строки 801–845

```
805 Объявляет — detail::once_context ctx;
806 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
809   Если (detail::enter_once_region(flag, ctx))
811     Операция — BOOST_TRY { f( thread_detail::decay_copy(boost::forward<T1>(p1)), thread_detail::decay_copy(boost::forward<T2>(p2)) )
818   Вложенное определение — BOOST_CATCH(...)
823   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
825   Выходит из ближайшего цикла или switch — break;
827 Если (!ctx.counted)
829   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
830   Записывает в ctx.counted значение true
831   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
832   Если (status==ctx.function_complete_flag_value)
834     Выходит из ближайшего цикла или switch — break;
836   Если (!ctx.event_handle)
838     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
839     Переходит к следующей итерации — continue;
842 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759617"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 847 · function

```
void boost::call_once(once_flag & flag,void (* f)(BOOST_THREAD_RV_REF (T1),BOOST_THREAD_RV_REF (T2)),BOOST_THREAD_RV_REF (T1)p1,BOOST_THREAD_RV_REF (T2)p2,BOOST_THREAD_RV_REF (T3)p3)
```

Границы Ctags с фрагментами · строки 847–892

```
851 Объявляет — detail::once_context ctx;
852 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
855   Если (detail::enter_once_region(flag, ctx))
857     Операция — BOOST_TRY { f( thread_detail::decay_copy(boost::forward<T1>(p1)), thread_detail::decay_copy(boost::forward<T2>(p2)), thread_detail::decay_copy(boost::forward<T3>(p3)) )
865   Вложенное определение — BOOST_CATCH(...)
870   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
872   Выходит из ближайшего цикла или switch — break;
874 Если (!ctx.counted)
876   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
877   Записывает в ctx.counted значение true
878   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
879   Если (status==ctx.function_complete_flag_value)
881     Выходит из ближайшего цикла или switch — break;
883   Если (!ctx.event_handle)
885     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
886     Переходит к следующей итерации — continue;
889 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759618"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 895 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f)
```

AST с фрагментами · строки 895–936

```
899 Объявляет — detail::once_context ctx;
900 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
903   Если (detail::enter_once_region(flag, ctx))
905     Операция — BOOST_TRY { f()
909   Вложенное определение — BOOST_CATCH(...)
914   Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
916   Выходит из ближайшего цикла или switch — break;
918 Если (!ctx.counted)
920   Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
921   Записывает в ctx.counted значение true
922   Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
923   Если (status==ctx.function_complete_flag_value)
925     Выходит из ближайшего цикла или switch — break;
927   Если (!ctx.event_handle)
929     Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
930     Переходит к следующей итерации — continue;
933 Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759619"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 939 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1)
```

AST с фрагментами · строки 939–983

```
943 Объявляет — detail::once_context ctx;
944 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
947   Если (detail::enter_once_region(flag, ctx))
949     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
956     Вложенное определение — BOOST_CATCH(...)
961     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
963     Выходит из ближайшего цикла или switch — break;
965   Если (!ctx.counted)
967     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
968     Записывает в ctx.counted значение true
969     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
970     Если (status==ctx.function_complete_flag_value)
972       Выходит из ближайшего цикла или switch — break;
974     Если (!ctx.event_handle)
976       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
977       Переходит к следующей итерации — continue;
980   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759620"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 985 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1,BOOST_THREAD_RV_REF (T2)p2)
```

AST с фрагментами · строки 985–1030

```
989 Объявляет — detail::once_context ctx;
990 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
993   Если (detail::enter_once_region(flag, ctx))
995     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)), thread_detail::decay_copy(boost::forward<T2>(p2)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
1003     Вложенное определение — BOOST_CATCH(...)
1008     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
1010     Выходит из ближайшего цикла или switch — break;
1012   Если (!ctx.counted)
1014     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
1015     Записывает в ctx.counted значение true
1016     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
1017     Если (status==ctx.function_complete_flag_value)
1019       Выходит из ближайшего цикла или switch — break;
1021     Если (!ctx.event_handle)
1023       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
1024       Переходит к следующей итерации — continue;
1027   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759621"></a>

## boost::call_once

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/once.hpp, строка 1032 · function

```
void boost::call_once(once_flag & flag,BOOST_THREAD_RV_REF (Function)f,BOOST_THREAD_RV_REF (T1)p1,BOOST_THREAD_RV_REF (T2)p2,BOOST_THREAD_RV_REF (T3)p3)
```

AST с фрагментами · строки 1032–1079

```
1036 Объявляет — detail::once_context ctx;
1037 Цикл с условием — while(::boost::detail::interlocked_read_acquire(&flag.status) !=ctx.function_complete_flag_value)
1040   Если (detail::enter_once_region(flag, ctx))
1042     Операция — BOOST_TRY { BOOST_THREAD_INVOKE_RET_VOID( thread_detail::decay_copy(boost::forward<Function>(f)), thread_detail::decay_copy(boost::forward<T1>(p1)), thread_detail::decay_copy(boost::forward<T2>(p2)), thread_detail::decay_copy(boost::forward<T3>(p3)) ) BOOST_THREAD_INVOKE_RET_VOID_CALL; }
1052     Вложенное определение — BOOST_CATCH(...)
1057     Объявляет — BOOST_CATCH_END detail::commit_once_region(flag, ctx);
1059     Выходит из ближайшего цикла или switch — break;
1061   Если (!ctx.counted)
1063     Вызывает BOOST_INTERLOCKED_INCREMENT(&flag.count)
1064     Записывает в ctx.counted значение true
1065     Объявляет — long status=::boost::detail::interlocked_read_acquire(&flag.status);
1066     Если (status==ctx.function_complete_flag_value)
1068       Выходит из ближайшего цикла или switch — break;
1070     Если (!ctx.event_handle)
1072       Записывает в ctx.event_handle значение detail::create_once_event(ctx.mutex_name,&flag)
1073       Переходит к следующей итерации — continue;
1076   Вызывает BOOST_VERIFY(!::boost::winapi::WaitForSingleObjectEx( ctx.event_handle,::boost::detail::win32::infinite,0))
```

<a id="sym-1759622"></a>

## boost::recursive_mutex::recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/recursive_mutex.hpp, строка 29 · function

```
recursive_mutex boost::recursive_mutex::recursive_mutex()
```

AST · строки 29–32

```
31 Вызывает ::boost::detail::basic_recursive_mutex::initialize()
```

<a id="sym-1759623"></a>

## boost::recursive_mutex::~recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/recursive_mutex.hpp, строка 33 · function

```
boost::recursive_mutex::~recursive_mutex()
```

AST · строки 33–36

```
35 Вызывает ::boost::detail::basic_recursive_mutex::destroy()
```

<a id="sym-1759624"></a>

## boost::recursive_timed_mutex::recursive_timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/recursive_mutex.hpp, строка 51 · function

```
recursive_timed_mutex boost::recursive_timed_mutex::recursive_timed_mutex()
```

AST · строки 51–54

```
53 Вызывает ::boost::detail::basic_recursive_timed_mutex::initialize()
```

<a id="sym-1759625"></a>

## boost::recursive_timed_mutex::~recursive_timed_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/recursive_mutex.hpp, строка 55 · function

```
boost::recursive_timed_mutex::~recursive_timed_mutex()
```

AST · строки 55–58

```
57 Вызывает ::boost::detail::basic_recursive_timed_mutex::destroy()
```

<a id="sym-1759626"></a>

## boost::shared_mutex::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 41 · function

```
bool boost::shared_mutex::operator ==(state_data const & lhs,state_data const & rhs)
```

AST · строки 41–44

```
43 Возвращает std::memcmp(&lhs, &rhs, sizeof(lhs)) == 0
```

<a id="sym-1759627"></a>

## boost::shared_mutex::interlocked_compare_exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 47 · function

```
state_data boost::shared_mutex::interlocked_compare_exchange(state_data * target,state_data new_value,state_data comparand)
```

AST · строки 47–59

```
49 Вызывает BOOST_STATIC_ASSERT(sizeof(state_data) == sizeof(long))
50 Объявляет — long new_val, comp;
51 Вызывает std::memcpy(&new_val, &new_value, sizeof(new_value))
52 Вызывает std::memcpy(&comp, &comparand, sizeof(comparand))
53 Объявляет — long const res=BOOST_INTERLOCKED_COMPARE_EXCHANGE(reinterpret_cast<long*>(target), new_val, comp);
56 Объявляет — state_data result;
57 Вызывает std::memcpy(&result, &res, sizeof(result))
58 Возвращает result
```

<a id="sym-1759628"></a>

## boost::shared_mutex::release_waiters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 71 · function

```
void boost::shared_mutex::release_waiters(state_data old_state)
```

AST · строки 71–82

```
73 Если (old_state.exclusive_waiting)
75   Вызывает BOOST_VERIFY(winapi::ReleaseSemaphore(semaphores[exclusive_sem],1,0)!=0)
78 Если (old_state.shared_waiting || old_state.exclusive_waiting)
80   Вызывает BOOST_VERIFY(winapi::ReleaseSemaphore(semaphores[unlock_sem],old_state.shared_waiting + (old_state.exclusive_waiting?1:0),0)!=0)
```

<a id="sym-1759629"></a>

## boost::shared_mutex::release_shared_waiters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 83 · function

```
void boost::shared_mutex::release_shared_waiters(state_data old_state)
```

AST · строки 83–89

```
85 Если (old_state.shared_waiting || old_state.exclusive_waiting)
87   Вызывает BOOST_VERIFY(winapi::ReleaseSemaphore(semaphores[unlock_sem],old_state.shared_waiting + (old_state.exclusive_waiting?1:0),0)!=0)
```

<a id="sym-1759630"></a>

## boost::shared_mutex::shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 93 · function

```
shared_mutex boost::shared_mutex::shared_mutex()
```

AST · строки 93–111

```
95 Записывает в semaphores[unlock_sem] значение detail::win32::create_anonymous_semaphore(0,LONG_MAX)
96 Записывает в semaphores[exclusive_sem] значение detail::win32::create_anonymous_semaphore_nothrow(0,LONG_MAX)
97 Если (!semaphores[exclusive_sem])
99   Вызывает detail::win32::release_semaphore(semaphores[unlock_sem],LONG_MAX)
100   Вызывает boost::throw_exception(thread_resource_error())
102 Записывает в upgrade_sem значение detail::win32::create_anonymous_semaphore_nothrow(0,LONG_MAX)
103 Если (!upgrade_sem)
105   Вызывает detail::win32::release_semaphore(semaphores[unlock_sem],LONG_MAX)
106   Вызывает detail::win32::release_semaphore(semaphores[exclusive_sem],LONG_MAX)
107   Вызывает boost::throw_exception(thread_resource_error())
109 Объявляет — state_data state_={0,0,0,0,0,0};
110 Записывает в state значение state_
```

<a id="sym-1759631"></a>

## boost::shared_mutex::~shared_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 113 · function

```
boost::shared_mutex::~shared_mutex()
```

AST · строки 113–118

```
115 Вызывает winapi::CloseHandle(upgrade_sem)
116 Вызывает winapi::CloseHandle(semaphores[unlock_sem])
117 Вызывает winapi::CloseHandle(semaphores[exclusive_sem])
```

<a id="sym-1759632"></a>

## boost::shared_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 120 · function

```
bool boost::shared_mutex::try_lock_shared()
```

AST · строки 120–143

```
122 Объявляет — state_data old_state=state;
123 Цикл — for(;;)
125   Объявляет — state_data new_state=old_state;
126   Если (!new_state.exclusive && !new_state.exclusive_waiting_blocked)
128     Операция — ++new_state.shared_count
129     Если (!new_state.shared_count)
131       Возвращает false
135   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
136   Если (current_state==old_state)
138     Выходит из ближайшего цикла или switch — break;
140   Записывает в old_state значение current_state
142 Возвращает !(old_state.exclusive| old_state.exclusive_waiting_blocked)
```

<a id="sym-1759633"></a>

## boost::shared_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 145 · function

```
void boost::shared_mutex::lock_shared()
```

AST · строки 145–185

```
147 Цикл — for(;;)
149   Объявляет — state_data old_state=state;
150   Цикл — for(;;)
152     Объявляет — state_data new_state=old_state;
153     Если (new_state.exclusive || new_state.exclusive_waiting_blocked)
155       Операция — ++new_state.shared_waiting
156       Если (!new_state.shared_waiting)
158         Вызывает boost::throw_exception(boost::lock_error())
161     Иначе
163       Операция — ++new_state.shared_count
164       Если (!new_state.shared_count)
166         Вызывает boost::throw_exception(boost::lock_error())
170     Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
171     Если (current_state==old_state)
173       Выходит из ближайшего цикла или switch — break;
175     Записывает в old_state значение current_state
178   Если (!(old_state.exclusive| old_state.exclusive_waiting_blocked))
180     Завершает вызов без значения
183   Вызывает BOOST_VERIFY(winapi::WaitForSingleObjectEx(semaphores[unlock_sem],::boost::detail::win32::infinite,0)==0)
```

<a id="sym-1759634"></a>

## boost::shared_mutex::getMs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 188 · function

```
unsigned long boost::shared_mutex::getMs(detail::platform_duration const & d)
```

AST · строки 188–191

```
190 Возвращает static_cast<unsigned long>(d.getMs())
```

<a id="sym-1759635"></a>

## boost::shared_mutex::getMs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 194 · function

```
unsigned long boost::shared_mutex::getMs(Duration const & d)
```

AST · строки 194–197

```
196 Возвращает static_cast<unsigned long>(chrono::ceil<chrono::milliseconds>(d).count())
```

<a id="sym-1759636"></a>

## boost::shared_mutex::do_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 200 · function

```
bool boost::shared_mutex::do_lock_shared_until(Timepoint const & t,Duration const & max)
```

AST · строки 200–300

```
202 Цикл — for(;;)
204   Объявляет — state_data old_state=state;
205   Цикл — for(;;)
207     Объявляет — state_data new_state=old_state;
208     Если (new_state.exclusive || new_state.exclusive_waiting_blocked)
210       Операция — ++new_state.shared_waiting
211       Если (!new_state.shared_waiting)
213         Вызывает boost::throw_exception(boost::lock_error())
216     Иначе
218       Операция — ++new_state.shared_count
219       Если (!new_state.shared_count)
221         Вызывает boost::throw_exception(boost::lock_error())
225     Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
226     Если (current_state==old_state)
228       Выходит из ближайшего цикла или switch — break;
230     Записывает в old_state значение current_state
233   Если (!(old_state.exclusive| old_state.exclusive_waiting_blocked))
235     Возвращает true
242   Объявляет — unsigned long res=0;
243   Цикл — for(;;)
245     Объявляет — Duration d(t - Clock::now());
246     Если (d <= Duration::zero())
248       Записывает в res значение detail::win32::timeout
249       Выходит из ближайшего цикла или switch — break;
251     Если (max != Duration::zero())
253       Записывает в d значение (std::min)(d, max)
255     Записывает в res значение winapi::WaitForSingleObjectEx(semaphores[unlock_sem],getMs(d),0)
256     Если (res!=detail::win32::timeout)
258       Выходит из ближайшего цикла или switch — break;
262   Если (res==detail::win32::timeout)
264     Цикл — for(;;)
266       Объявляет — state_data new_state=old_state;
267       Если (new_state.exclusive || new_state.exclusive_waiting_blocked)
269         Если (new_state.shared_waiting)
271           Операция — --new_state.shared_waiting
274       Иначе
276         Операция — ++new_state.shared_count
277         Если (!new_state.shared_count)
279           Возвращает false
283       Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
284       Если (current_state==old_state)
286         Выходит из ближайшего цикла или switch — break;
288       Записывает в old_state значение current_state
291     Если (!(old_state.exclusive| old_state.exclusive_waiting_blocked))
293       Возвращает true
295     Возвращает false
298   Вызывает BOOST_ASSERT(res==0)
```

<a id="sym-1759637"></a>

## boost::shared_mutex::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 305 · function

```
bool boost::shared_mutex::timed_lock_shared(TimeDuration const & relative_time)
```

AST · строки 305–310

```
307 Объявляет — const detail::mono_platform_timepoint t(detail::mono_platform_clock::now() + detail::platform_duration(relative_time));
309 Возвращает do_lock_shared_until<detail::mono_platform_clock>(t, detail::platform_duration::zero())
```

<a id="sym-1759638"></a>

## boost::shared_mutex::timed_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 311 · function

```
bool boost::shared_mutex::timed_lock_shared(boost::system_time const & wait_until)
```

AST · строки 311–315

```
313 Объявляет — const detail::real_platform_timepoint t(wait_until);
314 Возвращает do_lock_shared_until<detail::real_platform_clock>(t, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
```

<a id="sym-1759639"></a>

## boost::shared_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 320 · function

```
bool boost::shared_mutex::try_lock_shared_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 320–327

```
322 Объявляет — const chrono::steady_clock::time_point t(chrono::steady_clock::now() + rel_time);
323 Операция — typedef typename chrono::duration<Rep, Period> Duration;
324 Операция — typedef typename common_type<Duration, typename chrono::steady_clock::duration>::type common_duration;
326 Возвращает do_lock_shared_until<chrono::steady_clock>(t, common_duration::zero())
```

<a id="sym-1759640"></a>

## boost::shared_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 329 · function

```
bool boost::shared_mutex::try_lock_shared_until(const chrono::time_point<chrono::steady_clock,Duration> & t)
```

AST · строки 329–334

```
331 Операция — typedef typename common_type<Duration, typename chrono::steady_clock::duration>::type common_duration;
333 Возвращает do_lock_shared_until<chrono::steady_clock>(t, common_duration::zero())
```

<a id="sym-1759641"></a>

## boost::shared_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 336 · function

```
bool boost::shared_mutex::try_lock_shared_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 336–340

```
338 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
339 Возвращает do_lock_shared_until<Clock>(t, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
```

<a id="sym-1759642"></a>

## boost::shared_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 343 · function

```
void boost::shared_mutex::unlock_shared()
```

AST · строки 343–387

```
345 Объявляет — state_data old_state=state;
346 Цикл — for(;;)
348   Объявляет — state_data new_state=old_state;
349   Объявляет — bool const last_reader=!--new_state.shared_count;
351   Если (last_reader)
353     Если (new_state.upgrade)
355       Записывает в new_state.upgrade значение false
356       Записывает в new_state.exclusive значение true
358     Иначе
360       Если (new_state.exclusive_waiting)
362         Операция — --new_state.exclusive_waiting
363         Записывает в new_state.exclusive_waiting_blocked значение false
365       Записывает в new_state.shared_waiting значение 0
369   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
370   Если (current_state==old_state)
372     Если (last_reader)
374       Если (old_state.upgrade)
376         Вызывает BOOST_VERIFY(winapi::ReleaseSemaphore(upgrade_sem,1,0)!=0)
378       Иначе
380         Вызывает release_waiters(old_state)
383     Выходит из ближайшего цикла или switch — break;
385   Записывает в old_state значение current_state
```

<a id="sym-1759643"></a>

## boost::shared_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 389 · function

```
bool boost::shared_mutex::try_lock()
```

AST · строки 389–412

```
391 Объявляет — state_data old_state=state;
392 Цикл — for(;;)
394   Объявляет — state_data new_state=old_state;
395   Если (new_state.shared_count || new_state.exclusive)
397     Возвращает false
399   Иначе
401     Записывает в new_state.exclusive значение true
404   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
405   Если (current_state==old_state)
407     Выходит из ближайшего цикла или switch — break;
409   Записывает в old_state значение current_state
411 Возвращает true
```

<a id="sym-1759644"></a>

## boost::shared_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 414 · function

```
void boost::shared_mutex::lock()
```

AST · строки 414–457

```
416 Цикл — for(;;)
418   Объявляет — state_data old_state=state;
419   Цикл — for(;;)
421     Объявляет — state_data new_state=old_state;
422     Если (new_state.shared_count || new_state.exclusive)
424       Операция — ++new_state.exclusive_waiting
425       Если (!new_state.exclusive_waiting)
427         Вызывает boost::throw_exception(boost::lock_error())
430       Записывает в new_state.exclusive_waiting_blocked значение true
432     Иначе
434       Записывает в new_state.exclusive значение true
437     Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
438     Если (current_state==old_state)
440       Выходит из ближайшего цикла или switch — break;
442     Записывает в old_state значение current_state
445   Если (!old_state.shared_count && !old_state.exclusive)
447     Завершает вызов без значения
450   Ветка препроцессора — #ifndef UNDER_CE
451     Объявляет — const bool wait_all = true;
452     Ветка препроцессора — #else
453       Объявляет — const bool wait_all = false;
455   Вызывает BOOST_VERIFY(winapi::WaitForMultipleObjectsEx(2,semaphores,wait_all,::boost::detail::win32::infinite,0)<2)
```

<a id="sym-1759645"></a>

## boost::shared_mutex::do_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 461 · function

```
bool boost::shared_mutex::do_lock_until(Timepoint const & t,Duration const & max)
```

AST · строки 461–570

```
463 Цикл — for(;;)
465   Объявляет — state_data old_state=state;
466   Цикл — for(;;)
468     Объявляет — state_data new_state=old_state;
469     Если (new_state.shared_count || new_state.exclusive)
471       Операция — ++new_state.exclusive_waiting
472       Если (!new_state.exclusive_waiting)
474         Вызывает boost::throw_exception(boost::lock_error())
477       Записывает в new_state.exclusive_waiting_blocked значение true
479     Иначе
481       Записывает в new_state.exclusive значение true
484     Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
485     Если (current_state==old_state)
487       Выходит из ближайшего цикла или switch — break;
489     Записывает в old_state значение current_state
492   Если (!old_state.shared_count && !old_state.exclusive)
494     Возвращает true
501   Объявляет — unsigned long wait_res=0;
502   Цикл — for(;;)
504     Объявляет — Duration d(t - Clock::now());
505     Если (d <= Duration::zero())
507       Записывает в wait_res значение detail::win32::timeout
508       Выходит из ближайшего цикла или switch — break;
510     Если (max != Duration::zero())
512       Записывает в d значение (std::min)(d, max)
514     Ветка препроцессора — #ifndef UNDER_CE
515       Записывает в wait_res значение winapi::WaitForMultipleObjectsEx(2,semaphores,true,getMs(d),0)
516       Ветка препроцессора — #else
517         Записывает в wait_res значение winapi::WaitForMultipleObjectsEx(2,semaphores,false,getMs(d),0)
521     Если (wait_res!=detail::win32::timeout)
523       Выходит из ближайшего цикла или switch — break;
527   Если (wait_res==detail::win32::timeout)
529     Цикл — for(;;)
531       Объявляет — bool must_notify = false;
532       Объявляет — state_data new_state=old_state;
533       Если (new_state.shared_count || new_state.exclusive)
535         Если (new_state.exclusive_waiting)
537           Если (!--new_state.exclusive_waiting)
539             Записывает в new_state.exclusive_waiting_blocked значение false
540             Записывает в must_notify значение true
544       Иначе
546         Записывает в new_state.exclusive значение true
549       Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
550       Если (must_notify)
552         Вызывает BOOST_VERIFY(winapi::ReleaseSemaphore(semaphores[unlock_sem],1,0)!=0)
555       Если (current_state==old_state)
557         Выходит из ближайшего цикла или switch — break;
559       Записывает в old_state значение current_state
561     Если (!old_state.shared_count && !old_state.exclusive)
563       Возвращает true
565     Возвращает false
568   Вызывает BOOST_ASSERT(wait_res<2)
```

<a id="sym-1759646"></a>

## boost::shared_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 574 · function

```
bool boost::shared_mutex::timed_lock(boost::system_time const & wait_until)
```

AST · строки 574–578

```
576 Объявляет — const detail::real_platform_timepoint t(wait_until);
577 Возвращает do_lock_until<detail::real_platform_clock>(t, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
```

<a id="sym-1759647"></a>

## boost::shared_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 580 · function

```
bool boost::shared_mutex::timed_lock(TimeDuration const & relative_time)
```

AST · строки 580–585

```
582 Объявляет — const detail::mono_platform_timepoint t(detail::mono_platform_clock::now() + detail::platform_duration(relative_time));
584 Возвращает do_lock_until<detail::mono_platform_clock>(t, detail::platform_duration::zero())
```

<a id="sym-1759648"></a>

## boost::shared_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 589 · function

```
bool boost::shared_mutex::try_lock_for(const chrono::duration<Rep,Period> & rel_time)
```

AST · строки 589–596

```
591 Объявляет — const chrono::steady_clock::time_point t(chrono::steady_clock::now() + rel_time);
592 Операция — typedef typename chrono::duration<Rep, Period> Duration;
593 Операция — typedef typename common_type<Duration, typename chrono::steady_clock::duration>::type common_duration;
595 Возвращает do_lock_until<chrono::steady_clock>(t, common_duration::zero())
```

<a id="sym-1759649"></a>

## boost::shared_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 598 · function

```
bool boost::shared_mutex::try_lock_until(const chrono::time_point<chrono::steady_clock,Duration> & t)
```

AST · строки 598–603

```
600 Операция — typedef typename common_type<Duration, typename chrono::steady_clock::duration>::type common_duration;
602 Возвращает do_lock_until<chrono::steady_clock>(t, common_duration::zero())
```

<a id="sym-1759650"></a>

## boost::shared_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 605 · function

```
bool boost::shared_mutex::try_lock_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 605–609

```
607 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
608 Возвращает do_lock_until<Clock>(t, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
```

<a id="sym-1759651"></a>

## boost::shared_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 612 · function

```
void boost::shared_mutex::unlock()
```

AST · строки 612–634

```
614 Объявляет — state_data old_state=state;
615 Цикл — for(;;)
617   Объявляет — state_data new_state=old_state;
618   Записывает в new_state.exclusive значение false
619   Если (new_state.exclusive_waiting)
621     Операция — --new_state.exclusive_waiting
622     Записывает в new_state.exclusive_waiting_blocked значение false
624   Записывает в new_state.shared_waiting значение 0
626   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
627   Если (current_state==old_state)
629     Выходит из ближайшего цикла или switch — break;
631   Записывает в old_state значение current_state
633 Вызывает release_waiters(old_state)
```

<a id="sym-1759652"></a>

## boost::shared_mutex::lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 636 · function

```
void boost::shared_mutex::lock_upgrade()
```

AST · строки 636–677

```
638 Цикл — for(;;)
640   Объявляет — state_data old_state=state;
641   Цикл — for(;;)
643     Объявляет — state_data new_state=old_state;
644     Если (new_state.exclusive || new_state.exclusive_waiting_blocked || new_state.upgrade)
646       Операция — ++new_state.shared_waiting
647       Если (!new_state.shared_waiting)
649         Вызывает boost::throw_exception(boost::lock_error())
652     Иначе
654       Операция — ++new_state.shared_count
655       Если (!new_state.shared_count)
657         Вызывает boost::throw_exception(boost::lock_error())
659       Записывает в new_state.upgrade значение true
662     Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
663     Если (current_state==old_state)
665       Выходит из ближайшего цикла или switch — break;
667     Записывает в old_state значение current_state
670   Если (!(old_state.exclusive|| old_state.exclusive_waiting_blocked|| old_state.upgrade))
672     Завершает вызов без значения
675   Вызывает BOOST_VERIFY(winapi::WaitForSingleObjectEx(semaphores[unlock_sem],winapi::infinite,0)==0)
```

<a id="sym-1759653"></a>

## boost::shared_mutex::try_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 679 · function

```
bool boost::shared_mutex::try_lock_upgrade()
```

AST · строки 679–707

```
681 Объявляет — state_data old_state=state;
682 Цикл — for(;;)
684   Объявляет — state_data new_state=old_state;
685   Если (new_state.exclusive || new_state.exclusive_waiting_blocked || new_state.upgrade)
687     Возвращает false
689   Иначе
691     Операция — ++new_state.shared_count
692     Если (!new_state.shared_count)
694       Возвращает false
696     Записывает в new_state.upgrade значение true
699   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
700   Если (current_state==old_state)
702     Выходит из ближайшего цикла или switch — break;
704   Записывает в old_state значение current_state
706 Возвращает true
```

<a id="sym-1759654"></a>

## boost::shared_mutex::unlock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 709 · function

```
void boost::shared_mutex::unlock_upgrade()
```

AST · строки 709–746

```
711 Объявляет — state_data old_state=state;
712 Цикл — for(;;)
714   Объявляет — state_data new_state=old_state;
715   Записывает в new_state.upgrade значение false
716   Объявляет — bool const last_reader=!--new_state.shared_count;
718   Записывает в new_state.shared_waiting значение 0
719   Если (last_reader)
721     Если (new_state.exclusive_waiting)
723       Операция — --new_state.exclusive_waiting
724       Записывает в new_state.exclusive_waiting_blocked значение false
728   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
729   Если (current_state==old_state)
731     Если (last_reader)
733       Вызывает release_waiters(old_state)
735     Иначе
736       Вызывает release_shared_waiters(old_state)
742     Выходит из ближайшего цикла или switch — break;
744   Записывает в old_state значение current_state
```

<a id="sym-1759655"></a>

## boost::shared_mutex::unlock_upgrade_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 748 · function

```
void boost::shared_mutex::unlock_upgrade_and_lock()
```

AST · строки 748–773

```
750 Объявляет — state_data old_state=state;
751 Цикл — for(;;)
753   Объявляет — state_data new_state=old_state;
754   Объявляет — bool const last_reader=!--new_state.shared_count;
756   Если (last_reader)
758     Записывает в new_state.upgrade значение false
759     Записывает в new_state.exclusive значение true
762   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
763   Если (current_state==old_state)
765     Если (!last_reader)
767       Вызывает BOOST_VERIFY(winapi::WaitForSingleObjectEx(upgrade_sem,detail::win32::infinite,0)==0)
769     Выходит из ближайшего цикла или switch — break;
771   Записывает в old_state значение current_state
```

<a id="sym-1759656"></a>

## boost::shared_mutex::unlock_and_lock_upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 775 · function

```
void boost::shared_mutex::unlock_and_lock_upgrade()
```

AST · строки 775–799

```
777 Объявляет — state_data old_state=state;
778 Цикл — for(;;)
780   Объявляет — state_data new_state=old_state;
781   Записывает в new_state.exclusive значение false
782   Записывает в new_state.upgrade значение true
783   Операция — ++new_state.shared_count
784   Если (new_state.exclusive_waiting)
786     Операция — --new_state.exclusive_waiting
787     Записывает в new_state.exclusive_waiting_blocked значение false
789   Записывает в new_state.shared_waiting значение 0
791   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
792   Если (current_state==old_state)
794     Выходит из ближайшего цикла или switch — break;
796   Записывает в old_state значение current_state
798 Вызывает release_waiters(old_state)
```

<a id="sym-1759657"></a>

## boost::shared_mutex::unlock_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 801 · function

```
void boost::shared_mutex::unlock_and_lock_shared()
```

AST · строки 801–824

```
803 Объявляет — state_data old_state=state;
804 Цикл — for(;;)
806   Объявляет — state_data new_state=old_state;
807   Записывает в new_state.exclusive значение false
808   Операция — ++new_state.shared_count
809   Если (new_state.exclusive_waiting)
811     Операция — --new_state.exclusive_waiting
812     Записывает в new_state.exclusive_waiting_blocked значение false
814   Записывает в new_state.shared_waiting значение 0
816   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
817   Если (current_state==old_state)
819     Выходит из ближайшего цикла или switch — break;
821   Записывает в old_state значение current_state
823 Вызывает release_waiters(old_state)
```

<a id="sym-1759658"></a>

## boost::shared_mutex::unlock_upgrade_and_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/shared_mutex.hpp, строка 825 · function

```
void boost::shared_mutex::unlock_upgrade_and_lock_shared()
```

AST · строки 825–847

```
827 Объявляет — state_data old_state=state;
828 Цикл — for(;;)
830   Объявляет — state_data new_state=old_state;
831   Записывает в new_state.upgrade значение false
832   Если (new_state.exclusive_waiting)
834     Операция — --new_state.exclusive_waiting
835     Записывает в new_state.exclusive_waiting_blocked значение false
837   Записывает в new_state.shared_waiting значение 0
839   Объявляет — state_data const current_state=interlocked_compare_exchange(&state,new_state,old_state);
840   Если (current_state==old_state)
842     Выходит из ближайшего цикла или switch — break;
844   Записывает в old_state значение current_state
846 Вызывает release_waiters(old_state)
```

<a id="sym-1759659"></a>

## boost::thread_attributes::thread_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 40 · function

```
boost::thread_attributes::thread_attributes()
```

Выполняет присваивание val_.stack_size из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 40–43

```
41 Записывает в val_.stack_size значение 0
```

<a id="sym-1759660"></a>

## boost::thread_attributes::~thread_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 44 · function

```
boost::thread_attributes::~thread_attributes()
```

AST · строки 44–45

```
44 Пустое тело функции.
```

<a id="sym-1759661"></a>

## boost::thread_attributes::set_stack_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 47 · function

```
void boost::thread_attributes::set_stack_size(std::size_t size)
```

Выполняет присваивание val_.stack_size из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–49

```
48 Записывает в val_.stack_size значение size
```

<a id="sym-1759662"></a>

## boost::thread_attributes::get_stack_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 51 · function

```
std::size_t boost::thread_attributes::get_stack_size() const
```

AST · строки 51–53

```
52 Возвращает val_.stack_size
```

<a id="sym-1759663"></a>

## boost::thread_attributes::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 69 · function

```
native_handle_type * boost::thread_attributes::native_handle()
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 69–69

```
69 Возвращает &val_
```

<a id="sym-1759664"></a>

## boost::thread_attributes::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 70 · function

```
const native_handle_type * boost::thread_attributes::native_handle() const
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 70–70

```
70 Возвращает &val_
```

<a id="sym-1759665"></a>

## boost::detail::tss_data_node::tss_data_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 90 · function

```
boost::detail::tss_data_node::tss_data_node(cleanup_caller_t caller_,cleanup_func_t func_,void * value_)
```

AST · строки 90–92

```
90 Инициализирует — : caller(caller_),func(func_),value(value_)
92 Пустое тело функции.
```

<a id="sym-1759666"></a>

## boost::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 96 · prototype

```
void boost::detail::intrusive_ptr_add_ref(thread_data_base * p)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1760.md#sym-1759670) · [вариант 2](symbols-1760.md#sym-1759676)

<a id="sym-1759667"></a>

## boost::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 97 · prototype

```
void boost::detail::intrusive_ptr_release(thread_data_base * p)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1760.md#sym-1759671) · [вариант 2](symbols-1760.md#sym-1759677)

<a id="sym-1759668"></a>

## boost::detail::thread_data_base::thread_data_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 131 · function

```
boost::detail::thread_data_base::thread_data_base()
```

AST · строки 131–145

```
131 Инициализирует — : count(0), thread_handle(), thread_exit_callbacks(0), id(0), tss_data(), notify() //#ifndef BOOST_NO_EXCEPTIONS , async_states_() //#endif //#if defined BOOST_THREAD_PROVIDES_INTERRUPTIONS , interruption_handle(create_anonymous_event(detail::win32::manual_reset_event,detail::win32::event_initially_reset)) , interruption_enabled(true)
145 Пустое тело функции.
```

<a id="sym-1759669"></a>

## boost::detail::thread_data_base::~thread_data_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 146 · prototype

```
boost::detail::thread_data_base::~thread_data_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759670"></a>

## boost::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 150 · function

```
void boost::detail::intrusive_ptr_add_ref(thread_data_base * p)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_THREAD_DATA_HPP
#if !defined(BOOST_EMBTC)
```

Передаёт управление BOOST_INTERLOCKED_INCREMENT с аргументами &p->count. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает BOOST_INTERLOCKED_INCREMENT(&p->count)
```

<a id="sym-1759671"></a>

## boost::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 155 · function

```
void boost::detail::intrusive_ptr_release(thread_data_base * p)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_THREAD_DATA_HPP
#if !defined(BOOST_EMBTC)
```

AST · строки 155–161

```
157 Если (!BOOST_INTERLOCKED_DECREMENT(&p->count))
159   Вызывает detail::heap_delete(p)
```

<a id="sym-1759672"></a>

## boost::detail::thread_data_base::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 171 · function

```
void boost::detail::thread_data_base::interrupt()
```

AST · строки 171–174

```
173 Вызывает BOOST_VERIFY(winapi::SetEvent(interruption_handle)!=0)
```

<a id="sym-1759673"></a>

## boost::detail::thread_data_base::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 178 · prototype

```
void boost::detail::thread_data_base::run()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1759674"></a>

## boost::detail::thread_data_base::notify_all_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 180 · function

```
void boost::detail::thread_data_base::notify_all_at_thread_exit(condition_variable * cv,mutex * m)
```

AST · строки 180–183

```
182 Вызывает notify.push_back(std::pair<condition_variable*, mutex*>(cv, m))
```

<a id="sym-1759675"></a>

## boost::detail::thread_data_base::make_ready_at_thread_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 186 · function

```
void boost::detail::thread_data_base::make_ready_at_thread_exit(shared_ptr<shared_state_base> as)
```

Передаёт управление async_states_.push_back с аргументами as. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает async_states_.push_back(as)
```

<a id="sym-1759676"></a>

## boost::detail::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 195 · function

```
void boost::detail::intrusive_ptr_add_ref(thread_data_base * p)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_THREAD_DATA_HPP
#if defined(BOOST_EMBTC)
```

Передаёт управление BOOST_INTERLOCKED_INCREMENT с аргументами &p->count. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает BOOST_INTERLOCKED_INCREMENT(&p->count)
```

<a id="sym-1759677"></a>

## boost::detail::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 200 · function

```
void boost::detail::intrusive_ptr_release(thread_data_base * p)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_THREAD_PTHREAD_THREAD_DATA_HPP
#if defined(BOOST_EMBTC)
```

AST · строки 200–206

```
202 Если (!BOOST_INTERLOCKED_DECREMENT(&p->count))
204   Вызывает detail::heap_delete(p)
```

<a id="sym-1759678"></a>

## boost::detail::get_current_thread_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 210 · prototype

```
BOOST_THREAD_DECL thread_data_base * boost::detail::get_current_thread_data()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759679"></a>

## boost::this_thread::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 217 · prototype

```
void BOOST_THREAD_DECL boost::this_thread::yield()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759680"></a>

## boost::this_thread::interruptible_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 219 · prototype

```
bool BOOST_THREAD_DECL boost::this_thread::interruptible_wait(detail::win32::handle handle_to_wait_for,detail::internal_platform_timepoint const & timeout)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 225](symbols-1760.md#sym-1759681) · [строка 235](symbols-1760.md#sym-1759682) · [строка 245](symbols-1760.md#sym-1759683)

<a id="sym-1759681"></a>

## boost::this_thread::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 223 · function

```
BOOST_SYMBOL_VISIBLE void boost::this_thread::sleep(TimeDuration const & rel_time)
```

AST · строки 223–226

```
225 Вызывает interruptible_wait(detail::win32::invalid_handle_value, detail::internal_platform_clock::now() + detail::platform_duration(rel_time))
```

<a id="sym-1759682"></a>

## boost::this_thread::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 228 · function

```
BOOST_SYMBOL_VISIBLE void boost::this_thread::sleep(system_time const & abs_time)
```

AST · строки 228–238

```
230 Объявляет — const detail::real_platform_timepoint ts(abs_time);
231 Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
232 Цикл с условием — while (d > detail::platform_duration::zero())
234   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
235   Вызывает interruptible_wait(detail::win32::invalid_handle_value, detail::internal_platform_clock::now() + d)
236   Записывает в d значение ts - detail::real_platform_clock::now()
```

<a id="sym-1759683"></a>

## boost::this_thread::sleep_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 243 · function

```
void boost::this_thread::sleep_for(const chrono::duration<Rep,Period> & d)
```

AST · строки 243–246

```
245 Вызывает interruptible_wait(detail::win32::invalid_handle_value, detail::internal_platform_clock::now() + detail::platform_duration(d))
```

<a id="sym-1759684"></a>

## boost::this_thread::sleep_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 249 · function

```
void boost::this_thread::sleep_until(const chrono::time_point<chrono::steady_clock,Duration> & t)
```

AST · строки 249–252

```
251 Вызывает sleep_for(t - chrono::steady_clock::now())
```

<a id="sym-1759685"></a>

## boost::this_thread::sleep_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 255 · function

```
void boost::this_thread::sleep_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 255–265

```
257 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
258 Объявляет — common_duration d(t - Clock::now());
259 Цикл с условием — while (d > common_duration::zero())
261   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
262   Вызывает sleep_for(d)
263   Записывает в d значение t - Clock::now()
```

<a id="sym-1759686"></a>

## boost::this_thread::no_interruption_point::non_interruptible_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 270 · prototype

```
bool BOOST_THREAD_DECL boost::this_thread::no_interruption_point::non_interruptible_wait(detail::win32::handle handle_to_wait_for,detail::internal_platform_timepoint const & timeout)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 276](symbols-1760.md#sym-1759687) · [строка 286](symbols-1760.md#sym-1759688) · [строка 296](symbols-1760.md#sym-1759689)

<a id="sym-1759687"></a>

## boost::this_thread::no_interruption_point::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 274 · function

```
BOOST_SYMBOL_VISIBLE void boost::this_thread::no_interruption_point::sleep(TimeDuration const & rel_time)
```

AST · строки 274–277

```
276 Вызывает non_interruptible_wait(detail::win32::invalid_handle_value, detail::internal_platform_clock::now() + detail::platform_duration(rel_time))
```

<a id="sym-1759688"></a>

## boost::this_thread::no_interruption_point::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 279 · function

```
BOOST_SYMBOL_VISIBLE void boost::this_thread::no_interruption_point::sleep(system_time const & abs_time)
```

AST · строки 279–289

```
281 Объявляет — const detail::real_platform_timepoint ts(abs_time);
282 Объявляет — detail::platform_duration d(ts - detail::real_platform_clock::now());
283 Цикл с условием — while (d > detail::platform_duration::zero())
285   Записывает в d значение (std::min)(d, detail::platform_milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS))
286   Вызывает non_interruptible_wait(detail::win32::invalid_handle_value, detail::internal_platform_clock::now() + d)
287   Записывает в d значение ts - detail::real_platform_clock::now()
```

<a id="sym-1759689"></a>

## boost::this_thread::no_interruption_point::sleep_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 294 · function

```
void boost::this_thread::no_interruption_point::sleep_for(const chrono::duration<Rep,Period> & d)
```

AST · строки 294–297

```
296 Вызывает non_interruptible_wait(detail::win32::invalid_handle_value, detail::internal_platform_clock::now() + detail::platform_duration(d))
```

<a id="sym-1759690"></a>

## boost::this_thread::no_interruption_point::sleep_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 300 · function

```
void boost::this_thread::no_interruption_point::sleep_until(const chrono::time_point<chrono::steady_clock,Duration> & t)
```

AST · строки 300–303

```
302 Вызывает sleep_for(t - chrono::steady_clock::now())
```

<a id="sym-1759691"></a>

## boost::this_thread::no_interruption_point::sleep_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_data.hpp, строка 306 · function

```
void boost::this_thread::no_interruption_point::sleep_until(const chrono::time_point<Clock,Duration> & t)
```

AST · строки 306–316

```
308 Операция — typedef typename common_type<Duration, typename Clock::duration>::type common_duration;
309 Объявляет — common_duration d(t - Clock::now());
310 Цикл с условием — while (d > common_duration::zero())
312   Записывает в d значение (std::min)(d, common_duration(chrono::milliseconds(BOOST_THREAD_POLL_INTERVAL_MILLISECONDS)))
313   Вызывает sleep_for(d)
314   Записывает в d значение t - Clock::now()
```

<a id="sym-1759692"></a>

## boost::detail::allocate_raw_heap_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 23 · function

```
void * boost::detail::allocate_raw_heap_memory(unsigned size)
```

AST · строки 23–31

```
25 Объявляет — void* const heap_memory=winapi::HeapAlloc(winapi::GetProcessHeap(),0,size);
26 Если (!heap_memory)
28   Вызывает boost::throw_exception(std::bad_alloc())
30 Возвращает heap_memory
```

<a id="sym-1759693"></a>

## boost::detail::free_raw_heap_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 33 · function

```
void boost::detail::free_raw_heap_memory(void * heap_memory)
```

AST · строки 33–36

```
35 Вызывает BOOST_VERIFY(winapi::HeapFree(winapi::GetProcessHeap(),0,heap_memory)!=0)
```

<a id="sym-1759694"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 39 · function

```
T * boost::detail::heap_new(Args &&...args)
```

AST с фрагментами · строки 39–53

```
41 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
42 Операция — BOOST_TRY { T* const data=new (heap_memory) T(static_cast<Args&&>(args)...)
45 Возвращает data
```

<a id="sym-1759695"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 56 · function

```
T * boost::detail::heap_new()
```

AST с фрагментами · строки 56–70

```
58 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
59 Операция — BOOST_TRY { T* const data=new (heap_memory) T()
62 Возвращает data
```

<a id="sym-1759696"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 74 · function

```
T * boost::detail::heap_new(A1 && a1)
```

AST с фрагментами · строки 74–88

```
76 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
77 Операция — BOOST_TRY { T* const data=new (heap_memory) T(static_cast<A1&&>(a1))
80 Возвращает data
```

<a id="sym-1759697"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 90 · function

```
T * boost::detail::heap_new(A1 && a1,A2 && a2)
```

AST с фрагментами · строки 90–104

```
92 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
93 Операция — BOOST_TRY { T* const data=new (heap_memory) T(static_cast<A1&&>(a1),static_cast<A2&&>(a2))
96 Возвращает data
```

<a id="sym-1759698"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 106 · function

```
T * boost::detail::heap_new(A1 && a1,A2 && a2,A3 && a3)
```

AST с фрагментами · строки 106–121

```
108 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
109 Операция — BOOST_TRY { T* const data=new (heap_memory) T(static_cast<A1&&>(a1),static_cast<A2&&>(a2), static_cast<A3&&>(a3))
113 Возвращает data
```

<a id="sym-1759699"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 123 · function

```
T * boost::detail::heap_new(A1 && a1,A2 && a2,A3 && a3,A4 && a4)
```

AST с фрагментами · строки 123–138

```
125 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
126 Операция — BOOST_TRY { T* const data=new (heap_memory) T(static_cast<A1&&>(a1),static_cast<A2&&>(a2), static_cast<A3&&>(a3),static_cast<A4&&>(a4))
130 Возвращает data
```

<a id="sym-1759700"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 141 · function

```
T * boost::detail::heap_new_impl(A1 a1)
```

AST с фрагментами · строки 141–155

```
143 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
144 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1)
147 Возвращает data
```

<a id="sym-1759701"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 158 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2)
```

AST с фрагментами · строки 158–172

```
160 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
161 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1,a2)
164 Возвращает data
```

<a id="sym-1759702"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 175 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3)
```

AST с фрагментами · строки 175–189

```
177 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
178 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1,a2,a3)
181 Возвращает data
```

<a id="sym-1759703"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 192 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4)
```

AST с фрагментами · строки 192–206

```
194 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
195 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1,a2,a3,a4)
198 Возвращает data
```

<a id="sym-1759704"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 208 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST с фрагментами · строки 208–222

```
210 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
211 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1,a2,a3,a4,a5)
214 Возвращает data
```

<a id="sym-1759705"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 224 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST с фрагментами · строки 224–238

```
226 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
227 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1,a2,a3,a4,a5,a6)
230 Возвращает data
```

<a id="sym-1759706"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 240 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST с фрагментами · строки 240–254

```
242 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
243 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1,a2,a3,a4,a5,a6,a7)
246 Возвращает data
```

<a id="sym-1759707"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 256 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST с фрагментами · строки 256–270

```
258 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
259 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1,a2,a3,a4,a5,a6,a7,a8)
262 Возвращает data
```

<a id="sym-1759708"></a>

## boost::detail::heap_new_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 272 · function

```
T * boost::detail::heap_new_impl(A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST с фрагментами · строки 272–286

```
274 Объявляет — void* const heap_memory=allocate_raw_heap_memory(sizeof(T));
275 Операция — BOOST_TRY { T* const data=new (heap_memory) T(a1,a2,a3,a4,a5,a6,a7,a8,a9)
278 Возвращает data
```

<a id="sym-1759709"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 290 · function

```
T * boost::detail::heap_new(A1 const & a1)
```

AST · строки 290–293

```
292 Возвращает heap_new_impl<T,A1 const&>(a1)
```

<a id="sym-1759710"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 295 · function

```
T * boost::detail::heap_new(A1 & a1)
```

AST · строки 295–298

```
297 Возвращает heap_new_impl<T,A1&>(a1)
```

<a id="sym-1759711"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 301 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2)
```

AST · строки 301–304

```
303 Возвращает heap_new_impl<T,A1 const&,A2 const&>(a1,a2)
```

<a id="sym-1759712"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 306 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2)
```

AST · строки 306–309

```
308 Возвращает heap_new_impl<T,A1&,A2 const&>(a1,a2)
```

<a id="sym-1759713"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 311 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2)
```

AST · строки 311–314

```
313 Возвращает heap_new_impl<T,A1 const&,A2&>(a1,a2)
```

<a id="sym-1759714"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 316 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2)
```

AST · строки 316–319

```
318 Возвращает heap_new_impl<T,A1&,A2&>(a1,a2)
```

<a id="sym-1759715"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 322 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 322–325

```
324 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3 const&>(a1,a2,a3)
```

<a id="sym-1759716"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 327 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 const & a3)
```

AST · строки 327–330

```
329 Возвращает heap_new_impl<T,A1&,A2 const&,A3 const&>(a1,a2,a3)
```

<a id="sym-1759717"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 332 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 const & a3)
```

AST · строки 332–335

```
334 Возвращает heap_new_impl<T,A1 const&,A2&,A3 const&>(a1,a2,a3)
```

<a id="sym-1759718"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 337 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 const & a3)
```

AST · строки 337–340

```
339 Возвращает heap_new_impl<T,A1&,A2&,A3 const&>(a1,a2,a3)
```

<a id="sym-1759719"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 343 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 & a3)
```

AST · строки 343–346

```
345 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3&>(a1,a2,a3)
```

<a id="sym-1759720"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 348 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 & a3)
```

AST · строки 348–351

```
350 Возвращает heap_new_impl<T,A1&,A2 const&,A3&>(a1,a2,a3)
```

<a id="sym-1759721"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 353 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 & a3)
```

AST · строки 353–356

```
355 Возвращает heap_new_impl<T,A1 const&,A2&,A3&>(a1,a2,a3)
```

<a id="sym-1759722"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 358 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 & a3)
```

AST · строки 358–361

```
360 Возвращает heap_new_impl<T,A1&,A2&,A3&>(a1,a2,a3)
```

<a id="sym-1759723"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 364 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 364–367

```
366 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3 const&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759724"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 369 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 369–372

```
371 Возвращает heap_new_impl<T,A1&,A2 const&,A3 const&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759725"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 374 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 const & a3,A4 const & a4)
```

AST · строки 374–377

```
376 Возвращает heap_new_impl<T,A1 const&,A2&,A3 const&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759726"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 379 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 const & a3,A4 const & a4)
```

AST · строки 379–382

```
381 Возвращает heap_new_impl<T,A1&,A2&,A3 const&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759727"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 385 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 & a3,A4 const & a4)
```

AST · строки 385–388

```
387 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759728"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 390 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 & a3,A4 const & a4)
```

AST · строки 390–393

```
392 Возвращает heap_new_impl<T,A1&,A2 const&,A3&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759729"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 395 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 & a3,A4 const & a4)
```

AST · строки 395–398

```
397 Возвращает heap_new_impl<T,A1 const&,A2&,A3&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759730"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 400 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 & a3,A4 const & a4)
```

AST · строки 400–403

```
402 Возвращает heap_new_impl<T,A1&,A2&,A3&,A4 const&>(a1,a2,a3,a4)
```

<a id="sym-1759731"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 405 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 const & a3,A4 & a4)
```

AST · строки 405–408

```
407 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3 const&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759732"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 410 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 const & a3,A4 & a4)
```

AST · строки 410–413

```
412 Возвращает heap_new_impl<T,A1&,A2 const&,A3 const&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759733"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 415 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 const & a3,A4 & a4)
```

AST · строки 415–418

```
417 Возвращает heap_new_impl<T,A1 const&,A2&,A3 const&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759734"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 420 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 const & a3,A4 & a4)
```

AST · строки 420–423

```
422 Возвращает heap_new_impl<T,A1&,A2&,A3 const&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759735"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 426 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 const & a2,A3 & a3,A4 & a4)
```

AST · строки 426–429

```
428 Возвращает heap_new_impl<T,A1 const&,A2 const&,A3&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759736"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 431 · function

```
T * boost::detail::heap_new(A1 & a1,A2 const & a2,A3 & a3,A4 & a4)
```

AST · строки 431–434

```
433 Возвращает heap_new_impl<T,A1&,A2 const&,A3&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759737"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 436 · function

```
T * boost::detail::heap_new(A1 const & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 436–439

```
438 Возвращает heap_new_impl<T,A1 const&,A2&,A3&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759738"></a>

## boost::detail::heap_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 441 · function

```
T * boost::detail::heap_new(A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 441–444

```
443 Возвращает heap_new_impl<T,A1&,A2&,A3&,A4&>(a1,a2,a3,a4)
```

<a id="sym-1759739"></a>

## boost::detail::heap_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 449 · function

```
void boost::detail::heap_delete(T * data)
```

AST · строки 449–453

```
451 Вызывает data->~T()
452 Вызывает free_raw_heap_memory(data)
```

<a id="sym-1759740"></a>

## boost::detail::do_heap_delete::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_heap_alloc.hpp, строка 458 · function

```
void boost::detail::do_heap_delete::operator ()(T * data) const
```

Передаёт управление detail::heap_delete с аргументами data. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает detail::heap_delete(data)
```

<a id="sym-1759741"></a>

## boost::detail::win32::create_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 88 · function

```
handle boost::detail::win32::create_event(const char * mutex_name,event_type type,initial_event_state state)
```

AST · строки 88–109

```
97 Ветка препроцессора — #if !defined(BOOST_NO_ANSI_APIS)
98   Объявляет — handle const res = ::boost::winapi::CreateEventA(0, type, state, mutex_name);
99   Ветка препроцессора — #elif BOOST_USE_WINAPI_VERSION < BOOST_WINAPI_VERSION_VISTA
100     Объявляет — handle const res = ::boost::winapi::CreateEventW(0, type, state, mutex_name);
101     Ветка препроцессора — #else
102       Объявляет — handle const res = ::boost::winapi::CreateEventExW( 0, mutex_name, (type ? create_event_manual_reset : 0) | (state ? create_event_initial_set : 0), event_all_access);
108 Возвращает res
```

<a id="sym-1759742"></a>

## boost::detail::win32::create_anonymous_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 111 · function

```
handle boost::detail::win32::create_anonymous_event(event_type type,initial_event_state state)
```

AST · строки 111–119

```
113 Объявляет — handle const res = create_event(0, type, state);
114 Если (!res)
116   Вызывает boost::throw_exception(thread_resource_error())
118 Возвращает res
```

<a id="sym-1759743"></a>

## boost::detail::win32::create_anonymous_semaphore_nothrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 121 · function

```
handle boost::detail::win32::create_anonymous_semaphore_nothrow(long initial_count,long max_count)
```

AST · строки 121–133

```
123 Ветка препроцессора — #if !defined(BOOST_NO_ANSI_APIS)
124   Объявляет — handle const res=::boost::winapi::CreateSemaphoreA(0,initial_count,max_count,0);
125   Ветка препроцессора — #else
126     Ветка препроцессора — #if BOOST_USE_WINAPI_VERSION < BOOST_WINAPI_VERSION_VISTA
127       Объявляет — handle const res=::boost::winapi::CreateSemaphoreEx(0,initial_count,max_count,0,0);
128       Ветка препроцессора — #else
129         Объявляет — handle const res=::boost::winapi::CreateSemaphoreExW(0,initial_count,max_count,0,0,semaphore_all_access);
132 Возвращает res
```

<a id="sym-1759744"></a>

## boost::detail::win32::create_anonymous_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 135 · function

```
handle boost::detail::win32::create_anonymous_semaphore(long initial_count,long max_count)
```

AST · строки 135–143

```
137 Объявляет — handle const res=create_anonymous_semaphore_nothrow(initial_count,max_count);
138 Если (!res)
140   Вызывает boost::throw_exception(thread_resource_error())
142 Возвращает res
```

<a id="sym-1759745"></a>

## boost::detail::win32::duplicate_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 145 · function

```
handle boost::detail::win32::duplicate_handle(handle source)
```

AST · строки 145–156

```
147 Объявляет — handle const current_process=::boost::winapi::GetCurrentProcess();
148 Объявляет — long const same_access_flag=2;
149 Объявляет — handle new_handle=0;
150 Объявляет — bool const success=::boost::winapi::DuplicateHandle(current_process,source,current_process,&new_handle,0,false,same_access_flag)!=0;
151 Если (!success)
153   Вызывает boost::throw_exception(thread_resource_error())
155 Возвращает new_handle
```

<a id="sym-1759746"></a>

## boost::detail::win32::release_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 158 · function

```
void boost::detail::win32::release_semaphore(handle semaphore,long count)
```

AST · строки 158–161

```
160 Вызывает BOOST_VERIFY(::boost::winapi::ReleaseSemaphore(semaphore,count,0)!=0)
```

<a id="sym-1759747"></a>

## boost::detail::win32::get_system_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 163 · function

```
void boost::detail::win32::get_system_info(system_info * info)
```

AST · строки 163–170

```
165 Ветка препроцессора — #if BOOST_PLAT_WINDOWS_RUNTIME
166   Вызывает ::boost::winapi::GetNativeSystemInfo(info)
167   Ветка препроцессора — #else
168     Вызывает ::boost::winapi::GetSystemInfo(info)
```

<a id="sym-1759748"></a>

## boost::detail::win32::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 172 · function

```
void boost::detail::win32::sleep(unsigned long milliseconds)
```

AST · строки 172–190

```
174 Если (milliseconds == 0)
176   Ветка препроцессора — #if BOOST_PLAT_WINDOWS_RUNTIME
177     Вызывает std::this_thread::yield()
178     Ветка препроцессора — #else
179       Вызывает ::boost::winapi::Sleep(0)
182 Иначе
184   Ветка препроцессора — #if BOOST_PLAT_WINDOWS_RUNTIME
185     Вызывает ::boost::winapi::WaitForSingleObjectEx(::boost::winapi::GetCurrentThread(), milliseconds, 0)
186     Ветка препроцессора — #else
187       Вызывает ::boost::winapi::Sleep(milliseconds)
```

<a id="sym-1759749"></a>

## boost::detail::win32::scoped_winrt_thread::scoped_winrt_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 196 · function

```
boost::detail::win32::scoped_winrt_thread::scoped_winrt_thread()
```

AST · строки 196–197

```
196 Инициализирует — : m_completionHandle(invalid_handle_value)
197 Пустое тело функции.
```

<a id="sym-1759750"></a>

## boost::detail::win32::scoped_winrt_thread::~scoped_winrt_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 199 · function

```
boost::detail::win32::scoped_winrt_thread::~scoped_winrt_thread()
```

AST · строки 199–205

```
201 Если (m_completionHandle != ::boost::detail::win32::invalid_handle_value)
203   Вызывает ::boost::winapi::CloseHandle(m_completionHandle)
```

<a id="sym-1759751"></a>

## boost::detail::win32::scoped_winrt_thread::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 208 · prototype

```
bool boost::detail::win32::scoped_winrt_thread::start(thread_func address,void * parameter,unsigned int * thrdId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759752"></a>

## boost::detail::win32::scoped_winrt_thread::waitable_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 210 · function

```
handle boost::detail::win32::scoped_winrt_thread::waitable_handle() const
```

AST · строки 210–214

```
212 Вызывает BOOST_ASSERT(m_completionHandle != ::boost::detail::win32::invalid_handle_value)
213 Возвращает m_completionHandle
```

<a id="sym-1759753"></a>

## boost::detail::win32::handle_manager::handle_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 224 · prototype

```
boost::detail::win32::handle_manager::handle_manager(handle_manager &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759754"></a>

## boost::detail::win32::handle_manager::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 225 · prototype

```
handle_manager & boost::detail::win32::handle_manager::operator =(handle_manager &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759755"></a>

## boost::detail::win32::handle_manager::cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 227 · function

```
void boost::detail::win32::handle_manager::cleanup()
```

AST · строки 227–233

```
229 Если (handle_to_manage && handle_to_manage!=invalid_handle_value)
231   Вызывает BOOST_VERIFY(::boost::winapi::CloseHandle(handle_to_manage))
```

<a id="sym-1759756"></a>

## boost::detail::win32::handle_manager::handle_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 236 · function

```
boost::detail::win32::handle_manager::handle_manager(handle handle_to_manage_)
```

AST · строки 236–238

```
236 Инициализирует — : handle_to_manage(handle_to_manage_)
238 Пустое тело функции.
```

<a id="sym-1759757"></a>

## boost::detail::win32::handle_manager::handle_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 239 · function

```
boost::detail::win32::handle_manager::handle_manager()
```

AST · строки 239–241

```
239 Инициализирует — : handle_to_manage(0)
241 Пустое тело функции.
```

<a id="sym-1759758"></a>

## boost::detail::win32::handle_manager::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 243 · function

```
handle_manager & boost::detail::win32::handle_manager::operator =(handle new_handle)
```

Границы Ctags · строки 243–248

```
245 Вызывает cleanup()
246 Записывает в handle_to_manage значение new_handle
247 Возвращает *this
```

<a id="sym-1759759"></a>

## boost::detail::win32::handle_manager::operator handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 250 · function

```
boost::detail::win32::handle_manager::operator handle() const
```

Границы Ctags · строки 250–253

```
252 Возвращает handle_to_manage
```

<a id="sym-1759760"></a>

## boost::detail::win32::handle_manager::duplicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 255 · function

```
handle boost::detail::win32::handle_manager::duplicate() const
```

Возвращает результат duplicate_handle с аргументами handle_to_manage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает duplicate_handle(handle_to_manage)
```

<a id="sym-1759761"></a>

## boost::detail::win32::handle_manager::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 260 · function

```
void boost::detail::win32::handle_manager::swap(handle_manager & other)
```

Передаёт управление std::swap с аргументами handle_to_manage,other.handle_to_manage. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает std::swap(handle_to_manage,other.handle_to_manage)
```

<a id="sym-1759762"></a>

## boost::detail::win32::handle_manager::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 265 · function

```
handle boost::detail::win32::handle_manager::release()
```

AST · строки 265–270

```
267 Объявляет — handle const res=handle_to_manage;
268 Записывает в handle_to_manage значение 0
269 Возвращает res
```

<a id="sym-1759763"></a>

## boost::detail::win32::handle_manager::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 272 · function

```
bool boost::detail::win32::handle_manager::operator !() const
```

Возвращает результат применения оператора ! к handle_to_manage.

AST · строки 272–275

```
274 Возвращает !handle_to_manage
```

<a id="sym-1759764"></a>

## boost::detail::win32::handle_manager::~handle_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 277 · function

```
boost::detail::win32::handle_manager::~handle_manager()
```

Передаёт управление cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает cleanup()
```

<a id="sym-1759765"></a>

## boost::detail::win32::_interlockedbittestandset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 295 · prototype

```
unsigned char boost::detail::win32::_interlockedbittestandset(long * a,long b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 307](symbols-1760.md#sym-1759767)

<a id="sym-1759766"></a>

## boost::detail::win32::_interlockedbittestandreset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 296 · prototype

```
unsigned char boost::detail::win32::_interlockedbittestandreset(long * a,long b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 312](symbols-1760.md#sym-1759768)

<a id="sym-1759767"></a>

## boost::detail::win32::interlocked_bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 305 · function

```
bool boost::detail::win32::interlocked_bit_test_and_set(long * x,long bit)
```

AST · строки 305–308

```
307 Возвращает _interlockedbittestandset(x,bit)!=0
```

<a id="sym-1759768"></a>

## boost::detail::win32::interlocked_bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 310 · function

```
bool boost::detail::win32::interlocked_bit_test_and_reset(long * x,long bit)
```

AST · строки 310–313

```
312 Возвращает _interlockedbittestandreset(x,bit)!=0
```

<a id="sym-1759769"></a>

## boost::detail::win32::interlocked_bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 326 · function

```
bool boost::detail::win32::interlocked_bit_test_and_set(long * x,long bit)
```

AST с фрагментами · строки 326–347

```
328 Ветка препроцессора — #ifndef BOOST_INTEL_CXX_VERSION
329   Фрагмент с неоднозначным синтаксисом — __asm
330   Объявляет — mov eax,bit;
331   Объявляет — mov edx,x;
332   Объявляет — lock bts [edx],eax;
333   Объявляет — setc al;
334   Операция — ;
335   Ветка препроцессора — #else
336     Объявляет — bool ret;
337     Фрагмент с неоднозначным синтаксисом — __asm
338     Объявляет — mov eax,bit mov edx,x lock bts [edx],eax setc al mov ret, al
343     Операция — ;
344     Возвращает ret
```

<a id="sym-1759770"></a>

## boost::detail::win32::interlocked_bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 349 · function

```
bool boost::detail::win32::interlocked_bit_test_and_reset(long * x,long bit)
```

AST с фрагментами · строки 349–370

```
351 Ветка препроцессора — #ifndef BOOST_INTEL_CXX_VERSION
352   Фрагмент с неоднозначным синтаксисом — __asm
353   Объявляет — mov eax,bit;
354   Объявляет — mov edx,x;
355   Объявляет — lock btr [edx],eax;
356   Объявляет — setc al;
357   Операция — ;
358   Ветка препроцессора — #else
359     Объявляет — bool ret;
360     Фрагмент с неоднозначным синтаксисом — __asm
361     Объявляет — mov eax,bit mov edx,x lock btr [edx],eax setc al mov ret, al
366     Операция — ;
367     Возвращает ret
```

<a id="sym-1759771"></a>

## boost::detail::win32::interlocked_bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 386 · function

```
bool boost::detail::win32::interlocked_bit_test_and_set(long * x,long bit)
```

AST · строки 386–401

```
388 Объявляет — long const value=1<<bit;
389 Объявляет — long old=*x;
390 Тело цикла — do
392   Объявляет — long const current=BOOST_INTERLOCKED_COMPARE_EXCHANGE(x,old|value,old);
393   Если (current==old)
395     Выходит из ближайшего цикла или switch — break;
397   Записывает в old значение current
390 Условие продолжения — (true)
400 Возвращает (old&value)!=0
```

<a id="sym-1759772"></a>

## boost::detail::win32::interlocked_bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/win32/thread_primitives.hpp, строка 403 · function

```
bool boost::detail::win32::interlocked_bit_test_and_reset(long * x,long bit)
```

AST · строки 403–418

```
405 Объявляет — long const value=1<<bit;
406 Объявляет — long old=*x;
407 Тело цикла — do
409   Объявляет — long const current=BOOST_INTERLOCKED_COMPARE_EXCHANGE(x,old&~value,old);
410   Если (current==old)
412     Выходит из ближайшего цикла или switch — break;
414   Записывает в old значение current
407 Условие продолжения — (true)
417 Возвращает (old&value)!=0
```

<a id="sym-1759773"></a>

## boost::with_lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/with_lock_guard.hpp, строка 49 · function

```
boost::result_of<Function (Args...)>::type boost::with_lock_guard(Lockable & m,BOOST_FWD_REF (Function)func,BOOST_FWD_REF (Args)...args)
```

AST · строки 49–57

```
55 Объявляет — boost::lock_guard<Lockable> lock(m);
56 Возвращает func(boost::forward<Args>(args)...)
```

<a id="sym-1759774"></a>

## boost::xtime::operator system_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/xtime.hpp, строка 47 · function

```
boost::xtime::operator system_time() const
```

Границы Ctags с фрагментами · строки 47–56

```
49 Фрагмент с неоднозначным синтаксисом — return boost::posix_time::from_time_t(0)+ boost::posix_time::seconds(static_cast<long>(sec))+
51 Ветка препроцессора — #ifdef BOOST_DATE_TIME_HAS_NANOSECONDS
52   Вызывает boost::posix_time::nanoseconds(nsec)
53   Ветка препроцессора — #else
54     Вызывает boost::posix_time::microseconds((nsec+500)/1000)
```

<a id="sym-1759775"></a>

## boost::get_xtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/xtime.hpp, строка 60 · function

```
::boost::xtime boost::get_xtime(boost::system_time const & abs_time)
```

AST · строки 60–68

```
62 Объявляет — ::boost::xtime res;
63 Объявляет — boost::posix_time::time_duration const time_since_epoch=abs_time-boost::posix_time::from_time_t(0);
65 Записывает в res.sec значение static_cast< ::boost::xtime::xtime_sec_t>(time_since_epoch.total_seconds())
66 Записывает в res.nsec значение static_cast< ::boost::xtime::xtime_nsec_t>(time_since_epoch.fractional_seconds()*(1000000000/time_since_epoch.ticks_per_second()))
67 Возвращает res
```

<a id="sym-1759776"></a>

## boost::xtime_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/xtime.hpp, строка 70 · function

```
int boost::xtime_get(struct::boost::xtime * xtp,int clock_type)
```

AST · строки 70–78

```
72 Если (clock_type == TIME_UTC_)
74   Записывает в *xtp значение get_xtime(get_system_time())
75   Возвращает clock_type
77 Возвращает 0
```

<a id="sym-1759777"></a>

## boost::xtime_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/thread/xtime.hpp, строка 81 · function

```
int boost::xtime_cmp(const::boost::xtime & xt1,const::boost::xtime & xt2)
```

AST · строки 81–87

```
83 Если (xt1.sec == xt2.sec)
84   Возвращает (int)(xt1.nsec - xt2.nsec)
85 Иначе
86   Возвращает (xt1.sec > xt2.sec) ? 1 : -1
```

<a id="sym-1759778"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 41 · prototype

```
BOOST_NORETURN void boost::throw_exception(std::exception const & e)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-1610.md#sym-1609679) · [строка 275](symbols-1610.md#sym-1609730) · [строка 161](symbols-1610.md#sym-1609808) · [строка 96](symbols-1610.md#sym-1609811)

<a id="sym-1759779"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 42 · prototype

```
BOOST_NORETURN void boost::throw_exception(std::exception const & e,boost::source_location const & loc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-1610.md#sym-1609679) · [строка 275](symbols-1610.md#sym-1609730) · [строка 161](symbols-1610.md#sym-1609808) · [строка 96](symbols-1610.md#sym-1609811)

<a id="sym-1759780"></a>

## boost::detail::wrapexcept_is_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 54 · prototype

```
wrapexcept_s1 boost::detail::wrapexcept_is_convertible(T *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759781"></a>

## boost::detail::wrapexcept_is_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 55 · prototype

```
wrapexcept_s2 boost::detail::wrapexcept_is_convertible(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759782"></a>

## boost::wrapexcept::deleter::~deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 81 · function

```
boost::wrapexcept::deleter::~deleter()
```

AST · строки 81–81

```
81 Операция — delete p_
```

<a id="sym-1759783"></a>

## boost::wrapexcept::copy_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 86 · function

```
void boost::wrapexcept::copy_from(void const *)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1759784"></a>

## boost::wrapexcept::copy_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 90 · function

```
void boost::wrapexcept::copy_from(boost::exception const * p)
```

AST · строки 90–93

```
92 Записывает в static_cast<boost::exception&>( *this ) значение *p
```

<a id="sym-1759785"></a>

## boost::wrapexcept::wrapexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 97 · function

```
boost::wrapexcept::wrapexcept(E const & e)
```

AST · строки 97–100

```
97 Инициализирует — : E( e )
99 Вызывает copy_from( &e )
```

<a id="sym-1759786"></a>

## boost::wrapexcept::wrapexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 102 · function

```
boost::wrapexcept::wrapexcept(E const & e,boost::source_location const & loc)
```

AST · строки 102–110

```
102 Инициализирует — : E( e )
104 Вызывает copy_from( &e )
106 Вызывает set_info( *this, throw_file( loc.file_name() ) )
107 Вызывает set_info( *this, throw_line( static_cast<int>( loc.line() ) ) )
108 Вызывает set_info( *this, throw_function( loc.function_name() ) )
109 Вызывает set_info( *this, throw_column( static_cast<int>( loc.column() ) ) )
```

<a id="sym-1759787"></a>

## boost::wrapexcept::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 112 · function

```
boost::exception_detail::clone_base const * boost::wrapexcept::clone() const
```

Границы Ctags · строки 112–121

```
114 Объявляет — wrapexcept * p = new wrapexcept( *this );
115 Объявляет — deleter del = { p };
117 Вызывает boost::exception_detail::copy_boost_exception( p, this )
119 Записывает в del.p_ значение BOOST_NULLPTR
120 Возвращает p
```

<a id="sym-1759788"></a>

## boost::wrapexcept::rethrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 123 · function

```
void boost::wrapexcept::rethrow() const
```

AST · строки 123–134

```
125 Ветка препроцессора — #if defined( BOOST_NO_EXCEPTIONS )
127   Вызывает boost::throw_exception( *this )
129   Ветка препроцессора — #else
131     Выбрасывает исключение — throw *this;
```

<a id="sym-1759789"></a>

## boost::throw_exception_assert_compatibility

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 140 · function

```
void boost::throw_exception_assert_compatibility(std::exception const &)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1759790"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 148 · function

```
BOOST_NORETURN void boost::throw_exception(E const & e)
```

AST · строки 148–152

```
150 Вызывает throw_exception_assert_compatibility( e )
151 Выбрасывает исключение — throw e;
```

<a id="sym-1759791"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 154 · function

```
BOOST_NORETURN void boost::throw_exception(E const & e,boost::source_location const &)
```

AST · строки 154–158

```
156 Вызывает throw_exception_assert_compatibility( e )
157 Выбрасывает исключение — throw e;
```

<a id="sym-1759792"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 162 · function

```
BOOST_NORETURN void boost::throw_exception(E const & e)
```

AST · строки 162–166

```
164 Вызывает throw_exception_assert_compatibility( e )
165 Выбрасывает исключение — throw wrapexcept<E>( e );
```

<a id="sym-1759793"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 168 · function

```
BOOST_NORETURN void boost::throw_exception(E const & e,boost::source_location const & loc)
```

AST · строки 168–172

```
170 Вызывает throw_exception_assert_compatibility( e )
171 Выбрасывает исключение — throw wrapexcept<E>( e, loc );
```

<a id="sym-1759794"></a>

## boost::detail::throw_location::throw_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 196 · function

```
boost::detail::throw_location::throw_location(boost::source_location const & loc)
```

AST · строки 196–198

```
196 Инициализирует — : location_( loc )
197 Пустое тело функции.
```

<a id="sym-1759795"></a>

## boost::detail::with_throw_location::with_throw_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 205 · function

```
boost::detail::with_throw_location::with_throw_location(E const & e,boost::source_location const & loc)
```

AST · строки 205–207

```
205 Инициализирует — : E( e ), throw_location( loc )
206 Пустое тело функции.
```

<a id="sym-1759796"></a>

## boost::detail::with_throw_location::with_throw_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 211 · function

```
boost::detail::with_throw_location::with_throw_location(E && e,boost::source_location const & loc)
```

AST · строки 211–213

```
211 Инициализирует — : E( std::move( e ) ), throw_location( loc )
212 Пустое тело функции.
```

<a id="sym-1759797"></a>

## boost::throw_with_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 224 · function

```
BOOST_NORETURN void boost::throw_with_location(E && e,boost::source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 224–228

```
226 Вызывает throw_exception_assert_compatibility( e )
227 Выбрасывает исключение — throw detail::with_throw_location<typename std::decay<E>::type>( std::forward<E>( e ), loc );
```

<a id="sym-1759798"></a>

## boost::throw_with_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 232 · function

```
BOOST_NORETURN void boost::throw_with_location(E const & e,boost::source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 232–236

```
234 Вызывает throw_exception_assert_compatibility( e )
235 Выбрасывает исключение — throw detail::with_throw_location<E>( e, loc );
```

<a id="sym-1759799"></a>

## boost::throw_with_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 242 · function

```
BOOST_NORETURN void boost::throw_with_location(E const & e,boost::source_location const & loc=BOOST_CURRENT_LOCATION)
```

Передаёт управление boost::throw_exception с аргументами  e, loc . Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает boost::throw_exception( e, loc )
```

<a id="sym-1759800"></a>

## boost::get_throw_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/throw_exception.hpp, строка 251 · function

```
boost::source_location boost::get_throw_location(E const & e)
```

AST · строки 251–274

```
253 Ветка препроцессора — #if defined(BOOST_NO_RTTI)
255   Операция — (void)e
256   Возвращает boost::source_location()
258   Ветка препроцессора — #else
260     Если ( detail::throw_location const* pl = dynamic_cast< detail::throw_location const* >( &e ) )
262       Возвращает pl->location_
264     Иначе
264       Если ( boost::exception const* px = dynamic_cast< boost::exception const* >( &e ) )
266         Возвращает exception_detail::get_exception_throw_location( *px )
268       Иначе
270         Возвращает boost::source_location()
```

<a id="sym-1759801"></a>

## boost::timer::timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer.hpp, строка 54 · function

```
boost::timer::timer()
```

AST · строки 54–54

```
54 Записывает в _start_time значение std::clock()
```

<a id="sym-1759802"></a>

## boost::timer::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer.hpp, строка 58 · function

```
void boost::timer::restart()
```

AST · строки 58–58

```
58 Записывает в _start_time значение std::clock()
```

<a id="sym-1759803"></a>

## boost::timer::elapsed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer.hpp, строка 59 · function

```
double boost::timer::elapsed() const
```

AST · строки 59–60

```
60 Возвращает double(std::clock() - _start_time) / CLOCKS_PER_SEC
```

<a id="sym-1759804"></a>

## boost::timer::elapsed_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer.hpp, строка 62 · function

```
double boost::timer::elapsed_max() const
```

AST · строки 62–68

```
66 Возвращает (double((std::numeric_limits<std::clock_t>::max)()) - double(_start_time)) / double(CLOCKS_PER_SEC)
```

<a id="sym-1759805"></a>

## boost::timer::elapsed_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer.hpp, строка 70 · function

```
double boost::timer::elapsed_min() const
```

AST · строки 70–71

```
71 Возвращает double(1)/double(CLOCKS_PER_SEC)
```

<a id="sym-1759806"></a>

## boost::timer::progress_display::progress_display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 27 · prototype

```
boost::timer::progress_display::progress_display(progress_display const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759807"></a>

## boost::timer::progress_display::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 28 · prototype

```
progress_display & boost::timer::progress_display::operator =(progress_display const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759808"></a>

## boost::timer::progress_display::progress_display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 31 · function

```
boost::timer::progress_display::progress_display(unsigned long expected_count_,std::ostream & os=std::cout,const std::string & s1="\n",const std::string & s2="",const std::string & s3="")
```

AST · строки 31–37

```
37 Инициализирует — : m_os(os), m_s1(s1), m_s2(s2), m_s3(s3)
37 Вызывает restart(expected_count_)
```

<a id="sym-1759809"></a>

## boost::timer::progress_display::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 39 · function

```
void boost::timer::progress_display::restart(unsigned long expected_count_)
```

AST · строки 39–51

```
43 Записывает в _count значение _next_tic_count = _tic = 0
44 Записывает в _expected_count значение expected_count_
46 Операция — m_os << m_s1 << "0%   10   20   30   40   50   60   70   80   90   100%\n" << m_s2 << "|----|----|----|----|----|----|----|----|----|----|" << std::endl // endl implies flush, which ensures display << m_s3
50 Если ( !_expected_count )
50   Записывает в _expected_count значение 1
```

<a id="sym-1759810"></a>

## boost::timer::progress_display::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 53 · function

```
unsigned long boost::timer::progress_display::operator +=(unsigned long increment)
```

AST · строки 53–60

```
58 Если ( (_count += increment) >= _next_tic_count )
58   Вызывает display_tic()
59 Возвращает _count
```

<a id="sym-1759811"></a>

## boost::timer::progress_display::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 62 · function

```
unsigned long boost::timer::progress_display::operator ++()
```

AST · строки 62–62

```
62 Возвращает operator+=( 1 )
```

<a id="sym-1759812"></a>

## boost::timer::progress_display::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 63 · function

```
unsigned long boost::timer::progress_display::count() const
```

AST · строки 63–63

```
63 Возвращает _count
```

<a id="sym-1759813"></a>

## boost::timer::progress_display::expected_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 64 · function

```
unsigned long boost::timer::progress_display::expected_count() const
```

AST · строки 64–64

```
64 Возвращает _expected_count
```

<a id="sym-1759814"></a>

## boost::timer::progress_display::display_tic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/progress_display.hpp, строка 74 · function

```
void boost::timer::progress_display::display_tic()
```

AST · строки 74–88

```
79 Объявляет — unsigned int tics_needed = static_cast<unsigned int>((static_cast<double>(_count) / static_cast<double>(_expected_count)) * 50.0);
81 Тело цикла — do
81   Операция — m_os << '*' << std::flush
81 Условие продолжения — ( ++_tic < tics_needed )
82 Записывает в _next_tic_count значение static_cast<unsigned long>((_tic/50.0) * static_cast<double>(_expected_count))
84 Если ( _count == _expected_count )
85   Если ( _tic < 51 )
85     Операция — m_os << '*'
86   Операция — m_os << std::endl
```

<a id="sym-1759815"></a>

## boost::timer::cpu_times::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 41 · function

```
void boost::timer::cpu_times::clear()
```

AST · строки 41–41

```
41 Записывает в wall значение user = system = 0
```

<a id="sym-1759816"></a>

## boost::timer::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 47 · prototype

```
BOOST_TIMER_DECL std::string boost::timer::format(const cpu_times & times,short places,const std::string & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759817"></a>

## boost::timer::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 50 · prototype

```
BOOST_TIMER_DECL std::string boost::timer::format(const cpu_times & times,short places=default_places)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759818"></a>

## boost::timer::cpu_timer::cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 59 · function

```
boost::timer::cpu_timer::cpu_timer()
```

Передаёт управление start без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 59–59

```
59 Вызывает start()
```

<a id="sym-1759819"></a>

## boost::timer::cpu_timer::is_stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 62 · function

```
bool boost::timer::cpu_timer::is_stopped() const
```

AST · строки 62–62

```
62 Возвращает m_is_stopped
```

<a id="sym-1759820"></a>

## boost::timer::cpu_timer::elapsed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 63 · prototype

```
cpu_times boost::timer::cpu_timer::elapsed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1759821"></a>

## boost::timer::cpu_timer::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 64 · function

```
std::string boost::timer::cpu_timer::format(short places,const std::string & format) const
```

AST · строки 64–65

```
65 Возвращает ::boost::timer::format(elapsed(), places, format)
```

<a id="sym-1759822"></a>

## boost::timer::cpu_timer::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 66 · function

```
std::string boost::timer::cpu_timer::format(short places=default_places) const
```

AST · строки 66–67

```
67 Возвращает ::boost::timer::format(elapsed(), places)
```

<a id="sym-1759823"></a>

## boost::timer::cpu_timer::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 69 · prototype

```
void boost::timer::cpu_timer::start()
```

Комментарий исходника

```
actions
```

<a id="sym-1759824"></a>

## boost::timer::cpu_timer::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 70 · prototype

```
void boost::timer::cpu_timer::stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759825"></a>

## boost::timer::cpu_timer::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 71 · prototype

```
void boost::timer::cpu_timer::resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759826"></a>

## boost::timer::auto_cpu_timer::auto_cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 89 · prototype

```
boost::timer::auto_cpu_timer::auto_cpu_timer(short places=default_places)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759827"></a>

## boost::timer::auto_cpu_timer::auto_cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 90 · prototype

```
boost::timer::auto_cpu_timer::auto_cpu_timer(short places,const std::string & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759828"></a>

## boost::timer::auto_cpu_timer::auto_cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 91 · prototype

```
boost::timer::auto_cpu_timer::auto_cpu_timer(const std::string & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759829"></a>

## boost::timer::auto_cpu_timer::auto_cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 92 · function

```
boost::timer::auto_cpu_timer::auto_cpu_timer(std::ostream & os,short places,const std::string & format)
```

AST · строки 92–95

```
94 Инициализирует — : m_places(places), m_os(&os), m_format(format)
95 Вызывает start()
```

<a id="sym-1759830"></a>

## boost::timer::auto_cpu_timer::auto_cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 96 · prototype

```
boost::timer::auto_cpu_timer::auto_cpu_timer(std::ostream & os,short places=default_places)
```

Реализация для этой записи пока не установлена.

<a id="sym-1759831"></a>

## boost::timer::auto_cpu_timer::auto_cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 97 · function

```
boost::timer::auto_cpu_timer::auto_cpu_timer(std::ostream & os,const std::string & format)
```

AST · строки 97–99

```
98 Инициализирует — : m_places(default_places), m_os(&os), m_format(format)
99 Вызывает start()
```

<a id="sym-1759832"></a>

## boost::timer::auto_cpu_timer::~auto_cpu_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 101 · prototype

```
boost::timer::auto_cpu_timer::~auto_cpu_timer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759833"></a>

## boost::timer::auto_cpu_timer::ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 107 · function

```
std::ostream & boost::timer::auto_cpu_timer::ostream() const
```

Границы Ctags · строки 107–107

```
107 Возвращает *m_os
```

<a id="sym-1759834"></a>

## boost::timer::auto_cpu_timer::places

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 108 · function

```
short boost::timer::auto_cpu_timer::places() const
```

AST · строки 108–108

```
108 Возвращает m_places
```

<a id="sym-1759835"></a>

## boost::timer::auto_cpu_timer::format_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 109 · function

```
const std::string & boost::timer::auto_cpu_timer::format_string() const
```

Границы Ctags · строки 109–109

```
109 Возвращает m_format
```

<a id="sym-1759836"></a>

## boost::timer::auto_cpu_timer::report

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/timer/timer.hpp, строка 112 · prototype

```
void boost::timer::auto_cpu_timer::report()
```

Комментарий исходника

```
actions
```

<a id="sym-1759837"></a>

## boost::escaped_list_error::escaped_list_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 91 · function

```
boost::escaped_list_error::escaped_list_error(const std::string & what_arg)
```

AST · строки 91–91

```
91 Инициализирует — :std::runtime_error(what_arg)
91 Пустое тело функции.
```

<a id="sym-1759838"></a>

## boost::escaped_list_separator::char_eq::char_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 105 · function

```
boost::escaped_list_separator::char_eq::char_eq(Char e)
```

AST · строки 105–105

```
105 Инициализирует — :e_(e)
105 Пустое тело функции.
```

<a id="sym-1759839"></a>

## boost::escaped_list_separator::char_eq::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 106 · function

```
bool boost::escaped_list_separator::char_eq::operator ()(Char c)
```

Возвращает результат Traits::eq с аргументами e_,c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–108

```
107 Возвращает Traits::eq(e_,c)
```

<a id="sym-1759840"></a>

## boost::escaped_list_separator::is_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 115 · function

```
bool boost::escaped_list_separator::is_escape(Char e)
```

AST · строки 115–118

```
116 Объявляет — char_eq f(e);
117 Возвращает std::find_if(escape_.begin(),escape_.end(),f)!=escape_.end()
```

<a id="sym-1759841"></a>

## boost::escaped_list_separator::is_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 119 · function

```
bool boost::escaped_list_separator::is_c(Char e)
```

AST · строки 119–122

```
120 Объявляет — char_eq f(e);
121 Возвращает std::find_if(c_.begin(),c_.end(),f)!=c_.end()
```

<a id="sym-1759842"></a>

## boost::escaped_list_separator::is_quote

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 123 · function

```
bool boost::escaped_list_separator::is_quote(Char e)
```

AST · строки 123–126

```
124 Объявляет — char_eq f(e);
125 Возвращает std::find_if(quote_.begin(),quote_.end(),f)!=quote_.end()
```

<a id="sym-1759843"></a>

## boost::escaped_list_separator::do_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 128 · function

```
void boost::escaped_list_separator::do_escape(iterator & next,iterator end,Token & tok)
```

AST · строки 128–149

```
129 Если (++next == end)
130   Вызывает BOOST_THROW_EXCEPTION(escaped_list_error(std::string("cannot end with escape")))
131 Если (Traits::eq(*next,'n'))
132   Обновляет tok операцией += с '\n'
133   Завершает вызов без значения
135 Иначе
135   Если (is_quote(*next))
136     Обновляет tok операцией += с *next
137     Завершает вызов без значения
139   Иначе
139     Если (is_c(*next))
140       Обновляет tok операцией += с *next
141       Завершает вызов без значения
143     Иначе
143       Если (is_escape(*next))
144         Обновляет tok операцией += с *next
145         Завершает вызов без значения
147       Иначе
148         Вызывает BOOST_THROW_EXCEPTION(escaped_list_error(std::string("unknown escape sequence")))
```

<a id="sym-1759844"></a>

## boost::escaped_list_separator::escaped_list_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 153 · function

```
boost::escaped_list_separator::escaped_list_separator(Char e='\\',Char c=',',Char q='\"')
```

AST · строки 153–155

```
155 Инициализирует — : escape_(1,e), c_(1,c), quote_(1,q), last_(false)
155 Пустое тело функции.
```

<a id="sym-1759845"></a>

## boost::escaped_list_separator::escaped_list_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 157 · function

```
boost::escaped_list_separator::escaped_list_separator(string_type e,string_type c,string_type q)
```

AST · строки 157–158

```
158 Инициализирует — : escape_(e), c_(c), quote_(q), last_(false)
158 Пустое тело функции.
```

<a id="sym-1759846"></a>

## boost::escaped_list_separator::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 160 · function

```
void boost::escaped_list_separator::reset()
```

Выполняет присваивание last_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в last_ значение false
```

<a id="sym-1759847"></a>

## boost::escaped_list_separator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 163 · function

```
bool boost::escaped_list_separator::operator ()(InputIterator & next,InputIterator end,Token & tok)
```

AST · строки 163–199

```
164 Объявляет — bool bInQuote = false;
165 Записывает в tok значение Token()
167 Если (next == end)
168   Если (last_)
169     Записывает в last_ значение false
170     Возвращает true
172   Иначе
173     Возвращает false
175 Записывает в last_ значение false
176 Цикл — for (;next != end;++next)
177   Если (is_escape(*next))
178     Вызывает do_escape(next,end,tok)
180   Иначе
180     Если (is_c(*next))
181       Если (!bInQuote)
183         Операция — ++next
186         Записывает в last_ значение true
187         Возвращает true
189       Иначе
189         Обновляет tok операцией += с *next
191     Иначе
191       Если (is_quote(*next))
192         Записывает в bInQuote значение !bInQuote
194       Иначе
195         Обновляет tok операцией += с *next
198 Возвращает true
```

<a id="sym-1759848"></a>

## boost::tokenizer_detail::traits_extension_details::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 219 · function

```
bool boost::tokenizer_detail::traits_extension_details::isspace(char_type c)
```

AST · строки 219–222

```
221 Возвращает std::iswspace(c) != 0
```

<a id="sym-1759849"></a>

## boost::tokenizer_detail::traits_extension_details::ispunct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 223 · function

```
bool boost::tokenizer_detail::traits_extension_details::ispunct(char_type c)
```

AST · строки 223–226

```
225 Возвращает std::iswpunct(c) != 0
```

<a id="sym-1759850"></a>

## boost::tokenizer_detail::traits_extension_details::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 232 · function

```
bool boost::tokenizer_detail::traits_extension_details::isspace(char_type c)
```

AST · строки 232–235

```
234 Возвращает std::isspace(c) != 0
```

<a id="sym-1759851"></a>

## boost::tokenizer_detail::traits_extension_details::ispunct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 236 · function

```
bool boost::tokenizer_detail::traits_extension_details::ispunct(char_type c)
```

AST · строки 236–239

```
238 Возвращает std::ispunct(c) != 0
```

<a id="sym-1759852"></a>

## boost::tokenizer_detail::traits_extension::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 249 · function

```
bool boost::tokenizer_detail::traits_extension::isspace(char_type c)
```

AST · строки 249–256

```
251 Ветка препроцессора — #if !defined(BOOST_NO_CWCTYPE)
252   Возвращает traits_extension_details<traits, sizeof(char_type)>::isspace(c)
253   Ветка препроцессора — #else
254     Возвращает static_cast< unsigned >(c) <= 255 && std::isspace(c) != 0
```

<a id="sym-1759853"></a>

## boost::tokenizer_detail::traits_extension::ispunct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 258 · function

```
bool boost::tokenizer_detail::traits_extension::ispunct(char_type c)
```

AST · строки 258–265

```
260 Ветка препроцессора — #if !defined(BOOST_NO_CWCTYPE)
261   Возвращает traits_extension_details<traits, sizeof(char_type)>::ispunct(c)
262   Ветка препроцессора — #else
263     Возвращает static_cast< unsigned >(c) <= 255 && std::ispunct(c) != 0
```

<a id="sym-1759854"></a>

## boost::tokenizer_detail::assign_or_plus_equal::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 282 · function

```
void boost::tokenizer_detail::assign_or_plus_equal::assign(Iterator b,Iterator e,Token & t)
```

Передаёт управление t.assign с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 282–284

```
283 Вызывает t.assign(b, e)
```

<a id="sym-1759855"></a>

## boost::tokenizer_detail::assign_or_plus_equal::plus_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 287 · function

```
void boost::tokenizer_detail::assign_or_plus_equal::plus_equal(Token &,const Value &)
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1759856"></a>

## boost::tokenizer_detail::assign_or_plus_equal::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 293 · function

```
void boost::tokenizer_detail::assign_or_plus_equal::clear(Token &)
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-1759857"></a>

## boost::tokenizer_detail::assign_or_plus_equal::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 299 · function

```
void boost::tokenizer_detail::assign_or_plus_equal::assign(Iterator,Iterator,Token &)
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-1759858"></a>

## boost::tokenizer_detail::assign_or_plus_equal::plus_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 301 · function

```
void boost::tokenizer_detail::assign_or_plus_equal::plus_equal(Token & t,const Value & v)
```

AST · строки 301–303

```
302 Обновляет t операцией += с v
```

<a id="sym-1759859"></a>

## boost::tokenizer_detail::assign_or_plus_equal::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 305 · function

```
void boost::tokenizer_detail::assign_or_plus_equal::clear(Token & t)
```

AST · строки 305–307

```
306 Записывает в t значение Token()
```

<a id="sym-1759860"></a>

## boost::offset_separator::offset_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 353 · function

```
boost::offset_separator::offset_separator(Iter begin,Iter end,bool wrap_offsets=true,bool return_partial_last=true)
```

AST · строки 353–357

```
355 Инициализирует — : offsets_(begin,end), current_offset_(0), wrap_offsets_(wrap_offsets), return_partial_last_(return_partial_last)
357 Пустое тело функции.
```

<a id="sym-1759861"></a>

## boost::offset_separator::offset_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 359 · function

```
boost::offset_separator::offset_separator()
```

AST · строки 359–361

```
360 Инициализирует — : offsets_(1,1), current_offset_(), wrap_offsets_(true), return_partial_last_(true)
361 Пустое тело функции.
```

<a id="sym-1759862"></a>

## boost::offset_separator::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 363 · function

```
void boost::offset_separator::reset()
```

Выполняет присваивание current_offset_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 363–365

```
364 Записывает в current_offset_ значение 0
```

<a id="sym-1759863"></a>

## boost::offset_separator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 368 · function

```
bool boost::offset_separator::operator ()(InputIterator & next,InputIterator end,Token & tok)
```

AST с фрагментами · строки 368–406

```
370 Операция — typedef tokenizer_detail::assign_or_plus_equal< BOOST_DEDUCED_TYPENAME tokenizer_detail::get_iterator_category< InputIterator >::iterator_category > assigner;
376 Вызывает BOOST_ASSERT(!offsets_.empty())
378 Вызывает assigner::clear(tok)
379 Объявляет — InputIterator start(next);
381 Если (next == end)
382   Возвращает false
384 Если (current_offset_ == offsets_.size())
386   Если (wrap_offsets_)
387     Записывает в current_offset_ значение 0
388   Иначе
389     Возвращает false
392 Объявляет — int c = offsets_[current_offset_];
393 Объявляет — int i = 0;
394 Цикл — for (; i < c; ++i)
395   Если (next == end)
395     Выходит из ближайшего цикла или switch — break;
396   Вызывает assigner::plus_equal(tok,*next++)
398 Вызывает assigner::assign(start,next,tok)
400 Если (!return_partial_last_)
401   Если (i < (c-1) )
402     Возвращает false
404 Операция — ++current_offset_
405 Возвращает true
```

<a id="sym-1759864"></a>

## boost::char_separator::char_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 435 · function

```
boost::char_separator::char_separator(const Char * dropped_delims,const Char * kept_delims=0,empty_token_policy empty_tokens=drop_empty_tokens)
```

AST · строки 435–447

```
438 Инициализирует — : m_dropped_delims(dropped_delims), m_use_ispunct(false), m_use_isspace(false), m_empty_tokens(empty_tokens), m_output_done(false)
445 Если (kept_delims)
446   Записывает в m_kept_delims значение kept_delims
```

<a id="sym-1759865"></a>

## boost::char_separator::char_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 451 · function

```
boost::char_separator::char_separator()
```

AST · строки 451–455

```
452 Инициализирует — : m_use_ispunct(true), m_use_isspace(true), m_empty_tokens(drop_empty_tokens), m_output_done(false)
455 Пустое тело функции.
```

<a id="sym-1759866"></a>

## boost::char_separator::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 457 · function

```
void boost::char_separator::reset()
```

AST · строки 457–457

```
457 Пустое тело функции.
```

<a id="sym-1759867"></a>

## boost::char_separator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 460 · function

```
bool boost::char_separator::operator ()(InputIterator & next,InputIterator end,Token & tok)
```

AST с фрагментами · строки 460–529

```
462 Операция — typedef tokenizer_detail::assign_or_plus_equal< BOOST_DEDUCED_TYPENAME tokenizer_detail::get_iterator_category< InputIterator >::iterator_category > assigner;
468 Вызывает assigner::clear(tok)
471 Если (m_empty_tokens == drop_empty_tokens)
472   Цикл — for (; next != end && is_dropped(*next); ++next)
475 Объявляет — InputIterator start(next);
477 Если (m_empty_tokens == drop_empty_tokens)
479   Если (next == end)
480     Возвращает false
484   Если (is_kept(*next))
485     Вызывает assigner::plus_equal(tok,*next)
486     Операция — ++next
487   Иначе
489     Цикл — for (; next != end && !is_dropped(*next) && !is_kept(*next); ++next)
490       Вызывает assigner::plus_equal(tok,*next)
492 Иначе
495   Если (next == end)
497     Если (m_output_done == false)
499       Записывает в m_output_done значение true
500       Вызывает assigner::assign(start,next,tok)
501       Возвращает true
503     Иначе
504       Возвращает false
507   Если (is_kept(*next))
508     Если (m_output_done == false)
509       Записывает в m_output_done значение true
510     Иначе
511       Вызывает assigner::plus_equal(tok,*next)
512       Операция — ++next
513       Записывает в m_output_done значение false
516   Иначе
516     Если (m_output_done == false && is_dropped(*next))
517       Записывает в m_output_done значение true
519     Иначе
520       Если (is_dropped(*next))
521         Записывает в start значение ++next
522       Цикл — for (; next != end && !is_dropped(*next) && !is_kept(*next); ++next)
523         Вызывает assigner::plus_equal(tok,*next)
524       Записывает в m_output_done значение true
527 Вызывает assigner::assign(start,next,tok)
528 Возвращает true
```

<a id="sym-1759868"></a>

## boost::char_separator::is_kept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 539 · function

```
bool boost::char_separator::is_kept(Char E) const
```

AST · строки 539–547

```
541 Если (m_kept_delims.length())
542   Возвращает m_kept_delims.find(E) != string_type::npos
543 Иначе
543   Если (m_use_ispunct)
544     Возвращает Traits::ispunct(E) != 0
545   Иначе
546     Возвращает false
```

<a id="sym-1759869"></a>

## boost::char_separator::is_dropped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 548 · function

```
bool boost::char_separator::is_dropped(Char E) const
```

AST · строки 548–556

```
550 Если (m_dropped_delims.length())
551   Возвращает m_dropped_delims.find(E) != string_type::npos
552 Иначе
552   Если (m_use_isspace)
553     Возвращает Traits::isspace(E) != 0
554   Иначе
555     Возвращает false
```

<a id="sym-1759870"></a>

## boost::char_delimiters_separator::is_ret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 583 · function

```
bool boost::char_delimiters_separator::is_ret(Char E) const
```

AST · строки 583–594

```
585 Если (returnable_.length())
586   Возвращает returnable_.find(E) != string_type::npos
587 Иначе
588   Если (no_ispunct_)
588     Возвращает false
589   Иначе
590     Объявляет — int r = Traits::ispunct(E);
591     Возвращает r != 0
```

<a id="sym-1759871"></a>

## boost::char_delimiters_separator::is_nonret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 595 · function

```
bool boost::char_delimiters_separator::is_nonret(Char E) const
```

AST · строки 595–606

```
597 Если (nonreturnable_.length())
598   Возвращает nonreturnable_.find(E) != string_type::npos
599 Иначе
600   Если (no_isspace_)
600     Возвращает false
601   Иначе
602     Объявляет — int r = Traits::isspace(E);
603     Возвращает r != 0
```

<a id="sym-1759872"></a>

## boost::char_delimiters_separator::char_delimiters_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 609 · function

```
boost::char_delimiters_separator::char_delimiters_separator(bool return_delims=false,const Char * returnable=0,const Char * nonreturnable=0)
```

AST · строки 609–615

```
612 Инициализирует — : returnable_(returnable ? returnable : string_type().c_str()), nonreturnable_(nonreturnable ? nonreturnable:string_type().c_str()), return_delims_(return_delims), no_ispunct_(returnable!=0), no_isspace_(nonreturnable!=0)
615 Пустое тело функции.
```

<a id="sym-1759873"></a>

## boost::char_delimiters_separator::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 617 · function

```
void boost::char_delimiters_separator::reset()
```

AST · строки 617–617

```
617 Пустое тело функции.
```

<a id="sym-1759874"></a>

## boost::char_delimiters_separator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_functions.hpp, строка 622 · function

```
bool boost::char_delimiters_separator::operator ()(InputIterator & next,InputIterator end,Token & tok)
```

AST · строки 622–647

```
623 Записывает в tok значение Token()
627 Цикл — for (;next!=end && ( is_nonret(*next) || (is_ret(*next) && !return_delims_ ) );++next)
630 Если (next == end)
631   Возвращает false
636 Если (is_ret(*next) && return_delims_)
637   Обновляет tok операцией += с *next
638   Операция — ++next
640 Иначе
642   Цикл — for (;next!=end && !is_nonret(*next) && !is_ret(*next);++next)
643     Обновляет tok операцией += с *next
646 Возвращает true
```

<a id="sym-1759875"></a>

## boost::token_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 53 · function

```
void boost::token_iterator::increment()
```

AST · строки 53–56

```
54 Вызывает BOOST_ASSERT(valid_)
55 Записывает в valid_ значение f_(begin_,end_,tok_)
```

<a id="sym-1759876"></a>

## boost::token_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 58 · function

```
const Type & boost::token_iterator::dereference() const
```

Границы Ctags · строки 58–61

```
59 Вызывает BOOST_ASSERT(valid_)
60 Возвращает tok_
```

<a id="sym-1759877"></a>

## boost::token_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 63 · function

```
bool boost::token_iterator::equal(const Other & a) const
```

AST · строки 63–68

```
64 Возвращает (a.valid_ && valid_) ?( (a.begin_==begin_) && (a.end_ == end_) ) :(a.valid_==valid_)
```

<a id="sym-1759878"></a>

## boost::token_iterator::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 70 · function

```
void boost::token_iterator::initialize()
```

AST · строки 70–75

```
71 Если (valid_)
71   Завершает вызов без значения
72 Вызывает f_.reset()
73 Записывает в valid_ значение (begin_ != end_)? f_(begin_,end_,tok_):false
```

<a id="sym-1759879"></a>

## boost::token_iterator::token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 77 · function

```
boost::token_iterator::token_iterator()
```

AST · строки 77–77

```
77 Инициализирует — :begin_(),end_(),valid_(false),tok_()
77 Пустое тело функции.
```

<a id="sym-1759880"></a>

## boost::token_iterator::token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 79 · function

```
boost::token_iterator::token_iterator(TokenizerFunc f,Iterator begin,Iterator e=Iterator ())
```

AST · строки 79–80

```
80 Инициализирует — : f_(f),begin_(begin),end_(e),valid_(false),tok_()
80 Вызывает initialize()
```

<a id="sym-1759881"></a>

## boost::token_iterator::token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 82 · function

```
boost::token_iterator::token_iterator(Iterator begin,Iterator e=Iterator ())
```

AST · строки 82–83

```
83 Инициализирует — : f_(),begin_(begin),end_(e),valid_(false),tok_()
83 Вызывает initialize()
```

<a id="sym-1759882"></a>

## boost::token_iterator::token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 86 · function

```
boost::token_iterator::token_iterator(token_iterator<TokenizerFunc,OtherIter,Type> const & t,typename enable_if_convertible<OtherIter,Iterator>::type * =0)
```

AST · строки 86–90

```
89 Инициализирует — : f_(t.tokenizer_function()),begin_(t.base()) ,end_(t.end()),valid_(!t.at_end()),tok_(t.current_token())
90 Пустое тело функции.
```

<a id="sym-1759883"></a>

## boost::token_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 92 · function

```
Iterator boost::token_iterator::base() const
```

AST · строки 92–92

```
92 Возвращает begin_
```

<a id="sym-1759884"></a>

## boost::token_iterator::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 94 · function

```
Iterator boost::token_iterator::end() const
```

AST · строки 94–94

```
94 Возвращает end_
```

<a id="sym-1759885"></a>

## boost::token_iterator::tokenizer_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 96 · function

```
TokenizerFunc boost::token_iterator::tokenizer_function() const
```

AST · строки 96–96

```
96 Возвращает f_
```

<a id="sym-1759886"></a>

## boost::token_iterator::current_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 98 · function

```
Type boost::token_iterator::current_token() const
```

AST · строки 98–98

```
98 Возвращает tok_
```

<a id="sym-1759887"></a>

## boost::token_iterator::at_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 100 · function

```
bool boost::token_iterator::at_end() const
```

Возвращает результат применения оператора ! к valid_.

AST · строки 100–100

```
100 Возвращает !valid_
```

<a id="sym-1759888"></a>

## boost::make_token_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/token_iterator.hpp, строка 123 · function

```
token_iterator_generator<TokenizerFunc,Iterator,Type>::type boost::make_token_iterator(Iterator begin,Iterator end,const TokenizerFunc & fun)
```

AST · строки 123–127

```
124 Операция — typedef typename token_iterator_generator<TokenizerFunc,Iterator,Type>::type ret_type;
126 Возвращает ret_type(fun,begin,end)
```

<a id="sym-1759889"></a>

## boost::tokenizer::tokenizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 53 · function

```
boost::tokenizer::tokenizer(Iterator first,Iterator last,const TokenizerFunc & f=TokenizerFunc ())
```

AST · строки 53–55

```
55 Инициализирует — : first_(first), last_(last), f_(f)
55 Пустое тело функции.
```

<a id="sym-1759890"></a>

## boost::tokenizer::tokenizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 58 · function

```
boost::tokenizer::tokenizer(const Container & c)
```

AST · строки 58–59

```
59 Инициализирует — : first_(c.begin()), last_(c.end()), f_()
59 Пустое тело функции.
```

<a id="sym-1759891"></a>

## boost::tokenizer::tokenizer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 62 · function

```
boost::tokenizer::tokenizer(const Container & c,const TokenizerFunc & f)
```

AST · строки 62–63

```
63 Инициализирует — : first_(c.begin()), last_(c.end()), f_(f)
63 Пустое тело функции.
```

<a id="sym-1759892"></a>

## boost::tokenizer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 65 · function

```
void boost::tokenizer::assign(Iterator first,Iterator last)
```

AST · строки 65–68

```
66 Записывает в first_ значение first
67 Записывает в last_ значение last
```

<a id="sym-1759893"></a>

## boost::tokenizer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 70 · function

```
void boost::tokenizer::assign(Iterator first,Iterator last,const TokenizerFunc & f)
```

AST · строки 70–73

```
71 Вызывает assign(first,last)
72 Записывает в f_ значение f
```

<a id="sym-1759894"></a>

## boost::tokenizer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 76 · function

```
void boost::tokenizer::assign(const Container & c)
```

AST · строки 76–78

```
77 Вызывает assign(c.begin(),c.end())
```

<a id="sym-1759895"></a>

## boost::tokenizer::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 82 · function

```
void boost::tokenizer::assign(const Container & c,const TokenizerFunc & f)
```

AST · строки 82–84

```
83 Вызывает assign(c.begin(),c.end(),f)
```

<a id="sym-1759896"></a>

## boost::tokenizer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 86 · function

```
iter boost::tokenizer::begin() const
```

Возвращает результат iter с аргументами f_,first_,last_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает iter(f_,first_,last_)
```

<a id="sym-1759897"></a>

## boost::tokenizer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tokenizer.hpp, строка 87 · function

```
iter boost::tokenizer::end() const
```

Возвращает результат iter с аргументами f_,last_,last_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает iter(f_,last_,last_)
```

<a id="sym-1759898"></a>

## boost::tuples::detail::cnull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 59 · function

```
const null_type boost::tuples::detail::cnull()
```

Возвращает результат null_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает null_type()
```

<a id="sym-1759899"></a>

## boost::tuples::detail::drop_front::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 104 · function

```
const type & boost::tuples::detail::drop_front::apply::call(const Tuple & tup)
```

Границы Ctags · строки 104–106

```
105 Возвращает next::call(tup).tail
```

<a id="sym-1759900"></a>

## boost::tuples::detail::drop_front::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 115 · function

```
const type & boost::tuples::detail::drop_front::apply::call(const Tuple & tup)
```

Границы Ctags · строки 115–117

```
116 Возвращает tup
```

<a id="sym-1759901"></a>

## boost::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 218 · function

```
access_traits<typename element<N,cons<HT,TT>>::type>::non_const_type boost::tuples::get(cons<HT,TT> & c)
```

Границы Ctags с фрагментами · строки 218–223

```
219 Операция — typedef BOOST_DEDUCED_TYPENAME detail::drop_front<N>::BOOST_NESTED_TEMPLATE
220 Объявляет — apply<cons<HT, TT> > impl;
221 Операция — typedef BOOST_DEDUCED_TYPENAME impl::type cons_element;
222 Возвращает const_cast<cons_element&>(impl::call(c)).head
```

<a id="sym-1759902"></a>

## boost::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 232 · function

```
access_traits<typename element<N,cons<HT,TT>>::type>::const_type boost::tuples::get(const cons<HT,TT> & c)
```

Границы Ctags с фрагментами · строки 232–236

```
233 Операция — typedef BOOST_DEDUCED_TYPENAME detail::drop_front<N>::BOOST_NESTED_TEMPLATE
234 Объявляет — apply<cons<HT, TT> > impl;
235 Возвращает impl::call(c).head
```

<a id="sym-1759903"></a>

## boost::tuples::detail::non_storeable_type::non_storeable_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 248 · prototype

```
boost::tuples::detail::non_storeable_type::non_storeable_type()
```

Реализация для этой записи пока не установлена.

<a id="sym-1759904"></a>

## boost::tuples::cons::get_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 275 · function

```
access_traits<stored_head_type>::non_const_type boost::tuples::cons::get_head()
```

AST · строки 275–275

```
275 Возвращает head
```

<a id="sym-1759905"></a>

## boost::tuples::cons::get_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 278 · function

```
access_traits<tail_type>::non_const_type boost::tuples::cons::get_tail()
```

AST · строки 278–278

```
278 Возвращает tail
```

<a id="sym-1759906"></a>

## boost::tuples::cons::get_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 281 · function

```
access_traits<stored_head_type>::const_type boost::tuples::cons::get_head() const
```

AST · строки 281–281

```
281 Возвращает head
```

<a id="sym-1759907"></a>

## boost::tuples::cons::get_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 284 · function

```
access_traits<tail_type>::const_type boost::tuples::cons::get_tail() const
```

AST · строки 284–284

```
284 Возвращает tail
```

<a id="sym-1759908"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 286 · function

```
boost::tuples::cons::cons()
```

AST · строки 286–286

```
286 Инициализирует — : head(), tail()
286 Пустое тело функции.
```

<a id="sym-1759909"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 294 · function

```
boost::tuples::cons::cons(typename access_traits<stored_head_type>::parameter_type h,const tail_type & t)
```

AST · строки 294–296

```
296 Инициализирует — : head (h), tail(t)
296 Пустое тело функции.
```

<a id="sym-1759910"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 300 · function

```
boost::tuples::cons::cons(T1 & t1,T2 & t2,T3 & t3,T4 & t4,T5 & t5,T6 & t6,T7 & t7,T8 & t8,T9 & t9,T10 & t10)
```

AST · строки 300–304

```
302 Инициализирует — : head (t1), tail (t2, t3, t4, t5, t6, t7, t8, t9, t10, detail::cnull())
304 Пустое тело функции.
```

<a id="sym-1759911"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 308 · function

```
boost::tuples::cons::cons(const null_type &,T2 & t2,T3 & t3,T4 & t4,T5 & t5,T6 & t6,T7 & t7,T8 & t8,T9 & t9,T10 & t10)
```

AST · строки 308–312

```
310 Инициализирует — : head (), tail (t2, t3, t4, t5, t6, t7, t8, t9, t10, detail::cnull())
312 Пустое тело функции.
```

<a id="sym-1759912"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 314 · function

```
boost::tuples::cons::cons(const cons & u)
```

AST · строки 314–314

```
314 Инициализирует — : head(u.head), tail(u.tail)
314 Пустое тело функции.
```

<a id="sym-1759913"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 317 · function

```
boost::tuples::cons::cons(const cons<HT2,TT2> & u)
```

AST · строки 317–317

```
317 Инициализирует — : head(u.head), tail(u.tail)
317 Пустое тело функции.
```

<a id="sym-1759914"></a>

## boost::tuples::cons::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 320 · function

```
cons & boost::tuples::cons::operator =(const cons<HT2,TT2> & u)
```

Границы Ctags · строки 320–322

```
321 Записывает в head значение u.head
321 Записывает в tail значение u.tail
321 Возвращает *this
```

<a id="sym-1759915"></a>

## boost::tuples::cons::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 326 · function

```
cons & boost::tuples::cons::operator =(const cons & u)
```

Границы Ctags · строки 326–328

```
327 Записывает в head значение u.head
327 Записывает в tail значение u.tail
327 Возвращает *this
```

<a id="sym-1759916"></a>

## boost::tuples::cons::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 331 · function

```
cons & boost::tuples::cons::operator =(const std::pair<T1,T2> & u)
```

Границы Ctags · строки 331–334

```
332 Вызывает BOOST_STATIC_ASSERT(length<cons>::value == 2)
333 Записывает в head значение u.first
333 Записывает в tail.head значение u.second
333 Возвращает *this
```

<a id="sym-1759917"></a>

## boost::tuples::cons::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 341 · function

```
access_traits<typename element<N,cons<HT,TT>>::type>::non_const_type boost::tuples::cons::get()
```

AST · строки 341–343

```
342 Возвращает boost::tuples::get<N>(*this)
```

<a id="sym-1759918"></a>

## boost::tuples::cons::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 349 · function

```
access_traits<typename element<N,cons<HT,TT>>::type>::const_type boost::tuples::cons::get() const
```

AST · строки 349–351

```
350 Возвращает boost::tuples::get<N>(*this)
```

<a id="sym-1759919"></a>

## boost::tuples::cons::get_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 366 · function

```
access_traits<stored_head_type>::non_const_type boost::tuples::cons::get_head()
```

AST · строки 366–366

```
366 Возвращает head
```

<a id="sym-1759920"></a>

## boost::tuples::cons::get_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 368 · function

```
null_type boost::tuples::cons::get_tail()
```

Возвращает результат null_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает null_type()
```

<a id="sym-1759921"></a>

## boost::tuples::cons::get_head

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 371 · function

```
access_traits<stored_head_type>::const_type boost::tuples::cons::get_head() const
```

AST · строки 371–371

```
371 Возвращает head
```

<a id="sym-1759922"></a>

## boost::tuples::cons::get_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 373 · function

```
const null_type boost::tuples::cons::get_tail() const
```

Возвращает результат null_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает null_type()
```

<a id="sym-1759923"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 376 · function

```
boost::tuples::cons::cons()
```

AST · строки 376–376

```
376 Инициализирует — : head()
376 Пустое тело функции.
```

<a id="sym-1759924"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 378 · function

```
boost::tuples::cons::cons(typename access_traits<stored_head_type>::parameter_type h,const null_type &=null_type ())
```

AST · строки 378–380

```
380 Инициализирует — : head (h)
380 Пустое тело функции.
```

<a id="sym-1759925"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 383 · function

```
boost::tuples::cons::cons(T1 & t1,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &)
```

AST · строки 383–386

```
386 Инициализирует — : head (t1)
386 Пустое тело функции.
```

<a id="sym-1759926"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 388 · function

```
boost::tuples::cons::cons(const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &,const null_type &)
```

AST · строки 388–392

```
392 Инициализирует — : head ()
392 Пустое тело функции.
```

<a id="sym-1759927"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 394 · function

```
boost::tuples::cons::cons(const cons & u)
```

AST · строки 394–394

```
394 Инициализирует — : head(u.head)
394 Пустое тело функции.
```

<a id="sym-1759928"></a>

## boost::tuples::cons::cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 397 · function

```
boost::tuples::cons::cons(const cons<HT2,null_type> & u)
```

AST · строки 397–397

```
397 Инициализирует — : head(u.head)
397 Пустое тело функции.
```

<a id="sym-1759929"></a>

## boost::tuples::cons::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 400 · function

```
cons & boost::tuples::cons::operator =(const cons<HT2,null_type> & u)
```

Границы Ctags · строки 400–401

```
401 Записывает в head значение u.head
401 Возвращает *this
```

<a id="sym-1759930"></a>

## boost::tuples::cons::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 405 · function

```
cons & boost::tuples::cons::operator =(const cons & u)
```

Границы Ctags · строки 405–405

```
405 Записывает в head значение u.head
405 Возвращает *this
```

<a id="sym-1759931"></a>

## boost::tuples::cons::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 411 · function

```
access_traits<typename element<N,self_type>::type>::non_const_type boost::tuples::cons::get()
```

AST · строки 411–413

```
412 Возвращает boost::tuples::get<N>(*this)
```

<a id="sym-1759932"></a>

## boost::tuples::cons::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 419 · function

```
access_traits<typename element<N,self_type>::type>::const_type boost::tuples::cons::get() const
```

AST · строки 419–421

```
420 Возвращает boost::tuples::get<N>(*this)
```

<a id="sym-1759933"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 490 · function

```
boost::tuples::tuple::tuple()
```

AST · строки 490–490

```
490 Пустое тело функции.
```

<a id="sym-1759934"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 492 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0)
```

AST · строки 492–495

```
493 Инициализирует — : inherited(t0, detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull())
495 Пустое тело функции.
```

<a id="sym-1759935"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 497 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1)
```

AST · строки 497–501

```
499 Инициализирует — : inherited(t0, t1, detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull())
501 Пустое тело функции.
```

<a id="sym-1759936"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 503 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1,typename access_traits<T2>::parameter_type t2)
```

AST · строки 503–508

```
506 Инициализирует — : inherited(t0, t1, t2, detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull())
508 Пустое тело функции.
```

<a id="sym-1759937"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 510 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1,typename access_traits<T2>::parameter_type t2,typename access_traits<T3>::parameter_type t3)
```

AST · строки 510–516

```
514 Инициализирует — : inherited(t0, t1, t2, t3, detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull())
516 Пустое тело функции.
```

<a id="sym-1759938"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 518 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1,typename access_traits<T2>::parameter_type t2,typename access_traits<T3>::parameter_type t3,typename access_traits<T4>::parameter_type t4)
```

AST · строки 518–524

```
523 Инициализирует — : inherited(t0, t1, t2, t3, t4, detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull())
524 Пустое тело функции.
```

<a id="sym-1759939"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 526 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1,typename access_traits<T2>::parameter_type t2,typename access_traits<T3>::parameter_type t3,typename access_traits<T4>::parameter_type t4,typename access_traits<T5>::parameter_type t5)
```

AST · строки 526–533

```
532 Инициализирует — : inherited(t0, t1, t2, t3, t4, t5, detail::cnull(), detail::cnull(), detail::cnull(), detail::cnull())
533 Пустое тело функции.
```

<a id="sym-1759940"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 535 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1,typename access_traits<T2>::parameter_type t2,typename access_traits<T3>::parameter_type t3,typename access_traits<T4>::parameter_type t4,typename access_traits<T5>::parameter_type t5,typename access_traits<T6>::parameter_type t6)
```

AST · строки 535–543

```
542 Инициализирует — : inherited(t0, t1, t2, t3, t4, t5, t6, detail::cnull(), detail::cnull(), detail::cnull())
543 Пустое тело функции.
```

<a id="sym-1759941"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 545 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1,typename access_traits<T2>::parameter_type t2,typename access_traits<T3>::parameter_type t3,typename access_traits<T4>::parameter_type t4,typename access_traits<T5>::parameter_type t5,typename access_traits<T6>::parameter_type t6,typename access_traits<T7>::parameter_type t7)
```

AST · строки 545–554

```
553 Инициализирует — : inherited(t0, t1, t2, t3, t4, t5, t6, t7, detail::cnull(), detail::cnull())
554 Пустое тело функции.
```

<a id="sym-1759942"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 556 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1,typename access_traits<T2>::parameter_type t2,typename access_traits<T3>::parameter_type t3,typename access_traits<T4>::parameter_type t4,typename access_traits<T5>::parameter_type t5,typename access_traits<T6>::parameter_type t6,typename access_traits<T7>::parameter_type t7,typename access_traits<T8>::parameter_type t8)
```

AST · строки 556–565

```
565 Инициализирует — : inherited(t0, t1, t2, t3, t4, t5, t6, t7, t8, detail::cnull())
565 Пустое тело функции.
```

<a id="sym-1759943"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 567 · function

```
boost::tuples::tuple::tuple(typename access_traits<T0>::parameter_type t0,typename access_traits<T1>::parameter_type t1,typename access_traits<T2>::parameter_type t2,typename access_traits<T3>::parameter_type t3,typename access_traits<T4>::parameter_type t4,typename access_traits<T5>::parameter_type t5,typename access_traits<T6>::parameter_type t6,typename access_traits<T7>::parameter_type t7,typename access_traits<T8>::parameter_type t8,typename access_traits<T9>::parameter_type t9)
```

AST · строки 567–577

```
577 Инициализирует — : inherited(t0, t1, t2, t3, t4, t5, t6, t7, t8, t9)
577 Пустое тело функции.
```

<a id="sym-1759944"></a>

## boost::tuples::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 581 · function

```
boost::tuples::tuple::tuple(const cons<U1,U2> & p)
```

AST · строки 581–581

```
581 Инициализирует — : inherited(p)
581 Пустое тело функции.
```

<a id="sym-1759945"></a>

## boost::tuples::tuple::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 584 · function

```
tuple & boost::tuples::tuple::operator =(const cons<U1,U2> & k)
```

Границы Ctags · строки 584–587

```
585 Вызывает inherited::operator=(k)
586 Возвращает *this
```

<a id="sym-1759946"></a>

## boost::tuples::tuple::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 590 · function

```
tuple & boost::tuples::tuple::operator =(const std::pair<U1,U2> & k)
```

Границы Ctags · строки 590–595

```
591 Вызывает BOOST_STATIC_ASSERT(length<tuple>::value == 2)
592 Записывает в this->head значение k.first
593 Записывает в this->tail.head значение k.second
594 Возвращает *this
```

<a id="sym-1759947"></a>

## boost::tuples::detail::swallow_assign::swallow_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 615 · function

```
boost::tuples::detail::swallow_assign::swallow_assign(ignore_t (*)(ignore_t))
```

AST · строки 615–615

```
615 Пустое тело функции.
```

<a id="sym-1759948"></a>

## boost::tuples::detail::swallow_assign::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 617 · function

```
swallow_assign const & boost::tuples::detail::swallow_assign::operator =(const T &) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 617–619

```
618 Возвращает *this
```

<a id="sym-1759949"></a>

## boost::tuples::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 626 · function

```
detail::ignore_t boost::tuples::ignore(detail::ignore_t)
```

AST · строки 626–626

```
626 Возвращает 0
```

<a id="sym-1759950"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 742 · function

```
tuple<> boost::tuples::make_tuple()
```

AST · строки 742–744

```
743 Возвращает tuple<>()
```

<a id="sym-1759951"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 748 · function

```
detail::make_tuple_mapper<T0>::type boost::tuples::make_tuple(const T0 & t0)
```

AST · строки 748–751

```
749 Операция — typedef typename detail::make_tuple_mapper<T0>::type t;
750 Возвращает t(t0)
```

<a id="sym-1759952"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 755 · function

```
detail::make_tuple_mapper<T0,T1>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1)
```

AST · строки 755–758

```
756 Операция — typedef typename detail::make_tuple_mapper<T0, T1>::type t;
757 Возвращает t(t0, t1)
```

<a id="sym-1759953"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 762 · function

```
detail::make_tuple_mapper<T0,T1,T2>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1,const T2 & t2)
```

AST · строки 762–765

```
763 Операция — typedef typename detail::make_tuple_mapper<T0, T1, T2>::type t;
764 Возвращает t(t0, t1, t2)
```

<a id="sym-1759954"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 769 · function

```
detail::make_tuple_mapper<T0,T1,T2,T3>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1,const T2 & t2,const T3 & t3)
```

AST · строки 769–772

```
770 Операция — typedef typename detail::make_tuple_mapper<T0, T1, T2, T3>::type t;
771 Возвращает t(t0, t1, t2, t3)
```

<a id="sym-1759955"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 776 · function

```
detail::make_tuple_mapper<T0,T1,T2,T3,T4>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4)
```

AST · строки 776–780

```
778 Операция — typedef typename detail::make_tuple_mapper<T0, T1, T2, T3, T4>::type t;
779 Возвращает t(t0, t1, t2, t3, t4)
```

<a id="sym-1759956"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 784 · function

```
detail::make_tuple_mapper<T0,T1,T2,T3,T4,T5>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5)
```

AST · строки 784–788

```
786 Операция — typedef typename detail::make_tuple_mapper<T0, T1, T2, T3, T4, T5>::type t;
787 Возвращает t(t0, t1, t2, t3, t4, t5)
```

<a id="sym-1759957"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 792 · function

```
detail::make_tuple_mapper<T0,T1,T2,T3,T4,T5,T6>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6)
```

AST · строки 792–797

```
794 Операция — typedef typename detail::make_tuple_mapper <T0, T1, T2, T3, T4, T5, T6>::type t;
796 Возвращает t(t0, t1, t2, t3, t4, t5, t6)
```

<a id="sym-1759958"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 802 · function

```
detail::make_tuple_mapper<T0,T1,T2,T3,T4,T5,T6,T7>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7)
```

AST · строки 802–807

```
804 Операция — typedef typename detail::make_tuple_mapper <T0, T1, T2, T3, T4, T5, T6, T7>::type t;
806 Возвращает t(t0, t1, t2, t3, t4, t5, t6, t7)
```

<a id="sym-1759959"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 813 · function

```
detail::make_tuple_mapper<T0,T1,T2,T3,T4,T5,T6,T7,T8>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8)
```

AST · строки 813–819

```
816 Операция — typedef typename detail::make_tuple_mapper <T0, T1, T2, T3, T4, T5, T6, T7, T8>::type t;
818 Возвращает t(t0, t1, t2, t3, t4, t5, t6, t7, t8)
```

<a id="sym-1759960"></a>

## boost::tuples::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 825 · function

```
detail::make_tuple_mapper<T0,T1,T2,T3,T4,T5,T6,T7,T8,T9>::type boost::tuples::make_tuple(const T0 & t0,const T1 & t1,const T2 & t2,const T3 & t3,const T4 & t4,const T5 & t5,const T6 & t6,const T7 & t7,const T8 & t8,const T9 & t9)
```

AST · строки 825–831

```
828 Операция — typedef typename detail::make_tuple_mapper <T0, T1, T2, T3, T4, T5, T6, T7, T8, T9>::type t;
830 Возвращает t(t0, t1, t2, t3, t4, t5, t6, t7, t8, t9)
```

<a id="sym-1759961"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 875 · function

```
detail::tie_mapper<T0>::type boost::tuples::tie(T0 & t0)
```

AST · строки 875–878

```
876 Операция — typedef typename detail::tie_mapper<T0>::type t;
877 Возвращает t(t0)
```

<a id="sym-1759962"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 882 · function

```
detail::tie_mapper<T0,T1>::type boost::tuples::tie(T0 & t0,T1 & t1)
```

AST · строки 882–885

```
883 Операция — typedef typename detail::tie_mapper<T0, T1>::type t;
884 Возвращает t(t0, t1)
```

<a id="sym-1759963"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 889 · function

```
detail::tie_mapper<T0,T1,T2>::type boost::tuples::tie(T0 & t0,T1 & t1,T2 & t2)
```

AST · строки 889–892

```
890 Операция — typedef typename detail::tie_mapper<T0, T1, T2>::type t;
891 Возвращает t(t0, t1, t2)
```

<a id="sym-1759964"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 896 · function

```
detail::tie_mapper<T0,T1,T2,T3>::type boost::tuples::tie(T0 & t0,T1 & t1,T2 & t2,T3 & t3)
```

AST · строки 896–899

```
897 Операция — typedef typename detail::tie_mapper<T0, T1, T2, T3>::type t;
898 Возвращает t(t0, t1, t2, t3)
```

<a id="sym-1759965"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 903 · function

```
detail::tie_mapper<T0,T1,T2,T3,T4>::type boost::tuples::tie(T0 & t0,T1 & t1,T2 & t2,T3 & t3,T4 & t4)
```

AST · строки 903–907

```
905 Операция — typedef typename detail::tie_mapper<T0, T1, T2, T3, T4>::type t;
906 Возвращает t(t0, t1, t2, t3, t4)
```

<a id="sym-1759966"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 911 · function

```
detail::tie_mapper<T0,T1,T2,T3,T4,T5>::type boost::tuples::tie(T0 & t0,T1 & t1,T2 & t2,T3 & t3,T4 & t4,T5 & t5)
```

AST · строки 911–915

```
913 Операция — typedef typename detail::tie_mapper<T0, T1, T2, T3, T4, T5>::type t;
914 Возвращает t(t0, t1, t2, t3, t4, t5)
```

<a id="sym-1759967"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 919 · function

```
detail::tie_mapper<T0,T1,T2,T3,T4,T5,T6>::type boost::tuples::tie(T0 & t0,T1 & t1,T2 & t2,T3 & t3,T4 & t4,T5 & t5,T6 & t6)
```

AST · строки 919–924

```
921 Операция — typedef typename detail::tie_mapper <T0, T1, T2, T3, T4, T5, T6>::type t;
923 Возвращает t(t0, t1, t2, t3, t4, t5, t6)
```

<a id="sym-1759968"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 929 · function

```
detail::tie_mapper<T0,T1,T2,T3,T4,T5,T6,T7>::type boost::tuples::tie(T0 & t0,T1 & t1,T2 & t2,T3 & t3,T4 & t4,T5 & t5,T6 & t6,T7 & t7)
```

AST · строки 929–934

```
931 Операция — typedef typename detail::tie_mapper <T0, T1, T2, T3, T4, T5, T6, T7>::type t;
933 Возвращает t(t0, t1, t2, t3, t4, t5, t6, t7)
```

<a id="sym-1759969"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 940 · function

```
detail::tie_mapper<T0,T1,T2,T3,T4,T5,T6,T7,T8>::type boost::tuples::tie(T0 & t0,T1 & t1,T2 & t2,T3 & t3,T4 & t4,T5 & t5,T6 & t6,T7 & t7,T8 & t8)
```

AST · строки 940–946

```
943 Операция — typedef typename detail::tie_mapper <T0, T1, T2, T3, T4, T5, T6, T7, T8>::type t;
945 Возвращает t(t0, t1, t2, t3, t4, t5, t6, t7, t8)
```

<a id="sym-1759970"></a>

## boost::tuples::tie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 952 · function

```
detail::tie_mapper<T0,T1,T2,T3,T4,T5,T6,T7,T8,T9>::type boost::tuples::tie(T0 & t0,T1 & t1,T2 & t2,T3 & t3,T4 & t4,T5 & t5,T6 & t6,T7 & t7,T8 & t8,T9 & t9)
```

AST · строки 952–958

```
955 Операция — typedef typename detail::tie_mapper <T0, T1, T2, T3, T4, T5, T6, T7, T8, T9>::type t;
957 Возвращает t(t0, t1, t2, t3, t4, t5, t6, t7, t8, t9)
```

<a id="sym-1759971"></a>

## boost::tuples::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 962 · prototype

```
void boost::tuples::swap(tuple<T0,T1,T2,T3,T4,T5,T6,T7,T8,T9> & lhs,tuple<T0,T1,T2,T3,T4,T5,T6,T7,T8,T9> & rhs)
```

[Разбор связанной реализации](symbols-1760.md#sym-1759975)

<a id="sym-1759972"></a>

## boost::tuples::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 964 · function

```
void boost::tuples::swap(null_type &,null_type &)
```

AST · строки 964–964

```
964 Пустое тело функции.
```

<a id="sym-1759973"></a>

## boost::tuples::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 966 · function

```
void boost::tuples::swap(cons<HH,null_type> & lhs,cons<HH,null_type> & rhs)
```

AST · строки 966–968

```
967 Вызывает ::boost::core::invoke_swap(lhs.head, rhs.head)
```

<a id="sym-1759974"></a>

## boost::tuples::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 970 · function

```
void boost::tuples::swap(cons<HH,TT> & lhs,cons<HH,TT> & rhs)
```

AST · строки 970–973

```
971 Вызывает ::boost::core::invoke_swap(lhs.head, rhs.head)
972 Вызывает ::boost::tuples::swap(lhs.tail, rhs.tail)
```

<a id="sym-1759975"></a>

## boost::tuples::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/detail/tuple_basic.hpp, строка 976 · function

```
void boost::tuples::swap(tuple<T0,T1,T2,T3,T4,T5,T6,T7,T8,T9> & lhs,tuple<T0,T1,T2,T3,T4,T5,T6,T7,T8,T9> & rhs)
```

AST · строки 976–981

```
978 Операция — typedef tuple<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9> tuple_type;
979 Операция — typedef typename tuple_type::inherited base;
980 Вызывает ::boost::tuples::swap(static_cast<base&>(lhs), static_cast<base&>(rhs))
```

<a id="sym-1759976"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple.hpp, строка 48 · function

```
tuples::access_traits<typename tuples::element<N,tuples::cons<HT,TT>>::type>::non_const_type boost::get(tuples::cons<HT,TT> & c)
```

AST · строки 48–50

```
49 Возвращает tuples::get<N,HT,TT>(c)
```

<a id="sym-1759977"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple.hpp, строка 58 · function

```
tuples::access_traits<typename tuples::element<N,tuples::cons<HT,TT>>::type>::const_type boost::get(const tuples::cons<HT,TT> & c)
```

AST · строки 58–60

```
59 Возвращает tuples::get<N,HT,TT>(c)
```

<a id="sym-1759978"></a>

## boost::tuples::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 38 · function

```
bool boost::tuples::operator ==(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1759979"></a>

## boost::tuples::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 39 · function

```
bool boost::tuples::operator >=(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1759980"></a>

## boost::tuples::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 40 · function

```
bool boost::tuples::operator <=(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1759981"></a>

## boost::tuples::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 41 · function

```
bool boost::tuples::operator !=(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1759982"></a>

## boost::tuples::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 42 · function

```
bool boost::tuples::operator <(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1759983"></a>

## boost::tuples::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 43 · function

```
bool boost::tuples::operator >(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1759984"></a>

## boost::tuples::detail::eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 54 · function

```
bool boost::tuples::detail::eq(const T1 & lhs,const T2 & rhs)
```

AST · строки 54–57

```
55 Возвращает lhs.get_head() == rhs.get_head() && eq(lhs.get_tail(), rhs.get_tail())
```

<a id="sym-1759985"></a>

## boost::tuples::detail::eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 59 · function

```
bool boost::tuples::detail::eq(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1759986"></a>

## boost::tuples::detail::neq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 62 · function

```
bool boost::tuples::detail::neq(const T1 & lhs,const T2 & rhs)
```

AST · строки 62–65

```
63 Возвращает lhs.get_head() != rhs.get_head() || neq(lhs.get_tail(), rhs.get_tail())
```

<a id="sym-1759987"></a>

## boost::tuples::detail::neq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 67 · function

```
bool boost::tuples::detail::neq(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1759988"></a>

## boost::tuples::detail::lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 70 · function

```
bool boost::tuples::detail::lt(const T1 & lhs,const T2 & rhs)
```

AST · строки 70–74

```
71 Возвращает lhs.get_head() < rhs.get_head() || ( !(rhs.get_head() < lhs.get_head()) && lt(lhs.get_tail(), rhs.get_tail()))
```

<a id="sym-1759989"></a>

## boost::tuples::detail::lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 76 · function

```
bool boost::tuples::detail::lt(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1759990"></a>

## boost::tuples::detail::gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 79 · function

```
bool boost::tuples::detail::gt(const T1 & lhs,const T2 & rhs)
```

AST · строки 79–83

```
80 Возвращает lhs.get_head() > rhs.get_head() || ( !(rhs.get_head() > lhs.get_head()) && gt(lhs.get_tail(), rhs.get_tail()))
```

<a id="sym-1759991"></a>

## boost::tuples::detail::gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 85 · function

```
bool boost::tuples::detail::gt(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-1759992"></a>

## boost::tuples::detail::lte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 88 · function

```
bool boost::tuples::detail::lte(const T1 & lhs,const T2 & rhs)
```

AST · строки 88–92

```
89 Возвращает lhs.get_head() <= rhs.get_head() && ( !(rhs.get_head() <= lhs.get_head()) || lte(lhs.get_tail(), rhs.get_tail()))
```

<a id="sym-1759993"></a>

## boost::tuples::detail::lte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 94 · function

```
bool boost::tuples::detail::lte(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1759994"></a>

## boost::tuples::detail::gte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 97 · function

```
bool boost::tuples::detail::gte(const T1 & lhs,const T2 & rhs)
```

AST · строки 97–101

```
98 Возвращает lhs.get_head() >= rhs.get_head() && ( !(rhs.get_head() >= lhs.get_head()) || gte(lhs.get_tail(), rhs.get_tail()))
```

<a id="sym-1759995"></a>

## boost::tuples::detail::gte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 103 · function

```
bool boost::tuples::detail::gte(const null_type &,const null_type &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-1759996"></a>

## boost::tuples::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 111 · function

```
bool boost::tuples::operator ==(const cons<T1,T2> & lhs,const cons<S1,S2> & rhs)
```

AST · строки 111–117

```
114 Вызывает BOOST_STATIC_ASSERT(length<T2>::value == length<S2>::value)
116 Возвращает detail::eq(lhs, rhs)
```

<a id="sym-1759997"></a>

## boost::tuples::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 122 · function

```
bool boost::tuples::operator !=(const cons<T1,T2> & lhs,const cons<S1,S2> & rhs)
```

AST · строки 122–129

```
126 Вызывает BOOST_STATIC_ASSERT(length<T2>::value == length<S2>::value)
128 Возвращает detail::neq(lhs, rhs)
```

<a id="sym-1759998"></a>

## boost::tuples::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 133 · function

```
bool boost::tuples::operator <(const cons<T1,T2> & lhs,const cons<S1,S2> & rhs)
```

AST · строки 133–139

```
136 Вызывает BOOST_STATIC_ASSERT(length<T2>::value == length<S2>::value)
138 Возвращает detail::lt(lhs, rhs)
```

<a id="sym-1759999"></a>

## boost::tuples::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 143 · function

```
bool boost::tuples::operator >(const cons<T1,T2> & lhs,const cons<S1,S2> & rhs)
```

AST · строки 143–149

```
146 Вызывает BOOST_STATIC_ASSERT(length<T2>::value == length<S2>::value)
148 Возвращает detail::gt(lhs, rhs)
```

<a id="sym-1760000"></a>

## boost::tuples::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/tuple/tuple_comparison.hpp, строка 153 · function

```
bool boost::tuples::operator <=(const cons<T1,T2> & lhs,const cons<S1,S2> & rhs)
```

AST · строки 153–159

```
156 Вызывает BOOST_STATIC_ASSERT(length<T2>::value == length<S2>::value)
158 Возвращает detail::lte(lhs, rhs)
```

