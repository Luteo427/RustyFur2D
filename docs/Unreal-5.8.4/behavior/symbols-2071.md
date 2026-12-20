# Записи 2070001–2071000

[По модулям](README.md) · [Предыдущий том](symbols-2070.md) · [Следующий том](symbols-2072.md)

<a id="sym-2070001"></a>

## absl::cordrep_testing::MakeExternal::Rep::Rep::__anon61f131270102

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 61 · function

```
absl::cordrep_testing::MakeExternal::Rep::Rep::__anon61f131270102(cord_internal::CordRepExternal* self)
```

Лямбда AST · строки 61–63

```
61 Захват лямбды — []
62 Операция — delete static_cast<Rep*>(self)
```

<a id="sym-2070002"></a>

## absl::cordrep_testing::CreateRandomString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 69 · function

```
std::string absl::cordrep_testing::CreateRandomString(size_t n)
```

AST · строки 69–81

```
70 Объявляет — absl::string_view data = "abcdefghijklmnopqrstuvwxyz" "ABCDEFGHIJKLMNOPQRSTUVWXYZ" "0123456789~!@#$%^&*()_+=-<>?:\"{}[]|";
74 Объявляет — std::minstd_rand rnd;
75 Объявляет — std::uniform_int_distribution<size_t> dist(0, data.size() - 1);
76 Объявляет — std::string s(n, ' ');
77 Цикл — for (size_t i = 0; i < n; ++i)
78   Записывает в s[i] значение data[dist(rnd)]
80 Возвращает s
```

<a id="sym-2070003"></a>

## absl::cordrep_testing::CreateFlatsFromString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 86 · function

```
std::vector<cord_internal::CordRep * > absl::cordrep_testing::CreateFlatsFromString(absl::string_view data,size_t chunk_size)
```

AST · строки 86–94

```
88 Вызывает assert(chunk_size > 0)
89 Объявляет — std::vector<cord_internal::CordRep*> flats;
90 Цикл — for (absl::string_view s = data; !s.empty(); s.remove_prefix(chunk_size))
91   Вызывает flats.push_back(MakeFlat(s.substr(0, chunk_size)))
93 Возвращает flats
```

<a id="sym-2070004"></a>

## absl::cordrep_testing::CordRepBtreeFromFlats

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 96 · function

```
cord_internal::CordRepBtree * absl::cordrep_testing::CordRepBtreeFromFlats(absl::Span<cord_internal::CordRep * const> flats)
```

AST · строки 96–104

```
98 Вызывает assert(!flats.empty())
99 Объявляет — auto* node = cord_internal::CordRepBtree::Create(flats[0]);
100 Цикл — for (size_t i = 1; i < flats.size(); ++i)
101   Записывает в node значение cord_internal::CordRepBtree::Append(node, flats[i])
103 Возвращает node
```

<a id="sym-2070005"></a>

## absl::cordrep_testing::CordVisitReps

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 107 · function

```
void absl::cordrep_testing::CordVisitReps(cord_internal::CordRep * rep,Fn && fn)
```

AST · строки 107–118

```
108 Вызывает fn(rep)
109 Цикл с условием — while (rep->tag == cord_internal::SUBSTRING)
110   Записывает в rep значение rep->substring()->child
111   Вызывает fn(rep)
113 Если (rep->tag == cord_internal::BTREE)
114   Перебор — for (cord_internal::CordRep* edge : rep->btree()->Edges())
115     Вызывает CordVisitReps(edge, fn)
```

<a id="sym-2070006"></a>

## absl::cordrep_testing::CordCollectRepsIf

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 121 · function

```
std::vector<cord_internal::CordRep * > absl::cordrep_testing::CordCollectRepsIf(Predicate && predicate,cord_internal::CordRep * rep)
```

AST · строки 121–128

```
123 Объявляет — std::vector<cord_internal::CordRep*> reps;
124 Вызывает CordVisitReps(rep, [&reps, &predicate](cord_internal::CordRep* rep) { if (predicate(rep)) reps.push_back(rep); })
127 Возвращает reps
```

<a id="sym-2070007"></a>

## absl::cordrep_testing::CordCollectRepsIf::__anon61f131270202

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 124 · function

```
absl::cordrep_testing::CordCollectRepsIf::__anon61f131270202(cord_internal::CordRep* rep)
```

Лямбда AST · строки 124–126

```
124 Захват лямбды — [&reps, &predicate]
125 Если (predicate(rep))
125   Вызывает reps.push_back(rep)
```

<a id="sym-2070008"></a>

## absl::cordrep_testing::CordCollectReps

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 130 · function

```
std::vector<cord_internal::CordRep * > absl::cordrep_testing::CordCollectReps(cord_internal::CordRep * rep)
```

AST · строки 130–136

```
132 Объявляет — std::vector<cord_internal::CordRep*> reps;
133 Объявляет — auto fn = [&reps](cord_internal::CordRep* rep) { reps.push_back(rep); };
134 Вызывает CordVisitReps(rep, fn)
135 Возвращает reps
```

<a id="sym-2070009"></a>

## absl::cordrep_testing::CordCollectReps::__anon61f131270302

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 133 · function

```
absl::cordrep_testing::CordCollectReps::__anon61f131270302(cord_internal::CordRep* rep)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [&reps]
133 Вызывает reps.push_back(rep)
```

<a id="sym-2070010"></a>

## absl::cordrep_testing::CordToString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 138 · function

```
void absl::cordrep_testing::CordToString(cord_internal::CordRep * rep,std::string & s)
```

AST · строки 138–156

```
139 Объявляет — size_t offset = 0;
140 Объявляет — size_t length = rep->length;
141 Цикл с условием — while (rep->tag == cord_internal::SUBSTRING)
142   Обновляет offset операцией += с rep->substring()->start
143   Записывает в rep значение rep->substring()->child
145 Если (rep->tag == cord_internal::BTREE)
146   Перебор — for (cord_internal::CordRep* edge : rep->btree()->Edges())
147     Вызывает CordToString(edge, s)
149 Иначе
149   Если (rep->tag >= cord_internal::FLAT)
150     Вызывает s.append(rep->flat()->Data() + offset, length)
151   Иначе
151     Если (rep->tag == cord_internal::EXTERNAL)
152       Вызывает s.append(rep->external()->base + offset, length)
153     Иначе
154       Вызывает ABSL_RAW_LOG(FATAL, "Unsupported tag %d", rep->tag)
```

<a id="sym-2070011"></a>

## absl::cordrep_testing::CordToString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 158 · function

```
std::string absl::cordrep_testing::CordToString(cord_internal::CordRep * rep)
```

AST · строки 158–163

```
159 Объявляет — std::string s;
160 Вызывает s.reserve(rep->length)
161 Вызывает CordToString(rep, s)
162 Возвращает s
```

<a id="sym-2070012"></a>

## absl::cordrep_testing::AutoUnref::~AutoUnref

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 168 · function

```
absl::cordrep_testing::AutoUnref::~AutoUnref()
```

AST · строки 168–170

```
169 Перебор — for (CordRep* rep : unrefs_)
169   Вызывает CordRep::Unref(rep)
```

<a id="sym-2070013"></a>

## absl::cordrep_testing::AutoUnref::Add

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 174 · function

```
CordRepType * absl::cordrep_testing::AutoUnref::Add(CordRepType * rep)
```

AST · строки 174–177

```
175 Вызывает unrefs_.push_back(rep)
176 Возвращает rep
```

<a id="sym-2070014"></a>

## absl::cordrep_testing::AutoUnref::Ref

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 182 · function

```
CordRepType * absl::cordrep_testing::AutoUnref::Ref(CordRepType * rep)
```

AST · строки 182–185

```
183 Вызывает unrefs_.push_back(CordRep::Ref(rep))
184 Возвращает rep
```

<a id="sym-2070015"></a>

## absl::cordrep_testing::AutoUnref::RefIf

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cord_rep_test_util.h, строка 190 · function

```
CordRepType * absl::cordrep_testing::AutoUnref::RefIf(bool condition,CordRepType * rep)
```

AST · строки 190–193

```
191 Если (condition)
191   Вызывает unrefs_.push_back(CordRep::Ref(rep))
192 Возвращает rep
```

<a id="sym-2070016"></a>

## absl::cord_internal::get_cordz_mean_interval

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_functions.h, строка 30 · prototype

```
int32_t absl::cord_internal::get_cordz_mean_interval()
```

Комментарий исходника

```
Returns the current sample rate. This represents the average interval
between samples.
```

<a id="sym-2070017"></a>

## absl::cord_internal::set_cordz_mean_interval

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_functions.h, строка 33 · prototype

```
void absl::cord_internal::set_cordz_mean_interval(int32_t mean_interval)
```

Комментарий исходника

```
Sets the sample rate with the average interval between samples.
```

<a id="sym-2070018"></a>

## absl::cord_internal::cordz_should_profile_slow

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_functions.h, строка 59 · prototype

```
int64_t absl::cord_internal::cordz_should_profile_slow(SamplingState & state)
```

Комментарий исходника

```
Determines if the next sample should be profiled.
Returns:
0: Do not sample
>0: Sample with the stride of the last sampling period
```

<a id="sym-2070019"></a>

## absl::cord_internal::cordz_should_profile

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_functions.h, строка 65 · function

```
int64_t absl::cord_internal::cordz_should_profile()
```

AST · строки 65–71

```
66 Если (ABSL_PREDICT_TRUE(cordz_next_sample.next_sample > 1))
67   Операция — cordz_next_sample.next_sample--
68   Возвращает 0
70 Возвращает cordz_should_profile_slow(cordz_next_sample)
```

<a id="sym-2070020"></a>

## absl::cord_internal::cordz_set_next_sample_for_testing

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_functions.h, строка 74 · prototype

```
void absl::cord_internal::cordz_set_next_sample_for_testing(int64_t next_sample)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070022)

Комментарий исходника

```
Sets the interval until the next sample (for testing only)
```

<a id="sym-2070021"></a>

## absl::cord_internal::cordz_should_profile

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_functions.h, строка 78 · function

```
int64_t absl::cord_internal::cordz_should_profile()
```

AST · строки 78–78

```
78 Возвращает 0
```

<a id="sym-2070022"></a>

## absl::cord_internal::cordz_set_next_sample_for_testing

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_functions.h, строка 79 · function

```
void absl::cord_internal::cordz_set_next_sample_for_testing(int64_t)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-2070023"></a>

## absl::cord_internal::CordzHandle::CordzHandle

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 37 · function

```
absl::cord_internal::CordzHandle::CordzHandle()
```

AST · строки 37–37

```
37 Инициализирует — : CordzHandle(false)
37 Пустое тело функции.
```

<a id="sym-2070024"></a>

## absl::cord_internal::CordzHandle::is_snapshot

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 39 · function

```
bool absl::cord_internal::CordzHandle::is_snapshot() const
```

AST · строки 39–39

```
39 Возвращает is_snapshot_
```

<a id="sym-2070025"></a>

## absl::cord_internal::CordzHandle::SafeToDelete

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 50 · prototype

```
bool absl::cord_internal::CordzHandle::SafeToDelete() const
```

Комментарий исходника

```
Returns true if this instance is safe to be deleted because it is either a
snapshot, which is always safe to delete, or not included in the global
delete queue and thus not included in any snapshot.
Callers are responsible for making sure this instance can not be newly
discovered by other threads. For example, CordzInfo instances first de-list
themselves from the global CordzInfo list before determining if they are
safe to be deleted directly.
If SafeToDelete returns false, callers MUST use the Delete() method to
safely queue CordzHandle instances for deletion.
```

<a id="sym-2070026"></a>

## absl::cord_internal::CordzHandle::Delete

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 55 · prototype

```
void absl::cord_internal::CordzHandle::Delete(CordzHandle * handle)
```

Комментарий исходника

```
Deletes the provided instance, or puts it on the delete queue to be deleted
once there are no more sample tokens (snapshot) instances potentially
referencing the instance. `handle` should not be null.
```

<a id="sym-2070027"></a>

## absl::cord_internal::CordzHandle::DiagnosticsGetDeleteQueue

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 58 · prototype

```
std::vector<const CordzHandle * > absl::cord_internal::CordzHandle::DiagnosticsGetDeleteQueue()
```

Комментарий исходника

```
Returns the current entries in the delete queue in LIFO order.
```

<a id="sym-2070028"></a>

## absl::cord_internal::CordzHandle::DiagnosticsHandleIsSafeToInspect

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 64 · prototype

```
bool absl::cord_internal::CordzHandle::DiagnosticsHandleIsSafeToInspect(const CordzHandle * handle) const
```

Комментарий исходника

```
Returns true if the provided handle is nullptr or guarded by this handle.
Since the CordzSnapshot token is itself a CordzHandle, this method will
allow tests to check if that token is keeping an arbitrary CordzHandle
alive.
```

<a id="sym-2070029"></a>

## absl::cord_internal::CordzHandle::DiagnosticsGetSafeToInspectDeletedHandles

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 73 · prototype

```
std::vector<const CordzHandle * > absl::cord_internal::CordzHandle::DiagnosticsGetSafeToInspectDeletedHandles()
```

Комментарий исходника

```
Returns the current entries in the delete queue, in LIFO order, that are
protected by this. CordzHandle objects are only placed on the delete queue
after CordzHandle::Delete is called with them as an argument. Only
CordzHandle objects that are not also CordzSnapshot objects will be
included in the return vector. For each of the handles in the return
vector, the earliest that their memory can be freed is when this
CordzSnapshot object is deleted.
```

<a id="sym-2070030"></a>

## absl::cord_internal::CordzHandle::CordzHandle

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 76 · prototype

```
absl::cord_internal::CordzHandle::CordzHandle(bool is_snapshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070031"></a>

## absl::cord_internal::CordzHandle::~CordzHandle

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 77 · prototype

```
absl::cord_internal::CordzHandle::~CordzHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070032"></a>

## absl::cord_internal::CordzSnapshot::CordzSnapshot

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_handle.h, строка 91 · function

```
absl::cord_internal::CordzSnapshot::CordzSnapshot()
```

AST · строки 91–91

```
91 Инициализирует — : CordzHandle(true)
91 Пустое тело функции.
```

<a id="sym-2070033"></a>

## absl::cord_internal::CordzInfo::TrackCord

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 63 · prototype

```
void absl::cord_internal::CordzInfo::TrackCord(InlineData & cord,MethodIdentifier method,int64_t sampling_stride)
```

Комментарий исходника

```
TrackCord creates a CordzInfo instance which tracks important metrics of
a sampled cord, and stores the created CordzInfo instance into `cord'. All
CordzInfo instances are placed in a global list which is used to discover
and snapshot all actively tracked cords. Callers are responsible for
calling UntrackCord() before the tracked Cord instance is deleted, or to
stop tracking the sampled Cord. Callers are also responsible for guarding
changes to the 'tree' value of a Cord (InlineData.tree) through the Lock()
and Unlock() calls. Any change resulting in a new tree value for the cord
requires a call to SetCordRep() before the old tree has been unreffed
and/or deleted. `method` identifies the Cord public API method initiating
the cord to be sampled.
Requires `cord` to hold a tree, and `cord.cordz_info()` to be null.
```

<a id="sym-2070034"></a>

## absl::cord_internal::CordzInfo::TrackCord

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 72 · prototype

```
void absl::cord_internal::CordzInfo::TrackCord(InlineData & cord,const InlineData & src,MethodIdentifier method)
```

Комментарий исходника

```
Identical to TrackCord(), except that this function fills the
`parent_stack` and `parent_method` properties of the returned CordzInfo
instance from the provided `src` instance if `src` is sampled.
This function should be used for sampling 'copy constructed' and 'copy
assigned' cords. This function allows 'cord` to be already sampled, in
which case the CordzInfo will be newly created from `src`.
```

<a id="sym-2070035"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCord

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 78 · prototype

```
void absl::cord_internal::CordzInfo::MaybeTrackCord(InlineData & cord,MethodIdentifier method)
```

Комментарий исходника

```
Maybe sample the cord identified by 'cord' for method 'method'.
Uses `cordz_should_profile` to randomly pick cords to be sampled, and if
so, invokes `TrackCord` to start sampling `cord`.
```

<a id="sym-2070036"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCord

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 106 · prototype

```
void absl::cord_internal::CordzInfo::MaybeTrackCord(InlineData & cord,const InlineData & src,MethodIdentifier method)
```

Комментарий исходника

```
Maybe sample the cord identified by 'cord' for method 'method'.
`src` identifies a 'parent' cord which is assigned to `cord`, typically the
input cord for a copy constructor, or an assign method such as `operator=`
`cord` will be sampled if (and only if) `src` is sampled.
If `cord` is currently being sampled and `src` is not being sampled, then
this function will stop sampling the cord and reset the cord's cordz_info.

Previously this function defined that `cord` will be sampled if either
`src` is sampled, or if `cord` is randomly picked for sampling. However,
this can cause issues, as there may be paths where some cord is assigned an
indirect copy of it's own value. As such a 'string of copies' would then
remain sampled (`src.is_profiled`), then assigning such a cord back to
'itself' creates a cycle where the cord will converge to 'always sampled`.

For example:

Cord x;
for (...) {
// Copy ctor --> y.is_profiled := x.is_profiled | random(...)
Cord y = x;
...
// Assign x = y --> x.is_profiled = y.is_profiled | random(...)
//              ==> x.is_profiled |= random(...)
//              ==> x converges to 'always profiled'
x = y;
}
```

<a id="sym-2070037"></a>

## absl::cord_internal::CordzInfo::Untrack

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 114 · prototype

```
void absl::cord_internal::CordzInfo::Untrack()
```

Комментарий исходника

```
Stops tracking changes for a sampled cord, and deletes the provided info.
This function must be called before the sampled cord instance is deleted,
and before the root cordrep of the sampled cord is unreffed.
This function may extend the lifetime of the cordrep in cases where the
CordInfo instance is being held by a concurrent collection thread.
```

<a id="sym-2070038"></a>

## absl::cord_internal::CordzInfo::MaybeUntrackCord

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 117 · prototype

```
void absl::cord_internal::CordzInfo::MaybeUntrackCord(CordzInfo * info)
```

Комментарий исходника

```
Invokes UntrackCord() on `info` if `info` is not null.
```

<a id="sym-2070039"></a>

## absl::cord_internal::CordzInfo::CordzInfo

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 119 · prototype

```
absl::cord_internal::CordzInfo::CordzInfo()
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070040"></a>

## absl::cord_internal::CordzInfo::CordzInfo

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 120 · prototype

```
absl::cord_internal::CordzInfo::CordzInfo(const CordzInfo &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070041"></a>

## absl::cord_internal::CordzInfo::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 121 · prototype

```
CordzInfo & absl::cord_internal::CordzInfo::operator =(const CordzInfo &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070042"></a>

## absl::cord_internal::CordzInfo::Head

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 124 · prototype

```
CordzInfo * absl::cord_internal::CordzInfo::Head(const CordzSnapshot & snapshot)
```

Комментарий исходника

```
Retrieves the oldest existing CordzInfo.
```

<a id="sym-2070043"></a>

## absl::cord_internal::CordzInfo::Next

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 128 · prototype

```
CordzInfo * absl::cord_internal::CordzInfo::Next(const CordzSnapshot & snapshot) const
```

Комментарий исходника

```
Retrieves the next oldest existing CordzInfo older than 'this' instance.
```

<a id="sym-2070044"></a>

## absl::cord_internal::CordzInfo::Lock

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 133 · prototype

```
void absl::cord_internal::CordzInfo::Lock(MethodIdentifier method)
```

Комментарий исходника

```
Locks this instance for the update identified by `method`.
Increases the count for `method` in `update_tracker`.
```

<a id="sym-2070045"></a>

## absl::cord_internal::CordzInfo::Unlock

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 138 · prototype

```
void absl::cord_internal::CordzInfo::Unlock()
```

Комментарий исходника

```
Unlocks this instance. If the contained `rep` has been set to null
indicating the Cord has been cleared or is otherwise no longer sampled,
then this method will delete this CordzInfo instance.
```

<a id="sym-2070046"></a>

## absl::cord_internal::CordzInfo::AssertHeld

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 141 · prototype

```
void absl::cord_internal::CordzInfo::AssertHeld()
```

[Разбор связанной реализации](symbols-2071.md#sym-2070068)

Комментарий исходника

```
Asserts that this CordzInfo instance is locked.
```

<a id="sym-2070047"></a>

## absl::cord_internal::CordzInfo::SetCordRep

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 150 · prototype

```
void absl::cord_internal::CordzInfo::SetCordRep(CordRep * rep)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070069)

Комментарий исходника

```
Updates the `rep` property of this instance. This methods is invoked by
Cord logic each time the root node of a sampled Cord changes, and before
the old root reference count is deleted. This guarantees that collection
code can always safely take a reference on the tracked cord.
Requires a lock to be held through the `Lock()` method.
TODO(b/117940323): annotate with ABSL_EXCLUSIVE_LOCKS_REQUIRED once all
Cord code is in a state where this can be proven true by the compiler.
```

<a id="sym-2070048"></a>

## absl::cord_internal::CordzInfo::RefCordRep

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 155 · prototype

```
CordRep * absl::cord_internal::CordzInfo::RefCordRep() const
```

[Разбор связанной реализации](symbols-2071.md#sym-2070071)

Комментарий исходника

```
Returns the current `rep` property of this instance with a reference
added, or null if this instance represents a cord that has since been
deleted or untracked.
```

<a id="sym-2070049"></a>

## absl::cord_internal::CordzInfo::GetCordRepForTesting

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 158 · function

```
CordRep * absl::cord_internal::CordzInfo::GetCordRepForTesting() const
```

Границы Ctags · строки 158–160

```
159 Возвращает rep_
```

<a id="sym-2070050"></a>

## absl::cord_internal::CordzInfo::SetCordRepForTesting

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 163 · function

```
void absl::cord_internal::CordzInfo::SetCordRepForTesting(CordRep * rep)
```

Выполняет присваивание rep_ из rep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–165

```
164 Записывает в rep_ значение rep
```

<a id="sym-2070051"></a>

## absl::cord_internal::CordzInfo::GetStack

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 173 · prototype

```
absl::Span<void * const> absl::cord_internal::CordzInfo::GetStack() const
```

Комментарий исходника

```
Returns the stack trace for where the cord was first sampled. Cords are
potentially sampled when they promote from an inlined cord to a tree or
ring representation, which is not necessarily the location where the cord
was first created. Some cords are created as inlined cords, and only as
data is added do they become a non-inlined cord. However, typically the
location represents reasonably well where the cord is 'created'.
```

<a id="sym-2070052"></a>

## absl::cord_internal::CordzInfo::GetParentStack

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 178 · prototype

```
absl::Span<void * const> absl::cord_internal::CordzInfo::GetParentStack() const
```

Комментарий исходника

```
Returns the stack trace for a sampled cord's 'parent stack trace'. This
value may be set if the cord is sampled (promoted) after being created
from, or being assigned the value of an existing (sampled) cord.
```

<a id="sym-2070053"></a>

## absl::cord_internal::CordzInfo::GetCordzStatistics

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 183 · prototype

```
CordzStatistics absl::cord_internal::CordzInfo::GetCordzStatistics() const
```

Комментарий исходника

```
Retrieves the CordzStatistics associated with this Cord. The statistics
are only updated when a Cord goes through a mutation, such as an Append
or RemovePrefix.
```

<a id="sym-2070054"></a>

## absl::cord_internal::CordzInfo::sampling_stride

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 185 · function

```
int64_t absl::cord_internal::CordzInfo::sampling_stride() const
```

AST · строки 185–185

```
185 Возвращает sampling_stride_
```

<a id="sym-2070055"></a>

## absl::cord_internal::CordzInfo::List::List

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 194 · function

```
absl::cord_internal::CordzInfo::List::List(absl::ConstInitType)
```

AST · строки 194–196

```
195 Инициализирует — : mutex(absl::kConstInit, absl::base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL)
196 Пустое тело функции.
```

<a id="sym-2070056"></a>

## absl::cord_internal::CordzInfo::List::ABSL_GUARDED_BY

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 199 · function

```
std::atomic<CordzInfo * > head absl::cord_internal::CordzInfo::List::ABSL_GUARDED_BY(mutex)
```

Текст тела в диапазоне Ctags · строки 199–199

```
199 Строка реализации — nullptr
```

<a id="sym-2070057"></a>

## absl::cord_internal::CordzInfo::CordzInfo

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 204 · prototype

```
absl::cord_internal::CordzInfo::CordzInfo(CordRep * rep,const CordzInfo * src,MethodIdentifier method,int64_t weight)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070058"></a>

## absl::cord_internal::CordzInfo::UnsafeSetCordRep

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 209 · prototype

```
void absl::cord_internal::CordzInfo::UnsafeSetCordRep(CordRep * rep)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070070)

Комментарий исходника

```
Sets `rep_` without holding a lock.
```

<a id="sym-2070059"></a>

## absl::cord_internal::CordzInfo::Track

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 211 · prototype

```
void absl::cord_internal::CordzInfo::Track()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070060"></a>

## absl::cord_internal::CordzInfo::GetParentMethod

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 216 · prototype

```
MethodIdentifier absl::cord_internal::CordzInfo::GetParentMethod(const CordzInfo * src)
```

Комментарий исходника

```
Returns the parent method from `src`, which is either `parent_method_` or
`method_` depending on `parent_method_` being kUnknown.
Returns kUnknown if `src` is null.
```

<a id="sym-2070061"></a>

## absl::cord_internal::CordzInfo::FillParentStack

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 222 · prototype

```
size_t absl::cord_internal::CordzInfo::FillParentStack(const CordzInfo * src,void ** stack)
```

Комментарий исходника

```
Fills the provided stack from `src`, copying either `parent_stack_` or
`stack_` depending on `parent_stack_` being empty, returning the size of
the parent stack.
Returns 0 if `src` is null.
```

<a id="sym-2070062"></a>

## absl::cord_internal::CordzInfo::ODRCheck

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 224 · function

```
void absl::cord_internal::CordzInfo::ODRCheck() const
```

AST · строки 224–228

```
225 Ветка препроцессора — #ifndef NDEBUG
226   Вызывает ABSL_RAW_CHECK(list_ == &global_list_, "ODR violation in Cord")
```

<a id="sym-2070063"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCordImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 233 · prototype

```
void absl::cord_internal::CordzInfo::MaybeTrackCordImpl(InlineData & cord,const InlineData & src,MethodIdentifier method)
```

Комментарий исходника

```
Non-inlined implementation of `MaybeTrackCord`, which is executed if
either `src` is sampled or `cord` is sampled, and either untracks or
tracks `cord` as documented per `MaybeTrackCord`.
```

<a id="sym-2070064"></a>

## absl::cord_internal::CordzInfo::ABSL_GUARDED_BY

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 246 · prototype

```
CordRep * rep_ absl::cord_internal::CordzInfo::ABSL_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2070065"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCord

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 259 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::cord_internal::CordzInfo::MaybeTrackCord(InlineData & cord,MethodIdentifier method)
```

AST · строки 259–265

```
261 Объявляет — auto stride = cordz_should_profile();
262 Если (ABSL_PREDICT_FALSE(stride > 0))
263   Вызывает TrackCord(cord, method, stride)
```

<a id="sym-2070066"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCord

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 267 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::cord_internal::CordzInfo::MaybeTrackCord(InlineData & cord,const InlineData & src,MethodIdentifier method)
```

AST · строки 267–272

```
269 Если (ABSL_PREDICT_FALSE(InlineData::is_either_profiled(cord, src)))
270   Вызывает MaybeTrackCordImpl(cord, src, method)
```

<a id="sym-2070067"></a>

## absl::cord_internal::CordzInfo::MaybeUntrackCord

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 274 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::cord_internal::CordzInfo::MaybeUntrackCord(CordzInfo * info)
```

AST · строки 274–279

```
276 Если (ABSL_PREDICT_FALSE(info))
277   Вызывает info->Untrack()
```

<a id="sym-2070068"></a>

## absl::cord_internal::CordzInfo::AssertHeld

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 281 · function

```
void absl::cord_internal::CordzInfo::AssertHeld()
```

Границы Ctags · строки 281–285

```
282 Ветка препроцессора — #ifndef NDEBUG
283   Вызывает mutex_.AssertHeld()
```

<a id="sym-2070069"></a>

## absl::cord_internal::CordzInfo::SetCordRep

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 287 · function

```
void absl::cord_internal::CordzInfo::SetCordRep(CordRep * rep)
```

AST · строки 287–290

```
288 Вызывает AssertHeld()
289 Записывает в rep_ значение rep
```

<a id="sym-2070070"></a>

## absl::cord_internal::CordzInfo::UnsafeSetCordRep

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 292 · function

```
void absl::cord_internal::CordzInfo::UnsafeSetCordRep(CordRep * rep)
```

Выполняет присваивание rep_ из rep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–292

```
292 Записывает в rep_ значение rep
```

<a id="sym-2070071"></a>

## absl::cord_internal::CordzInfo::RefCordRep

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_info.h, строка 294 · function

```
CordRep * absl::cord_internal::CordzInfo::RefCordRep() const
```

Границы Ctags · строки 294–297

```
295 Объявляет — MutexLock lock(&mutex_);
296 Возвращает rep_ ? CordRep::Ref(rep_) : nullptr
```

<a id="sym-2070072"></a>

## absl::cord_internal::CordzSampleToken::Iterator::Iterator

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 68 · prototype

```
absl::cord_internal::CordzSampleToken::Iterator::Iterator()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2070073"></a>

## absl::cord_internal::CordzSampleToken::Iterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 70 · prototype

```
Iterator & absl::cord_internal::CordzSampleToken::Iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070074"></a>

## absl::cord_internal::CordzSampleToken::Iterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 71 · prototype

```
Iterator absl::cord_internal::CordzSampleToken::Iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070075"></a>

## absl::cord_internal::CordzSampleToken::Iterator::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 74 · prototype

```
reference absl::cord_internal::CordzSampleToken::Iterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070076"></a>

## absl::cord_internal::CordzSampleToken::Iterator::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 75 · prototype

```
pointer absl::cord_internal::CordzSampleToken::Iterator::operator ->() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070077"></a>

## absl::cord_internal::CordzSampleToken::Iterator::Iterator

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 79 · prototype

```
absl::cord_internal::CordzSampleToken::Iterator::Iterator(const CordzSampleToken * token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070078"></a>

## absl::cord_internal::CordzSampleToken::CordzSampleToken

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 85 · prototype

```
absl::cord_internal::CordzSampleToken::CordzSampleToken()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2070079"></a>

## absl::cord_internal::CordzSampleToken::CordzSampleToken

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 86 · prototype

```
absl::cord_internal::CordzSampleToken::CordzSampleToken(const CordzSampleToken &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070080"></a>

## absl::cord_internal::CordzSampleToken::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 87 · prototype

```
CordzSampleToken & absl::cord_internal::CordzSampleToken::operator =(const CordzSampleToken &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070081"></a>

## absl::cord_internal::CordzSampleToken::begin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 89 · function

```
Iterator absl::cord_internal::CordzSampleToken::begin()
```

Возвращает результат Iterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает Iterator(this)
```

<a id="sym-2070082"></a>

## absl::cord_internal::CordzSampleToken::end

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_sample_token.h, строка 90 · function

```
Iterator absl::cord_internal::CordzSampleToken::end()
```

Возвращает результат Iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает Iterator()
```

<a id="sym-2070083"></a>

## absl::cord_internal::CordzUpdateScope::CordzUpdateScope

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_scope.h, строка 35 · function

```
absl::cord_internal::CordzUpdateScope::CordzUpdateScope(CordzInfo * info,CordzUpdateTracker::MethodIdentifier method)
```

Границы Ctags · строки 35–41

```
38 Если (ABSL_PREDICT_FALSE(info_))
39   Вызывает info->Lock(method)
```

<a id="sym-2070084"></a>

## absl::cord_internal::CordzUpdateScope::CordzUpdateScope

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_scope.h, строка 44 · prototype

```
absl::cord_internal::CordzUpdateScope::CordzUpdateScope(CordzUpdateScope && rhs)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070085"></a>

## absl::cord_internal::CordzUpdateScope::CordzUpdateScope

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_scope.h, строка 45 · prototype

```
absl::cord_internal::CordzUpdateScope::CordzUpdateScope(const CordzUpdateScope &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070086"></a>

## absl::cord_internal::CordzUpdateScope::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_scope.h, строка 46 · prototype

```
CordzUpdateScope & absl::cord_internal::CordzUpdateScope::operator =(CordzUpdateScope && rhs)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070087"></a>

## absl::cord_internal::CordzUpdateScope::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_scope.h, строка 47 · prototype

```
CordzUpdateScope & absl::cord_internal::CordzUpdateScope::operator =(const CordzUpdateScope &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070088"></a>

## absl::cord_internal::CordzUpdateScope::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_scope.h, строка 49 · function

```
~CordzUpdateScope () absl::cord_internal::CordzUpdateScope::ABSL_UNLOCK_FUNCTION()
```

AST · строки 49–53

```
50 Если (ABSL_PREDICT_FALSE(info_))
51   Вызывает info_->Unlock()
```

<a id="sym-2070089"></a>

## absl::cord_internal::CordzUpdateScope::SetCordRep

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_scope.h, строка 55 · function

```
void absl::cord_internal::CordzUpdateScope::SetCordRep(CordRep * rep) const
```

AST · строки 55–59

```
56 Если (ABSL_PREDICT_FALSE(info_))
57   Вызывает info_->SetCordRep(rep)
```

<a id="sym-2070090"></a>

## absl::cord_internal::CordzUpdateScope::info

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_scope.h, строка 61 · function

```
CordzInfo * absl::cord_internal::CordzUpdateScope::info() const
```

AST · строки 61–61

```
61 Возвращает info_
```

<a id="sym-2070091"></a>

## absl::cord_internal::CordzUpdateTracker::CordzUpdateTracker

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_tracker.h, строка 72 · function

```
absl::cord_internal::CordzUpdateTracker::CordzUpdateTracker()
```

AST · строки 72–72

```
72 Инициализирует — : values_{}
72 Пустое тело функции.
```

<a id="sym-2070092"></a>

## absl::cord_internal::CordzUpdateTracker::CordzUpdateTracker

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_tracker.h, строка 75 · function

```
absl::cord_internal::CordzUpdateTracker::CordzUpdateTracker(const CordzUpdateTracker & rhs)
```

AST · строки 75–75

```
75 Записывает в *this значение rhs
```

<a id="sym-2070093"></a>

## absl::cord_internal::CordzUpdateTracker::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_tracker.h, строка 78 · function

```
CordzUpdateTracker & absl::cord_internal::CordzUpdateTracker::operator =(const CordzUpdateTracker & rhs)
```

Границы Ctags · строки 78–84

```
79 Цикл — for (int i = 0; i < kNumMethods; ++i)
80   Вызывает values_[i].store(rhs.values_[i].load(std::memory_order_relaxed), std::memory_order_relaxed)
83 Возвращает *this
```

<a id="sym-2070094"></a>

## absl::cord_internal::CordzUpdateTracker::Value

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_tracker.h, строка 87 · function

```
int64_t absl::cord_internal::CordzUpdateTracker::Value(MethodIdentifier method) const
```

AST · строки 87–89

```
88 Возвращает values_[method].load(std::memory_order_relaxed)
```

<a id="sym-2070095"></a>

## absl::cord_internal::CordzUpdateTracker::LossyAdd

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_tracker.h, строка 92 · function

```
void absl::cord_internal::CordzUpdateTracker::LossyAdd(MethodIdentifier method,int64_t n=1)
```

AST · строки 92–96

```
93 Объявляет — auto& value = values_[method];
94 Вызывает value.store(value.load(std::memory_order_relaxed) + n, std::memory_order_relaxed)
```

<a id="sym-2070096"></a>

## absl::cord_internal::CordzUpdateTracker::LossyAdd

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_tracker.h, строка 99 · function

```
void absl::cord_internal::CordzUpdateTracker::LossyAdd(const CordzUpdateTracker & src)
```

AST · строки 99–106

```
100 Цикл — for (int i = 0; i < kNumMethods; ++i)
101   Объявляет — MethodIdentifier method = static_cast<MethodIdentifier>(i);
102   Если (int64_t value = src.Value(method))
103     Вызывает LossyAdd(method, value)
```

<a id="sym-2070097"></a>

## absl::cord_internal::CordzUpdateTracker::Counter::Counter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/cordz_update_tracker.h, строка 113 · function

```
absl::cord_internal::CordzUpdateTracker::Counter::Counter()
```

AST · строки 113–113

```
113 Инициализирует — : std::atomic<int64_t>(0)
113 Пустое тело функции.
```

<a id="sym-2070098"></a>

## absl::strings_internal::CappedDamerauLevenshteinDistance

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/damerau_levenshtein_distance.h, строка 27 · prototype

```
uint8_t absl::strings_internal::CappedDamerauLevenshteinDistance(absl::string_view s1,absl::string_view s2,uint8_t cutoff)
```

Комментарий исходника

```
Calculate DamerauLevenshtein distance between two strings.
When the distance is larger than cutoff, the code just returns cutoff + 1.
```

<a id="sym-2070099"></a>

## absl::strings_internal::CalculateBase64EscapedLenInternal

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/escaping.h, строка 32 · prototype

```
size_t absl::strings_internal::CalculateBase64EscapedLenInternal(size_t input_len,bool do_padding)
```

Комментарий исходника

```
Calculates the length of a Base64 encoding (RFC 4648) of a string of length
`input_len`, with or without padding per `do_padding`. Note that 'web-safe'
encoding (section 5 of the RFC) does not change this length.
```

<a id="sym-2070100"></a>

## absl::strings_internal::Base64EscapeInternal

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/escaping.h, строка 38 · prototype

```
size_t absl::strings_internal::Base64EscapeInternal(const unsigned char * src,size_t szsrc,char * dest,size_t szdest,const char * base64,bool do_padding)
```

Комментарий исходника

```
Base64-encodes `src` using the alphabet provided in `base64` (which
determines whether to do web-safe encoding or not) and writes the result to
`dest`. If `do_padding` is true, `dest` is padded with '=' chars until its
length is a multiple of 3. Returns the length of `dest`.
```

<a id="sym-2070101"></a>

## absl::strings_internal::Base64EscapeInternal

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/escaping.h, строка 41 · function

```
void absl::strings_internal::Base64EscapeInternal(const unsigned char * src,size_t szsrc,String * dest,bool do_padding,const char * base64_chars)
```

AST · строки 41–51

```
43 Объявляет — const size_t calc_escaped_size = CalculateBase64EscapedLenInternal(szsrc, do_padding);
45 Вызывает STLStringResizeUninitialized(dest, calc_escaped_size)
47 Объявляет — const size_t escaped_len = Base64EscapeInternal( src, szsrc, &(*dest)[0], dest->size(), base64_chars, do_padding);
49 Вызывает assert(calc_escaped_size == escaped_len)
50 Вызывает dest->erase(escaped_len)
```

<a id="sym-2070102"></a>

## absl::strings_internal::base64_strings

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/escaping_test_common.h, строка 33 · function

```
const std::array<base64_testcase,5> & absl::strings_internal::base64_strings()
```

Границы Ctags · строки 33–127

```
34 Объявляет — static const std::array<base64_testcase, 5> testcase{{ // Some google quotes // Cyphertext created with "uuencode (GNU sharutils) 4.6.3" // (Note that we're testing the websafe encoding, though, so if
      // you add messages, be sure to run "tr -- '+/' '-_'" on the output)
      { "I was always good at math and science, and I never realized "
        "that was unusual or somehow undesirable. So one of the things "
        "I care a lot about is helping to remove that stigma, "
        "to show girls that you can be feminine, you can like the things "
        "that girls like, but you can also be really good at technology. "
        "You can be really good at building things."
        " - Marissa Meyer, Newsweek, 2010-12-22" "\n",

        "SSB3YXMgYWx3YXlzIGdvb2QgYXQgbWF0aCBhbmQgc2NpZW5jZSwgYW5kIEkg"
        "bmV2ZXIgcmVhbGl6ZWQgdGhhdCB3YXMgdW51c3VhbCBvciBzb21laG93IHVu"
        "ZGVzaXJhYmxlLiBTbyBvbmUgb2YgdGhlIHRoaW5ncyBJIGNhcmUgYSBsb3Qg"
        "YWJvdXQgaXMgaGVscGluZyB0byByZW1vdmUgdGhhdCBzdGlnbWEsIHRvIHNo"
        "b3cgZ2lybHMgdGhhdCB5b3UgY2FuIGJlIGZlbWluaW5lLCB5b3UgY2FuIGxp"
        "a2UgdGhlIHRoaW5ncyB0aGF0IGdpcmxzIGxpa2UsIGJ1dCB5b3UgY2FuIGFs"
        "c28gYmUgcmVhbGx5IGdvb2QgYXQgdGVjaG5vbG9neS4gWW91IGNhbiBiZSBy"
        "ZWFsbHkgZ29vZCBhdCBidWlsZGluZyB0aGluZ3MuIC0gTWFyaXNzYSBNZXll"
        "ciwgTmV3c3dlZWssIDIwMTAtMTItMjIK" },

      { "Typical first year for a new cluster: "
        "~0.5 overheating "
        "~1 PDU failure "
        "~1 rack-move "
        "~1 network rewiring "
        "~20 rack failures "
        "~5 racks go wonky "
        "~8 network maintenances "
        "~12 router reloads "
        "~3 router failures "
        "~dozens of minor 30-second blips for dns "
        "~1000 individual machine failures "
        "~thousands of hard drive failures "
        "slow disks, bad memory, misconfigured machines, flaky machines, etc."
        " - Jeff Dean, The Joys of Real Hardware" "\n",

        "VHlwaWNhbCBmaXJzdCB5ZWFyIGZvciBhIG5ldyBjbHVzdGVyOiB-MC41IG92"
        "ZXJoZWF0aW5nIH4xIFBEVSBmYWlsdXJlIH4xIHJhY2stbW92ZSB-MSBuZXR3"
        "b3JrIHJld2lyaW5nIH4yMCByYWNrIGZhaWx1cmVzIH41IHJhY2tzIGdvIHdv"
        "bmt5IH44IG5ldHdvcmsgbWFpbnRlbmFuY2VzIH4xMiByb3V0ZXIgcmVsb2Fk"
        "cyB-MyByb3V0ZXIgZmFpbHVyZXMgfmRvemVucyBvZiBtaW5vciAzMC1zZWNv"
        "bmQgYmxpcHMgZm9yIGRucyB-MTAwMCBpbmRpdmlkdWFsIG1hY2hpbmUgZmFp"
        "bHVyZXMgfnRob3VzYW5kcyBvZiBoYXJkIGRyaXZlIGZhaWx1cmVzIHNsb3cg"
        "ZGlza3MsIGJhZCBtZW1vcnksIG1pc2NvbmZpZ3VyZWQgbWFjaGluZXMsIGZs"
        "YWt5IG1hY2hpbmVzLCBldGMuIC0gSmVmZiBEZWFuLCBUaGUgSm95cyBvZiBS"
        "ZWFsIEhhcmR3YXJlCg" },

      { "I'm the head of the webspam team at Google. "
        "That means that if you type your name into Google and get porn back, "
        "it's my fault. Unless you're a porn star, in which case porn is a "
        "completely reasonable response."
        " - Matt Cutts, Google Plus" "\n",

        "SSdtIHRoZSBoZWFkIG9mIHRoZSB3ZWJzcGFtIHRlYW0gYXQgR29vZ2xlLiAg"
        "VGhhdCBtZWFucyB0aGF0IGlmIHlvdSB0eXBlIHlvdXIgbmFtZSBpbnRvIEdv"
        "b2dsZSBhbmQgZ2V0IHBvcm4gYmFjaywgaXQncyBteSBmYXVsdC4gVW5sZXNz"
        "IHlvdSdyZSBhIHBvcm4gc3RhciwgaW4gd2hpY2ggY2FzZSBwb3JuIGlzIGEg"
        "Y29tcGxldGVseSByZWFzb25hYmxlIHJlc3BvbnNlLiAtIE1hdHQgQ3V0dHMs"
        "IEdvb2dsZSBQbHVzCg" },

      { "It will still be a long time before machines approach human "
        "intelligence. "
        "But luckily, machines don't actually have to be intelligent; "
        "they just have to fake it. Access to a wealth of information, "
        "combined with a rudimentary decision-making capacity, "
        "can often be almost as useful. Of course, the results are better yet "
        "when coupled with intelligence. A reference librarian with access to "
        "a good search engine is a formidable tool."
        " - Craig Silverstein, Siemens Pictures of the Future, Spring 2004"
        "\n",

        "SXQgd2lsbCBzdGlsbCBiZSBhIGxvbmcgdGltZSBiZWZvcmUgbWFjaGluZXMg"
        "YXBwcm9hY2ggaHVtYW4gaW50ZWxsaWdlbmNlLiBCdXQgbHVja2lseSwgbWFj"
        "aGluZXMgZG9uJ3QgYWN0dWFsbHkgaGF2ZSB0byBiZSBpbnRlbGxpZ2VudDsg"
        "dGhleSBqdXN0IGhhdmUgdG8gZmFrZSBpdC4gQWNjZXNzIHRvIGEgd2VhbHRo"
        "IG9mIGluZm9ybWF0aW9uLCBjb21iaW5lZCB3aXRoIGEgcnVkaW1lbnRhcnkg"
        "ZGVjaXNpb24tbWFraW5nIGNhcGFjaXR5LCBjYW4gb2Z0ZW4gYmUgYWxtb3N0"
        "IGFzIHVzZWZ1bC4gT2YgY291cnNlLCB0aGUgcmVzdWx0cyBhcmUgYmV0dGVy"
        "IHlldCB3aGVuIGNvdXBsZWQgd2l0aCBpbnRlbGxpZ2VuY2UuIEEgcmVmZXJl"
        "bmNlIGxpYnJhcmlhbiB3aXRoIGFjY2VzcyB0byBhIGdvb2Qgc2VhcmNoIGVu"
        "Z2luZSBpcyBhIGZvcm1pZGFibGUgdG9vbC4gLSBDcmFpZyBTaWx2ZXJzdGVp"
        "biwgU2llbWVucyBQaWN0dXJlcyBvZiB0aGUgRnV0dXJlLCBTcHJpbmcgMjAw"
        "NAo" },

      // Degenerate edge case
      { "",
        "" }, }};
126 Возвращает testcase
```

<a id="sym-2070103"></a>

## absl::strings_internal::memcasecmp

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/memutil.h, строка 34 · prototype

```
int absl::strings_internal::memcasecmp(const char * s1,const char * s2,size_t len)
```

Комментарий исходника

```
Performs a byte-by-byte comparison of `len` bytes of the strings `s1` and
`s2`, ignoring the case of the characters. It returns an integer less than,
equal to, or greater than zero if `s1` is found, respectively, to be less
than, to match, or be greater than `s2`.
```

<a id="sym-2070104"></a>

## absl::strings_internal::Itoa

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/numbers_test_common.h, строка 33 · function

```
bool absl::strings_internal::Itoa(IntType value,int base,std::string * destination)
```

AST · строки 33–60

```
34 Вызывает destination->clear()
35 Если (base <= 1 || base > 36)
36   Возвращает false
39 Если (value == 0)
40   Вызывает destination->push_back('0')
41   Возвращает true
44 Объявляет — bool negative = value < 0;
45 Цикл с условием — while (value != 0)
46   Объявляет — const IntType next_value = value / base;
48   Объявляет — int remainder = static_cast<int>(value > next_value * base ? value - next_value * base : next_value * base - value);
51   Объявляет — char c = remainder < 10 ? '0' + remainder : 'A' + remainder - 10;
52   Вызывает destination->insert(0, 1, c)
53   Записывает в value значение next_value
56 Если (negative)
57   Вызывает destination->insert(0, 1, '-')
59 Возвращает true
```

<a id="sym-2070105"></a>

## absl::strings_internal::strtouint32_test_cases

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/numbers_test_common.h, строка 69 · function

```
const std::array<uint32_test_case,27> & absl::strings_internal::strtouint32_test_cases()
```

Границы Ctags · строки 69–108

```
70 Объявляет — static const std::array<uint32_test_case, 27> test_cases{{ {"0xffffffff", true, 16, (std::numeric_limits<uint32_t>::max)()}, {"0x34234324", true, 16, 0x34234324}, {"34234324", true, 16, 0x34234324}, {"0", true, 16, 0}, {" \t\n 0xffffffff", true, 16, (std::numeric_limits<uint32_t>::max)()}, {" \f\v 46", true, 10, 46}, // must accept weird whitespace {" \t\n 72717222", true, 8, 072717222}, {" \t\n 072717222", true, 8, 072717222}, {" \t\n 072717228", false, 8, 07271722}, {"0", true, 0, 0}, // Base-10 version. {"34234324", true, 0, 34234324}, {"4294967295", true, 0, (std::numeric_limits<uint32_t>::max)()}, {"34234324 \n\t", true, 10, 34234324}, // Unusual base {"0", true, 3, 0}, {"2", true, 3, 2}, {"11", true, 3, 4}, // Invalid uints. {"", false, 0, 0}, {"  ", false, 0, 0}, {"abc", false, 0, 0}, // would be valid hex, but prefix is missing {"34234324a", false, 0, 34234324}, {"34234.3", false, 0, 34234}, {"-1", false, 0, 0}, {"   -123", false, 0, 0}, {" \t\n -123", false, 0, 0}, // Out of bounds. {"4294967296", false, 0, (std::numeric_limits<uint32_t>::max)()}, {"0x100000000", false, 0, (std::numeric_limits<uint32_t>::max)()}, {nullptr, false, 0, 0}, }};
107 Возвращает test_cases
```

<a id="sym-2070106"></a>

## absl::strings_internal::strtouint64_test_cases

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/numbers_test_common.h, строка 117 · function

```
const std::array<uint64_test_case,34> & absl::strings_internal::strtouint64_test_cases()
```

Границы Ctags · строки 117–178

```
118 Объявляет — static const std::array<uint64_test_case, 34> test_cases{{ {"0x3423432448783446", true, 16, int64_t{0x3423432448783446}}, {"3423432448783446", true, 16, int64_t{0x3423432448783446}}, {"0", true, 16, 0}, {"000", true, 0, 0}, {"0", true, 0, 0}, {" \t\n 0xffffffffffffffff", true, 16, (std::numeric_limits<uint64_t>::max)()}, {"012345670123456701234", true, 8, int64_t{012345670123456701234}}, {"12345670123456701234", true, 8, int64_t{012345670123456701234}}, {"12845670123456701234", false, 8, 0}, // Base-10 version. {"34234324487834466", true, 0, int64_t{34234324487834466}}, {" \t\n 18446744073709551615", true, 0, (std::numeric_limits<uint64_t>::max)()}, {"34234324487834466 \n\t ", true, 0, int64_t{34234324487834466}}, {" \f\v 46", true, 10, 46}, // must accept weird whitespace // Unusual base {"0", true, 3, 0}, {"2", true, 3, 2}, {"11", true, 3, 4}, {"0", true, 0, 0}, // Invalid uints. {"", false, 0, 0}, {"  ", false, 0, 0}, {"abc", false, 0, 0}, {"34234324487834466a", false, 0, 0}, {"34234487834466.3", false, 0, 0}, {"-1", false, 0, 0}, {"   -123", false, 0, 0}, {" \t\n -123", false, 0, 0}, // Out of bounds. {"18446744073709551616", false, 10, 0}, {"18446744073709551616", false, 0, 0}, {"0x10000000000000000", false, 16, (std::numeric_limits<uint64_t>::max)()}, {"0X10000000000000000", false, 16, (std::numeric_limits<uint64_t>::max)()}, // 0X versus 0x. {"0x10000000000000000", false, 0, (std::numeric_limits<uint64_t>::max)()}, {"0X10000000000000000", false, 0, (std::numeric_limits<uint64_t>::max)()}, // 0X versus 0x. {"0x1234", true, 16, 0x1234}, // Base-10 string version. {"1234", true, 0, 1234}, {nullptr, false, 0, 0}, }};
177 Возвращает test_cases
```

<a id="sym-2070107"></a>

## absl::strings_internal::OStringStream::OStringStream

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 72 · function

```
absl::strings_internal::OStringStream::OStringStream(std::string * str)
```

AST · строки 72–73

```
73 Инициализирует — : std::ostream(&buf_), buf_(str)
73 Пустое тело функции.
```

<a id="sym-2070108"></a>

## absl::strings_internal::OStringStream::OStringStream

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 74 · function

```
absl::strings_internal::OStringStream::OStringStream(OStringStream && that)
```

AST · строки 74–78

```
75 Инициализирует — : std::ostream(std::move(static_cast<std::ostream&>(that))), buf_(that.buf_)
77 Вызывает rdbuf(&buf_)
```

<a id="sym-2070109"></a>

## absl::strings_internal::OStringStream::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 79 · function

```
OStringStream & absl::strings_internal::OStringStream::operator =(OStringStream && that)
```

Границы Ctags · строки 79–84

```
80 Вызывает std::ostream::operator=(std::move(static_cast<std::ostream&>(that)))
81 Записывает в buf_ значение that.buf_
82 Вызывает rdbuf(&buf_)
83 Возвращает *this
```

<a id="sym-2070110"></a>

## absl::strings_internal::OStringStream::str

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 86 · function

```
std::string * absl::strings_internal::OStringStream::str()
```

Возвращает результат buf_.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает buf_.str()
```

<a id="sym-2070111"></a>

## absl::strings_internal::OStringStream::str

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 87 · function

```
const std::string * absl::strings_internal::OStringStream::str() const
```

Возвращает результат buf_.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает buf_.str()
```

<a id="sym-2070112"></a>

## absl::strings_internal::OStringStream::str

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 88 · function

```
void absl::strings_internal::OStringStream::str(std::string * str)
```

Передаёт управление buf_.str с аргументами str. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает buf_.str(str)
```

<a id="sym-2070113"></a>

## absl::strings_internal::OStringStream::Streambuf::Streambuf

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 93 · function

```
absl::strings_internal::OStringStream::Streambuf::Streambuf(std::string * str)
```

AST · строки 93–93

```
93 Инициализирует — : str_(str)
93 Пустое тело функции.
```

<a id="sym-2070114"></a>

## absl::strings_internal::OStringStream::Streambuf::Streambuf

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 94 · prototype

```
absl::strings_internal::OStringStream::Streambuf::Streambuf(const Streambuf &)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2070115"></a>

## absl::strings_internal::OStringStream::Streambuf::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 95 · prototype

```
Streambuf & absl::strings_internal::OStringStream::Streambuf::operator =(const Streambuf &)
```

Явное объявление · строки 95–95

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2070116"></a>

## absl::strings_internal::OStringStream::Streambuf::str

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 97 · function

```
std::string * absl::strings_internal::OStringStream::Streambuf::str()
```

AST · строки 97–97

```
97 Возвращает str_
```

<a id="sym-2070117"></a>

## absl::strings_internal::OStringStream::Streambuf::str

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 98 · function

```
const std::string * absl::strings_internal::OStringStream::Streambuf::str() const
```

AST · строки 98–98

```
98 Возвращает str_
```

<a id="sym-2070118"></a>

## absl::strings_internal::OStringStream::Streambuf::str

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 99 · function

```
void absl::strings_internal::OStringStream::Streambuf::str(std::string * str)
```

Выполняет присваивание str_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в str_ значение str
```

<a id="sym-2070119"></a>

## absl::strings_internal::OStringStream::Streambuf::overflow

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 102 · prototype

```
int_type absl::strings_internal::OStringStream::Streambuf::overflow(int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070120"></a>

## absl::strings_internal::OStringStream::Streambuf::xsputn

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/ostringstream.h, строка 103 · prototype

```
std::streamsize absl::strings_internal::OStringStream::Streambuf::xsputn(const char * s,std::streamsize n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070121"></a>

## absl::strings_internal::Pow10

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/pow10_helper.h, строка 34 · prototype

```
double absl::strings_internal::Pow10(int exp)
```

Комментарий исходника

```
Computes the precise value of 10^exp. (I.e. the nearest representable
double to the exact value, rounding to nearest-even in the (single) case of
being exactly halfway between.)
```

<a id="sym-2070122"></a>

## absl::strings_internal::ResizeUninitializedTraits::Resize

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/resize_uninitialized.h, строка 38 · function

```
void absl::strings_internal::ResizeUninitializedTraits::Resize(string_type * s,size_t new_size)
```

Передаёт управление s->resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает s->resize(new_size)
```

<a id="sym-2070123"></a>

## absl::strings_internal::ResizeUninitializedTraits::Resize

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/resize_uninitialized.h, строка 47 · function

```
void absl::strings_internal::ResizeUninitializedTraits::Resize(string_type * s,size_t new_size)
```

Передаёт управление s->__resize_default_init с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает s->__resize_default_init(new_size)
```

<a id="sym-2070124"></a>

## absl::strings_internal::STLStringSupportsNontrashingResize

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/resize_uninitialized.h, строка 58 · function

```
bool absl::strings_internal::STLStringSupportsNontrashingResize(string_type *)
```

AST · строки 58–60

```
59 Возвращает ResizeUninitializedTraits<string_type>::HasMember::value
```

<a id="sym-2070125"></a>

## absl::strings_internal::STLStringResizeUninitialized

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/resize_uninitialized.h, строка 67 · function

```
void absl::strings_internal::STLStringResizeUninitialized(string_type * s,size_t new_size)
```

AST · строки 67–69

```
68 Вызывает ResizeUninitializedTraits<string_type>::Resize(s, new_size)
```

<a id="sym-2070126"></a>

## absl::strings_internal::STLStringReserveAmortized

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/resize_uninitialized.h, строка 75 · function

```
void absl::strings_internal::STLStringReserveAmortized(string_type * s,size_t new_size)
```

AST · строки 75–81

```
76 Объявляет — const size_t cap = s->capacity();
77 Если (new_size > cap)
79   Вызывает s->reserve((std::max)(new_size, 2 * cap))
```

<a id="sym-2070127"></a>

## absl::strings_internal::AppendUninitializedTraits::Append

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/resize_uninitialized.h, строка 87 · function

```
void absl::strings_internal::AppendUninitializedTraits::Append(string_type * s,size_t n)
```

AST с фрагментами · строки 87–89

```
88 Вызывает s->append(n, typename string_type::value_type())
```

<a id="sym-2070128"></a>

## absl::strings_internal::AppendUninitializedTraits::Append

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/resize_uninitialized.h, строка 96 · function

```
void absl::strings_internal::AppendUninitializedTraits::Append(string_type * s,size_t n)
```

Передаёт управление s->__append_default_init с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает s->__append_default_init(n)
```

<a id="sym-2070129"></a>

## absl::strings_internal::STLStringResizeUninitializedAmortized

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/resize_uninitialized.h, строка 106 · function

```
void absl::strings_internal::STLStringResizeUninitializedAmortized(string_type * s,size_t new_size)
```

AST · строки 106–113

```
107 Объявляет — const size_t size = s->size();
108 Если (new_size > size)
109   Вызывает AppendUninitializedTraits<string_type>::Append(s, new_size - size)
110 Иначе
111   Вызывает s->erase(new_size)
```

<a id="sym-2070130"></a>

## absl::str_format_internal::AbslFormatConvert

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 88 · prototype

```
void absl::str_format_internal::AbslFormatConvert()
```

Комментарий исходника

```
These declarations prevent ADL lookup from continuing in absl namespaces,
we are deliberately using these as ADL hooks and want them to consider
non-absl namespaces only.
```

<a id="sym-2070131"></a>

## absl::str_format_internal::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 89 · prototype

```
void absl::str_format_internal::AbslStringify()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 158](symbols-2071.md#sym-2070146) · [строка 177](symbols-2071.md#sym-2070147)

<a id="sym-2070132"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 92 · prototype

```
bool absl::str_format_internal::ConvertIntArg(T v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070133"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 98 · prototype

```
bool absl::str_format_internal::ConvertIntArg(char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
Forward declarations of internal `ConvertIntArg` function template
instantiations are here to avoid including the template body in the headers
and instantiating it in large numbers of translation units. Explicit
instantiations can be found in "absl/strings/internal/str_format/arg.cc"
```

<a id="sym-2070134"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 100 · prototype

```
bool absl::str_format_internal::ConvertIntArg(signed char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070135"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 103 · prototype

```
bool absl::str_format_internal::ConvertIntArg(unsigned char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070136"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 106 · prototype

```
bool absl::str_format_internal::ConvertIntArg(wchar_t v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070137"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 109 · prototype

```
bool absl::str_format_internal::ConvertIntArg(short v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070138"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 112 · prototype

```
bool absl::str_format_internal::ConvertIntArg(unsigned short v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070139"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 115 · prototype

```
bool absl::str_format_internal::ConvertIntArg(int v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070140"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 117 · prototype

```
bool absl::str_format_internal::ConvertIntArg(unsigned int v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070141"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 120 · prototype

```
bool absl::str_format_internal::ConvertIntArg(long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070142"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 122 · prototype

```
bool absl::str_format_internal::ConvertIntArg(unsigned long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070143"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 125 · prototype

```
bool absl::str_format_internal::ConvertIntArg(long long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070144"></a>

## absl::str_format_internal::ConvertIntArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 128 · prototype

```
bool absl::str_format_internal::ConvertIntArg(unsigned long long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070145"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 133 · function

```
decltype(AbslFormatConvert (v,std::declval<const FormatConversionSpec &> (),std::declval<FormatSink * > ())) absl::str_format_internal::FormatConvertImpl(const T & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 133–145

```
138 Операция — using FormatConversionSpecT = absl::enable_if_t<sizeof(const T& (*)()) != 0, FormatConversionSpec>;
140 Операция — using FormatSinkT = absl::enable_if_t<sizeof(const T& (*)()) != 0, FormatSink>;
142 Объявляет — auto fcs = conv.Wrap<FormatConversionSpecT>();
143 Объявляет — auto fs = sink->Wrap<FormatSinkT>();
144 Возвращает AbslFormatConvert(v, fcs, &fs)
```

<a id="sym-2070146"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 148 · function

```
std::enable_if_t<std::is_enum<T>::value && std::is_void<decltype(AbslStringify (std::declval<FormatSink &> (),v)) >::value,IntegralConvertResult> absl::str_format_internal::FormatConvertImpl(const T & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 148–164

```
154 Если (conv.conversion_char() == FormatConversionCharInternal::v)
155   Операция — using FormatSinkT = absl::enable_if_t<sizeof(const T& (*)()) != 0, FormatSink>;
157   Объявляет — auto fs = sink->Wrap<FormatSinkT>();
158   Вызывает AbslStringify(fs, v)
159   Возвращает {true}
160 Иначе
161   Возвращает {ConvertIntArg( static_cast<typename std::underlying_type<T>::type>(v), conv, sink)}
```

<a id="sym-2070147"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 167 · function

```
absl::str_format_internal::FormatConvertImpl(const T & v,FormatConversionSpecImpl,FormatSinkImpl * sink)
```

AST · строки 167–179

```
174 Операция — using FormatSinkT = absl::enable_if_t<sizeof(const T& (*)()) != 0, FormatSink>;
176 Объявляет — auto fs = sink->Wrap<FormatSinkT>();
177 Вызывает AbslStringify(fs, v)
178 Возвращает {true}
```

<a id="sym-2070148"></a>

## absl::str_format_internal::VoidPtr::VoidPtr

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 197 · prototype

```
absl::str_format_internal::VoidPtr::VoidPtr()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2070149"></a>

## absl::str_format_internal::VoidPtr::VoidPtr

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 200 · function

```
absl::str_format_internal::VoidPtr::VoidPtr(T * ptr)
```

AST · строки 200–201

```
201 Инициализирует — : value(ptr ? reinterpret_cast<uintptr_t>(ptr) : 0)
201 Пустое тело функции.
```

<a id="sym-2070150"></a>

## absl::str_format_internal::ExtractCharSet

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 206 · function

```
FormatConversionCharSet absl::str_format_internal::ExtractCharSet(FormatConvertResult<C>)
```

AST · строки 206–208

```
207 Возвращает C
```

<a id="sym-2070151"></a>

## absl::str_format_internal::ExtractCharSet

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 211 · function

```
FormatConversionCharSet absl::str_format_internal::ExtractCharSet(ArgConvertResult<C>)
```

AST · строки 211–213

```
212 Возвращает C
```

<a id="sym-2070152"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 215 · prototype

```
ArgConvertResult<FormatConversionCharSetInternal::p> absl::str_format_internal::FormatConvertImpl(VoidPtr v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070153"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 222 · prototype

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(const std::string & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070154"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 225 · prototype

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(const std::wstring & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070155"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 228 · prototype

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(string_view v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070156"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 232 · prototype

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(std::wstring_view v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070157"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 236 · function

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(std::string_view v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 236–240

```
239 Возвращает FormatConvertImpl(absl::string_view(v.data(), v.size()), conv, sink)
```

<a id="sym-2070158"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 247 · prototype

```
StringPtrConvertResult absl::str_format_internal::FormatConvertImpl(const char * v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070159"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 250 · prototype

```
StringPtrConvertResult absl::str_format_internal::FormatConvertImpl(const wchar_t * v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070160"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 255 · prototype

```
StringPtrConvertResult absl::str_format_internal::FormatConvertImpl(std::nullptr_t,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
This overload is needed to disambiguate, since `nullptr` could match either
of the other overloads equally well.
```

<a id="sym-2070161"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 261 · function

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(const AbslCord & value,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 261–295

```
264 Объявляет — bool is_left = conv.has_left_flag();
265 Объявляет — size_t space_remaining = 0;
267 Объявляет — int width = conv.width();
268 Если (width >= 0)
268   Записывает в space_remaining значение static_cast<size_t>(width)
270 Объявляет — size_t to_write = value.size();
272 Объявляет — int precision = conv.precision();
273 Если (precision >= 0)
274   Записывает в to_write значение (std::min)(to_write, static_cast<size_t>(precision))
276 Записывает в space_remaining значение Excess(to_write, space_remaining)
278 Если (space_remaining > 0 && !is_left)
278   Вызывает sink->Append(space_remaining, ' ')
280 Перебор — for (string_view piece : value.Chunks())
281   Если (piece.size() > to_write)
282     Вызывает piece.remove_suffix(piece.size() - to_write)
283     Записывает в to_write значение 0
284   Иначе
285     Обновляет to_write операцией -= с piece.size()
287   Вызывает sink->Append(piece)
288   Если (to_write == 0)
289     Выходит из ближайшего цикла или switch — break;
293 Если (space_remaining > 0 && is_left)
293   Вызывает sink->Append(space_remaining, ' ')
294 Возвращает {true}
```

<a id="sym-2070162"></a>

## absl::str_format_internal::ConvertBoolArg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 297 · prototype

```
bool absl::str_format_internal::ConvertBoolArg(bool v,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070163"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 300 · prototype

```
FloatingConvertResult absl::str_format_internal::FormatConvertImpl(float v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
Floats.
```

<a id="sym-2070164"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 302 · prototype

```
FloatingConvertResult absl::str_format_internal::FormatConvertImpl(double v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070165"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 304 · prototype

```
FloatingConvertResult absl::str_format_internal::FormatConvertImpl(long double v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070166"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 309 · prototype

```
CharConvertResult absl::str_format_internal::FormatConvertImpl(char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
Chars.
```

<a id="sym-2070167"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 311 · prototype

```
CharConvertResult absl::str_format_internal::FormatConvertImpl(wchar_t v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070168"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 316 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(signed char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
Ints.
```

<a id="sym-2070169"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 319 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070170"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 322 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(short v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070171"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 325 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned short v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070172"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 328 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(int v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070173"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 330 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070174"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 333 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070175"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 336 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070176"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 339 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(long long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070177"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 342 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned long long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070178"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 345 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(int128 v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070179"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 347 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(uint128 v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070180"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 354 · function

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(T v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 354–361

```
356 Если (conv.conversion_char() == FormatConversionCharInternal::v)
357   Возвращает {ConvertBoolArg(v, sink)}
360 Возвращает FormatConvertImpl(static_cast<int>(v), conv, sink)
```

<a id="sym-2070181"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 370 · prototype

```
absl::str_format_internal::FormatConvertImpl(T v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070182"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 373 · function

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(const StreamedWrapper<T> & v,FormatConversionSpecImpl conv,FormatSinkImpl * out)
```

AST · строки 373–380

```
376 Объявляет — std::ostringstream oss;
377 Операция — oss << v.v_
378 Если (!oss)
378   Возвращает {false}
379 Возвращает str_format_internal::FormatConvertImpl(oss.str(), conv, out)
```

<a id="sym-2070183"></a>

## absl::str_format_internal::FormatCountCaptureHelper::ConvertHelper

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 386 · function

```
ArgConvertResult<FormatConversionCharSetInternal::n> absl::str_format_internal::FormatCountCaptureHelper::ConvertHelper(const FormatCountCapture & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 386–397

```
389 Объявляет — const absl::enable_if_t<sizeof(T) != 0, FormatCountCapture>& v2 = v;
391 Если (conv.conversion_char() != str_format_internal::FormatConversionCharInternal::n)
393   Возвращает {false}
395 Записывает в *v2.p_ значение static_cast<int>(sink->size())
396 Возвращает {true}
```

<a id="sym-2070184"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 401 · function

```
ArgConvertResult<FormatConversionCharSetInternal::n> absl::str_format_internal::FormatConvertImpl(const FormatCountCapture & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Возвращает результат FormatCountCaptureHelper::ConvertHelper с аргументами v, conv, sink. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–405

```
404 Возвращает FormatCountCaptureHelper::ConvertHelper(v, conv, sink)
```

<a id="sym-2070185"></a>

## absl::str_format_internal::FormatArgImplFriend::ToInt

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 411 · function

```
bool absl::str_format_internal::FormatArgImplFriend::ToInt(Arg arg,int * out)
```

Возвращает результат arg.dispatcher_ с аргументами arg.data_, {}, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–415

```
414 Возвращает arg.dispatcher_(arg.data_, {}, out)
```

<a id="sym-2070186"></a>

## absl::str_format_internal::FormatArgImplFriend::Convert

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 418 · function

```
bool absl::str_format_internal::FormatArgImplFriend::Convert(Arg arg,FormatConversionSpecImpl conv,FormatSinkImpl * out)
```

Возвращает результат arg.dispatcher_ с аргументами arg.data_, conv, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает arg.dispatcher_(arg.data_, conv, out)
```

<a id="sym-2070187"></a>

## absl::str_format_internal::FormatArgImplFriend::GetVTablePtrForTest

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 424 · function

```
Arg::Dispatcher absl::str_format_internal::FormatArgImplFriend::GetVTablePtrForTest(Arg arg)
```

AST · строки 424–426

```
425 Возвращает arg.dispatcher_
```

<a id="sym-2070188"></a>

## absl::str_format_internal::ArgumentToConv

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 430 · function

```
FormatConversionCharSet absl::str_format_internal::ArgumentToConv()
```

AST · строки 430–436

```
431 Операция — using ConvResult = decltype(str_format_internal::FormatConvertImpl( std::declval<const Arg&>(), std::declval<const FormatConversionSpecImpl&>(), std::declval<FormatSinkImpl*>()));
435 Возвращает absl::str_format_internal::ExtractCharSet(ConvResult{})
```

<a id="sym-2070189"></a>

## absl::str_format_internal::FormatArgImpl::FormatArgImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 505 · function

```
absl::str_format_internal::FormatArgImpl::FormatArgImpl(const T & value)
```

AST · строки 505–511

```
506 Операция — using D = typename DecayType<T>::type;
507 Операция — static_assert( std::is_same<D, const T&>::value || storage_policy<D>::value == ByValue, "Decayed types must be stored by value");
510 Вызывает Init(static_cast<D>(value))
```

<a id="sym-2070190"></a>

## absl::str_format_internal::FormatArgImpl::Manager::SetValue

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 520 · function

```
Data absl::str_format_internal::FormatArgImpl::Manager::SetValue(const T & value)
```

AST · строки 520–524

```
521 Объявляет — Data data;
522 Записывает в data.ptr значение std::addressof(value)
523 Возвращает data
```

<a id="sym-2070191"></a>

## absl::str_format_internal::FormatArgImpl::Manager::Value

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 526 · function

```
const T & absl::str_format_internal::FormatArgImpl::Manager::Value(Data arg)
```

Границы Ctags · строки 526–526

```
526 Возвращает *static_cast<const T*>(arg.ptr)
```

<a id="sym-2070192"></a>

## absl::str_format_internal::FormatArgImpl::Manager::SetValue

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 531 · function

```
Data absl::str_format_internal::FormatArgImpl::Manager::SetValue(const T & value)
```

AST · строки 531–535

```
532 Объявляет — Data data;
533 Записывает в data.volatile_ptr значение &value
534 Возвращает data
```

<a id="sym-2070193"></a>

## absl::str_format_internal::FormatArgImpl::Manager::Value

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 537 · function

```
const T & absl::str_format_internal::FormatArgImpl::Manager::Value(Data arg)
```

Границы Ctags · строки 537–539

```
538 Возвращает *static_cast<const T*>(arg.volatile_ptr)
```

<a id="sym-2070194"></a>

## absl::str_format_internal::FormatArgImpl::Manager::SetValue

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 544 · function

```
Data absl::str_format_internal::FormatArgImpl::Manager::SetValue(const T & value)
```

AST · строки 544–548

```
545 Объявляет — Data data;
546 Вызывает memcpy(data.buf, &value, sizeof(value))
547 Возвращает data
```

<a id="sym-2070195"></a>

## absl::str_format_internal::FormatArgImpl::Manager::Value

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 550 · function

```
T absl::str_format_internal::FormatArgImpl::Manager::Value(Data arg)
```

AST · строки 550–554

```
551 Объявляет — T value;
552 Вызывает memcpy(&value, arg.buf, sizeof(T))
553 Возвращает value
```

<a id="sym-2070196"></a>

## absl::str_format_internal::FormatArgImpl::Init

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 558 · function

```
void absl::str_format_internal::FormatArgImpl::Init(const T & value)
```

AST · строки 558–561

```
559 Записывает в data_ значение Manager<T>::SetValue(value)
560 Записывает в dispatcher_ значение &Dispatch<T>
```

<a id="sym-2070197"></a>

## absl::str_format_internal::FormatArgImpl::ToIntVal

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 564 · function

```
int absl::str_format_internal::FormatArgImpl::ToIntVal(const T & val)
```

AST · строки 564–576

```
565 Операция — using CommonType = typename std::conditional<std::is_signed<T>::value, int64_t, uint64_t>::type;
567 Если (static_cast<CommonType>(val) > static_cast<CommonType>((std::numeric_limits<int>::max)()))
569   Возвращает (std::numeric_limits<int>::max)()
570 Иначе
570   Если (std::is_signed<T>::value && static_cast<CommonType>(val) < static_cast<CommonType>((std::numeric_limits<int>::min)()))
573     Возвращает (std::numeric_limits<int>::min)()
575 Возвращает static_cast<int>(val)
```

<a id="sym-2070198"></a>

## absl::str_format_internal::FormatArgImpl::ToInt

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 579 · function

```
bool absl::str_format_internal::FormatArgImpl::ToInt(Data arg,int * out,std::true_type,std::false_type)
```

AST · строки 579–583

```
581 Записывает в *out значение ToIntVal(Manager<T>::Value(arg))
582 Возвращает true
```

<a id="sym-2070199"></a>

## absl::str_format_internal::FormatArgImpl::ToInt

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 586 · function

```
bool absl::str_format_internal::FormatArgImpl::ToInt(Data arg,int * out,std::false_type,std::true_type)
```

AST · строки 586–591

```
588 Записывает в *out значение ToIntVal(static_cast<typename std::underlying_type<T>::type>( Manager<T>::Value(arg)))
590 Возвращает true
```

<a id="sym-2070200"></a>

## absl::str_format_internal::FormatArgImpl::ToInt

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 594 · function

```
bool absl::str_format_internal::FormatArgImpl::ToInt(Data,int *,std::false_type,std::false_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 594–596

```
595 Возвращает false
```

<a id="sym-2070201"></a>

## absl::str_format_internal::FormatArgImpl::Dispatch

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 599 · function

```
bool absl::str_format_internal::FormatArgImpl::Dispatch(Data arg,FormatConversionSpecImpl spec,void * out)
```

AST · строки 599–614

```
601 Если (ABSL_PREDICT_FALSE(spec.conversion_char() == FormatConversionCharInternal::kNone))
603   Возвращает ToInt<T>(arg, static_cast<int*>(out), std::is_integral<T>(), std::is_enum<T>())
606 Если (ABSL_PREDICT_FALSE(!Contains(ArgumentToConv<T>(), spec.conversion_char())))
608   Возвращает false
610 Возвращает str_format_internal::FormatConvertImpl( Manager<T>::Value(arg), spec, static_cast<FormatSinkImpl*>(out)) .value
```

<a id="sym-2070202"></a>

## absl::str_format_internal::ABSL_INTERNAL_FORMAT_DISPATCH_OVERLOADS_EXPAND_

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/arg.h, строка 664 · prototype

```
absl::str_format_internal::ABSL_INTERNAL_FORMAT_DISPATCH_OVERLOADS_EXPAND_(extern)
```

[Одноимённые определения макроса](macros.md#macro-10)

<a id="sym-2070203"></a>

## absl::str_format_internal::BoundConversion::arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 43 · function

```
const FormatArgImpl * absl::str_format_internal::BoundConversion::arg() const
```

AST · строки 43–43

```
43 Возвращает arg_
```

<a id="sym-2070204"></a>

## absl::str_format_internal::BoundConversion::set_arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 44 · function

```
void absl::str_format_internal::BoundConversion::set_arg(const FormatArgImpl * a)
```

Выполняет присваивание arg_ из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в arg_ значение a
```

<a id="sym-2070205"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 53 · prototype

```
absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl()
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070206"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 55 · function

```
absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl(string_view s)
```

AST · строки 55–56

```
56 Инициализирует — : data_(s.data()), size_(s.size())
56 Пустое тело функции.
```

<a id="sym-2070207"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 57 · function

```
absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl(const str_format_internal::ParsedFormatBase * pc)
```

AST · строки 57–59

```
59 Инициализирует — : data_(pc), size_(~size_t{})
59 Пустое тело функции.
```

<a id="sym-2070208"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::has_parsed_conversion

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 61 · function

```
bool absl::str_format_internal::UntypedFormatSpecImpl::has_parsed_conversion() const
```

AST · строки 61–61

```
61 Возвращает size_ == ~size_t{}
```

<a id="sym-2070209"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::str

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 63 · function

```
string_view absl::str_format_internal::UntypedFormatSpecImpl::str() const
```

AST · строки 63–66

```
64 Вызывает assert(!has_parsed_conversion())
65 Возвращает string_view(static_cast<const char*>(data_), size_)
```

<a id="sym-2070210"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::parsed_conversion

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 67 · function

```
const str_format_internal::ParsedFormatBase * absl::str_format_internal::UntypedFormatSpecImpl::parsed_conversion() const
```

AST · строки 67–70

```
68 Вызывает assert(has_parsed_conversion())
69 Возвращает static_cast<const str_format_internal::ParsedFormatBase*>(data_)
```

<a id="sym-2070211"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::Extract

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 73 · function

```
const UntypedFormatSpecImpl & absl::str_format_internal::UntypedFormatSpecImpl::Extract(const T & s)
```

Границы Ctags · строки 73–75

```
74 Возвращает s.spec_
```

<a id="sym-2070212"></a>

## absl::str_format_internal::FormatSpecTemplate::ErrorMaker::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 97 · function

```
bool absl::str_format_internal::FormatSpecTemplate::ErrorMaker::operator ()(int) const
```

AST · строки 97–97

```
97 Возвращает res
```

<a id="sym-2070213"></a>

## absl::str_format_internal::FormatSpecTemplate::CheckArity

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 101 · function

```
bool absl::str_format_internal::FormatSpecTemplate::CheckArity(ErrorMaker<true> SpecifierCount={},ErrorMaker<i==j> ParametersPassed={})
```

Границы Ctags · строки 101–107

```
103 Операция — static_assert(SpecifierCount(i) == ParametersPassed(j), "Number of arguments passed must match the number of " "conversion specifiers.");
106 Возвращает true
```

<a id="sym-2070214"></a>

## absl::str_format_internal::FormatSpecTemplate::CheckMatch

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 111 · function

```
bool absl::str_format_internal::FormatSpecTemplate::CheckMatch(ErrorMaker<Contains (specified,passed)> MismatchedArgumentNumber={})
```

Границы Ctags · строки 111–116

```
113 Операция — static_assert(MismatchedArgumentNumber(arg), "Passed argument must match specified format.");
115 Возвращает true
```

<a id="sym-2070215"></a>

## absl::str_format_internal::FormatSpecTemplate::CheckMatches

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 119 · function

```
bool absl::str_format_internal::FormatSpecTemplate::CheckMatches(absl::index_sequence<I...>)
```

AST · строки 119–123

```
120 Объявляет — bool res[] = {true, CheckMatch<Args, C, I + 1>()...};
121 Операция — (void)res
122 Возвращает true
```

<a id="sym-2070216"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 131 · prototype

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(...)
```

Комментарий исходника

```
Honeypot overload for when the string is not constexpr.
We use the 'unavailable' attribute to give a better compiler error than
just 'method is deleted'.
```

<a id="sym-2070217"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 141 · prototype

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(const char * s)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070219)

Комментарий исходника

```
Honeypot overload for when the format is constexpr and invalid.
We use the 'unavailable' attribute to give a better compiler error than
just 'method is deleted'.
To avoid checking the format twice, we just check that the format is
constexpr. If it is valid, then the overload below will kick in.
We add the template here to make this overload have lower priority.
```

<a id="sym-2070218"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 148 · function

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(string_view s)
```

AST · строки 148–154

```
151 Инициализирует — : Base("to avoid noise in the compiler error")
152 Операция — static_assert(sizeof(T*) == 0, "Format specified does not match the arguments passed.");
```

<a id="sym-2070219"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 157 · function

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(const char * s)
```

AST · строки 157–159

```
159 Инициализирует — : Base(s)
159 Пустое тело функции.
```

<a id="sym-2070220"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 161 · function

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(string_view s)
```

AST · строки 161–163

```
163 Инициализирует — : Base(s)
163 Пустое тело функции.
```

<a id="sym-2070221"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 173 · function

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(const ExtendedParsedFormat<C...> & pc)
```

AST · строки 173–177

```
174 Инициализирует — : Base(&pc)
175 Вызывает CheckArity<sizeof...(C), sizeof...(Args)>()
176 Вызывает CheckMatches<C...>(absl::make_index_sequence<sizeof...(C)>{})
```

<a id="sym-2070222"></a>

## absl::str_format_internal::Streamable::Streamable

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 182 · function

```
absl::str_format_internal::Streamable::Streamable(const UntypedFormatSpecImpl & format,absl::Span<const FormatArgImpl> args)
```

AST · строки 182–184

```
184 Инициализирует — : format_(format), args_(args.begin(), args.end())
184 Пустое тело функции.
```

<a id="sym-2070223"></a>

## absl::str_format_internal::Streamable::Print

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 186 · prototype

```
std::ostream & absl::str_format_internal::Streamable::Print(std::ostream & os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070224"></a>

## absl::str_format_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 188 · function

```
std::ostream & absl::str_format_internal::operator <<(std::ostream & os,const Streamable & l)
```

Возвращает результат l.Print с аргументами os. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188–190

```
189 Возвращает l.Print(os)
```

<a id="sym-2070225"></a>

## absl::str_format_internal::Summarize

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 198 · prototype

```
std::string absl::str_format_internal::Summarize(UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Комментарий исходника

```
for testing
```

<a id="sym-2070226"></a>

## absl::str_format_internal::BindWithPack

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 200 · prototype

```
bool absl::str_format_internal::BindWithPack(const UnboundConversion * props,absl::Span<const FormatArgImpl> pack,BoundConversion * bound)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070227"></a>

## absl::str_format_internal::FormatUntyped

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 203 · prototype

```
bool absl::str_format_internal::FormatUntyped(FormatRawSinkImpl raw_sink,UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070228"></a>

## absl::str_format_internal::AppendPack

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 206 · prototype

```
std::string & absl::str_format_internal::AppendPack(std::string * out,UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070229"></a>

## absl::str_format_internal::FormatPack

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 209 · prototype

```
std::string absl::str_format_internal::FormatPack(UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070230"></a>

## absl::str_format_internal::FprintF

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 212 · prototype

```
int absl::str_format_internal::FprintF(std::FILE * output,UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070231"></a>

## absl::str_format_internal::SnprintF

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 214 · prototype

```
int absl::str_format_internal::SnprintF(char * output,size_t size,UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070232"></a>

## absl::str_format_internal::StreamedWrapper::StreamedWrapper

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/bind.h, строка 222 · function

```
absl::str_format_internal::StreamedWrapper::StreamedWrapper(const T & v)
```

AST · строки 222–222

```
222 Инициализирует — : v_(v)
222 Пустое тело функции.
```

<a id="sym-2070233"></a>

## absl::str_format_internal::ValidFormatImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/checker.h, строка 45 · function

```
bool absl::str_format_internal::ValidFormatImpl(string_view format)
```

AST · строки 45–92

```
46 Объявляет — int next_arg = 0;
47 Объявляет — const char* p = format.data();
48 Объявляет — const char* const end = p + format.size();
49 Объявляет — constexpr FormatConversionCharSet kAllowedConvs[(std::max)(sizeof...(C), size_t{1})] = {C...};
51 Объявляет — bool used[(std::max)(sizeof...(C), size_t{1})]{};
52 Объявляет — constexpr int kNumArgs = sizeof...(C);
53 Цикл с условием — while (p != end)
54   Цикл с условием — while (p != end && *p != '%')
54     Операция — ++p
55   Если (p == end)
56     Выходит из ближайшего цикла или switch — break;
58   Если (p + 1 >= end)
58     Возвращает false
59   Если (p[1] == '%')
61     Обновляет p операцией += с 2
62     Переходит к следующей итерации — continue;
65   Объявляет — UnboundConversion conv(absl::kConstInit);
66   Записывает в p значение ConsumeUnboundConversion(p + 1, end, &conv, &next_arg)
67   Если (p == nullptr)
67     Возвращает false
68   Если (conv.arg_position <= 0 || conv.arg_position > kNumArgs)
69     Возвращает false
71   Если (!Contains(kAllowedConvs[conv.arg_position - 1], conv.conv))
72     Возвращает false
74   Записывает в used[conv.arg_position - 1] значение true
75   Перебор — for (auto extra : {conv.width, conv.precision})
76     Если (extra.is_from_arg())
77       Объявляет — int pos = extra.get_from_arg();
78       Если (pos <= 0 || pos > kNumArgs)
78         Возвращает false
79       Записывает в used[pos - 1] значение true
80       Если (!Contains(kAllowedConvs[pos - 1], '*'))
81         Возвращает false
86 Если (sizeof...(C) != 0)
87   Перебор — for (bool b : used)
88     Если (!b)
88       Возвращает false
91 Возвращает true
```

<a id="sym-2070234"></a>

## absl::str_format_internal::UnboundConversion::UnboundConversion

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 36 · function

```
absl::str_format_internal::UnboundConversion::UnboundConversion()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2070235"></a>

## absl::str_format_internal::UnboundConversion::UnboundConversion

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 40 · function

```
absl::str_format_internal::UnboundConversion::UnboundConversion(absl::ConstInitType)
```

AST · строки 40–41

```
41 Инициализирует — : arg_position{}, width{}, precision{}
41 Пустое тело функции.
```

<a id="sym-2070236"></a>

## absl::str_format_internal::UnboundConversion::InputValue::set_value

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 45 · function

```
void absl::str_format_internal::UnboundConversion::InputValue::set_value(int value)
```

AST · строки 45–48

```
46 Вызывает assert(value >= 0)
47 Записывает в value_ значение value
```

<a id="sym-2070237"></a>

## absl::str_format_internal::UnboundConversion::InputValue::value

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 49 · function

```
int absl::str_format_internal::UnboundConversion::InputValue::value() const
```

AST · строки 49–49

```
49 Возвращает value_
```

<a id="sym-2070238"></a>

## absl::str_format_internal::UnboundConversion::InputValue::set_from_arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 56 · function

```
void absl::str_format_internal::UnboundConversion::InputValue::set_from_arg(int value)
```

AST · строки 56–59

```
57 Вызывает assert(value > 0)
58 Записывает в value_ значение -value - 1
```

<a id="sym-2070239"></a>

## absl::str_format_internal::UnboundConversion::InputValue::is_from_arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 60 · function

```
bool absl::str_format_internal::UnboundConversion::InputValue::is_from_arg() const
```

Результат определяет оператор < для левого операнда value_ и правого операнда -1.

AST · строки 60–60

```
60 Возвращает value_ < -1
```

<a id="sym-2070240"></a>

## absl::str_format_internal::UnboundConversion::InputValue::get_from_arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 61 · function

```
int absl::str_format_internal::UnboundConversion::InputValue::get_from_arg() const
```

AST · строки 61–64

```
62 Вызывает assert(is_from_arg())
63 Возвращает -value_ - 1
```

<a id="sym-2070241"></a>

## absl::str_format_internal::ConvTag::ConvTag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 86 · function

```
absl::str_format_internal::ConvTag::ConvTag(FormatConversionChar conversion_char)
```

AST · строки 86–87

```
87 Инициализирует — : tag_(static_cast<uint8_t>(conversion_char))
87 Пустое тело функции.
```

<a id="sym-2070242"></a>

## absl::str_format_internal::ConvTag::ConvTag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 88 · function

```
absl::str_format_internal::ConvTag::ConvTag(LengthMod length_mod)
```

AST · строки 88–89

```
89 Инициализирует — : tag_(0x80 | static_cast<uint8_t>(length_mod))
89 Пустое тело функции.
```

<a id="sym-2070243"></a>

## absl::str_format_internal::ConvTag::ConvTag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 90 · function

```
absl::str_format_internal::ConvTag::ConvTag(Flags flags)
```

AST · строки 90–91

```
91 Инициализирует — : tag_(0xc0 | static_cast<uint8_t>(flags))
91 Пустое тело функции.
```

<a id="sym-2070244"></a>

## absl::str_format_internal::ConvTag::ConvTag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 92 · function

```
absl::str_format_internal::ConvTag::ConvTag()
```

AST · строки 92–92

```
92 Инициализирует — : tag_(0xFF)
92 Пустое тело функции.
```

<a id="sym-2070245"></a>

## absl::str_format_internal::ConvTag::is_conv

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 94 · function

```
bool absl::str_format_internal::ConvTag::is_conv() const
```

AST · строки 94–94

```
94 Возвращает (tag_ & 0x80) == 0
```

<a id="sym-2070246"></a>

## absl::str_format_internal::ConvTag::is_length

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 95 · function

```
bool absl::str_format_internal::ConvTag::is_length() const
```

AST · строки 95–95

```
95 Возвращает (tag_ & 0xC0) == 0x80
```

<a id="sym-2070247"></a>

## absl::str_format_internal::ConvTag::is_flags

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 96 · function

```
bool absl::str_format_internal::ConvTag::is_flags() const
```

AST · строки 96–96

```
96 Возвращает (tag_ & 0xE0) == 0xC0
```

<a id="sym-2070248"></a>

## absl::str_format_internal::ConvTag::as_conv

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 98 · function

```
FormatConversionChar absl::str_format_internal::ConvTag::as_conv() const
```

AST · строки 98–103

```
99 Вызывает assert(is_conv())
100 Вызывает assert(!is_length())
101 Вызывает assert(!is_flags())
102 Возвращает static_cast<FormatConversionChar>(tag_)
```

<a id="sym-2070249"></a>

## absl::str_format_internal::ConvTag::as_length

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 104 · function

```
LengthMod absl::str_format_internal::ConvTag::as_length() const
```

AST · строки 104–109

```
105 Вызывает assert(!is_conv())
106 Вызывает assert(is_length())
107 Вызывает assert(!is_flags())
108 Возвращает static_cast<LengthMod>(tag_ & 0x3F)
```

<a id="sym-2070250"></a>

## absl::str_format_internal::ConvTag::as_flags

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 110 · function

```
Flags absl::str_format_internal::ConvTag::as_flags() const
```

AST · строки 110–115

```
111 Вызывает assert(!is_conv())
112 Вызывает assert(!is_length())
113 Вызывает assert(is_flags())
114 Возвращает static_cast<Flags>(tag_ & 0x1F)
```

<a id="sym-2070251"></a>

## absl::str_format_internal::GetTagForChar

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 169 · function

```
ConvTag absl::str_format_internal::GetTagForChar(char c)
```

AST · строки 169–171

```
170 Возвращает ConvTagHolder::value[static_cast<unsigned char>(c)]
```

<a id="sym-2070252"></a>

## absl::str_format_internal::CheckFastPathSetting

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 173 · function

```
bool absl::str_format_internal::CheckFastPathSetting(const UnboundConversion & conv)
```

AST · строки 173–194

```
174 Объявляет — bool width_precision_needed = conv.width.value() >= 0 || conv.precision.value() >= 0;
176 Если (width_precision_needed && conv.flags == Flags::kBasic)
177   Ветка препроцессора — #if defined(__clang__)
180     Вызывает fprintf(stderr, "basic=%d left=%d show_pos=%d sign_col=%d alt=%d zero=%d " "width=%d precision=%d\n", conv.flags == Flags::kBasic ? 1 : 0, FlagsContains(conv.flags, Flags::kLeft) ? 1 : 0, FlagsContains(conv.flags, Flags::kShowPos) ? 1 : 0, FlagsContains(conv.flags, Flags::kSignCol) ? 1 : 0, FlagsContains(conv.flags, Flags::kAlt) ? 1 : 0, FlagsContains(conv.flags, Flags::kZero) ? 1 : 0, conv.width.value(), conv.precision.value())
191   Возвращает false
193 Возвращает true
```

<a id="sym-2070253"></a>

## absl::str_format_internal::ParseDigits

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 196 · function

```
int absl::str_format_internal::ParseDigits(char & c,const char * & pos,const char * const end)
```

AST · строки 196–211

```
197 Объявляет — int digits = c - '0';
201 Объявляет — int num_digits = std::numeric_limits<int>::digits10;
202 Цикл — for (;;)
203   Если (ABSL_PREDICT_FALSE(pos == end))
203     Выходит из ближайшего цикла или switch — break;
204   Записывает в c значение *pos++
205   Если ('0' > c || c > '9')
205     Выходит из ближайшего цикла или switch — break;
206   Операция — --num_digits
207   Если (ABSL_PREDICT_FALSE(!num_digits))
207     Выходит из ближайшего цикла или switch — break;
208   Записывает в digits значение 10 * digits + c - '0'
210 Возвращает digits
```

<a id="sym-2070254"></a>

## absl::str_format_internal::ConsumeConversion

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 214 · function

```
const char * absl::str_format_internal::ConsumeConversion(const char * pos,const char * const end,UnboundConversion * conv,int * next_arg)
```

AST · строки 214–339

```
217 Объявляет — const char* const original_pos = pos;
218 Объявляет — char c = 0;
221 Операция — #define ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR() \ do { \ if (ABSL_PREDICT_FALSE(pos == end)) return nullptr; \ c = *pos++; \ } while (0)
227 Если (is_positional)
228   Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
229   Если (ABSL_PREDICT_FALSE(c < '1' || c > '9'))
229     Возвращает nullptr
230   Записывает в conv->arg_position значение ParseDigits(c, pos, end)
231   Вызывает assert(conv->arg_position > 0)
232   Если (ABSL_PREDICT_FALSE(c != '$'))
232     Возвращает nullptr
235 Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
238 Вызывает assert(conv->flags == Flags::kBasic)
243 Если (c < 'A')
244   Цикл с условием — while (c <= '0')
245     Объявляет — auto tag = GetTagForChar(c);
246     Если (tag.is_flags())
247       Записывает в conv->flags значение conv->flags | tag.as_flags()
248       Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
249     Иначе
250       Выходит из ближайшего цикла или switch — break;
254   Если (c <= '9')
255     Если (c >= '0')
256       Объявляет — int maybe_width = ParseDigits(c, pos, end);
257       Если (!is_positional && c == '$')
258         Если (ABSL_PREDICT_FALSE(*next_arg != 0))
258           Возвращает nullptr
260         Записывает в *next_arg значение -1
261         Возвращает ConsumeConversion<true>(original_pos, end, conv, next_arg)
263       Записывает в conv->flags значение conv->flags | Flags::kNonBasic
264       Вызывает conv->width.set_value(maybe_width)
265     Иначе
265       Если (c == '*')
266         Записывает в conv->flags значение conv->flags | Flags::kNonBasic
267         Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
268         Если (is_positional)
269           Если (ABSL_PREDICT_FALSE(c < '1' || c > '9'))
269             Возвращает nullptr
270           Вызывает conv->width.set_from_arg(ParseDigits(c, pos, end))
271           Если (ABSL_PREDICT_FALSE(c != '$'))
271             Возвращает nullptr
272           Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
273         Иначе
274           Вызывает conv->width.set_from_arg(++*next_arg)
279   Если (c == '.')
280     Записывает в conv->flags значение conv->flags | Flags::kNonBasic
281     Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
282     Если ('0' <= c && c <= '9')
283       Вызывает conv->precision.set_value(ParseDigits(c, pos, end))
284     Иначе
284       Если (c == '*')
285         Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
286         Если (is_positional)
287           Если (ABSL_PREDICT_FALSE(c < '1' || c > '9'))
287             Возвращает nullptr
288           Вызывает conv->precision.set_from_arg(ParseDigits(c, pos, end))
289           Если (c != '$')
289             Возвращает nullptr
290           Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
291         Иначе
292           Вызывает conv->precision.set_from_arg(++*next_arg)
294       Иначе
295         Вызывает conv->precision.set_value(0)
300 Объявляет — auto tag = GetTagForChar(c);
302 Если (ABSL_PREDICT_FALSE(c == 'v' && conv->flags != Flags::kBasic))
303   Возвращает nullptr
306 Если (ABSL_PREDICT_FALSE(!tag.is_conv()))
307   Если (ABSL_PREDICT_FALSE(!tag.is_length()))
307     Возвращает nullptr
310   Объявляет — LengthMod length_mod = tag.as_length();
311   Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
312   Если (c == 'h' && length_mod == LengthMod::h)
313     Записывает в conv->length_mod значение LengthMod::hh
314     Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
315   Иначе
315     Если (c == 'l' && length_mod == LengthMod::l)
316       Записывает в conv->length_mod значение LengthMod::ll
317       Вызывает ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR()
318     Иначе
319       Записывает в conv->length_mod значение length_mod
321   Записывает в tag значение GetTagForChar(c)
323   Если (ABSL_PREDICT_FALSE(c == 'v'))
323     Возвращает nullptr
324   Если (ABSL_PREDICT_FALSE(!tag.is_conv()))
324     Возвращает nullptr
327   Если (conv->length_mod == LengthMod::l && c == 'c')
328     Записывает в conv->flags значение conv->flags | Flags::kNonBasic
331 Операция — #undef ABSL_FORMAT_PARSER_INTERNAL_GET_CHAR
333 Вызывает assert(CheckFastPathSetting(*conv))
334 Операция — (void)(&CheckFastPathSetting)
336 Записывает в conv->conv значение tag.as_conv()
337 Если (!is_positional)
337   Записывает в conv->arg_position значение ++*next_arg
338 Возвращает pos
```

<a id="sym-2070255"></a>

## absl::str_format_internal::ConsumeUnboundConversion

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/constexpr_parser.h, строка 346 · function

```
const char * absl::str_format_internal::ConsumeUnboundConversion(const char * p,const char * end,UnboundConversion * conv,int * next_arg)
```

AST · строки 346–351

```
349 Если (*next_arg < 0)
349   Возвращает ConsumeConversion<true>(p, end, conv, next_arg)
350 Возвращает ConsumeConversion<false>(p, end, conv, next_arg)
```

<a id="sym-2070256"></a>

## absl::str_format_internal::FormatRawSinkImpl::FormatRawSinkImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 45 · function

```
absl::str_format_internal::FormatRawSinkImpl::FormatRawSinkImpl(T * raw)
```

AST · строки 45–46

```
46 Инициализирует — : sink_(raw), write_(&FormatRawSinkImpl::Flush<T>)
46 Пустое тело функции.
```

<a id="sym-2070257"></a>

## absl::str_format_internal::FormatRawSinkImpl::Write

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 48 · function

```
void absl::str_format_internal::FormatRawSinkImpl::Write(string_view s)
```

Передаёт управление write_ с аргументами sink_, s. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает write_(sink_, s)
```

<a id="sym-2070258"></a>

## absl::str_format_internal::FormatRawSinkImpl::Extract

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 51 · function

```
FormatRawSinkImpl absl::str_format_internal::FormatRawSinkImpl::Extract(T s)
```

AST · строки 51–53

```
52 Возвращает s.sink_
```

<a id="sym-2070259"></a>

## absl::str_format_internal::FormatRawSinkImpl::Flush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 57 · function

```
void absl::str_format_internal::FormatRawSinkImpl::Flush(void * r,string_view s)
```

AST · строки 57–59

```
58 Вызывает str_format_internal::InvokeFlush(static_cast<T*>(r), s)
```

<a id="sym-2070260"></a>

## absl::str_format_internal::FormatSinkImpl::FormatSinkImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 68 · function

```
absl::str_format_internal::FormatSinkImpl::FormatSinkImpl(FormatRawSinkImpl raw)
```

AST · строки 68–68

```
68 Инициализирует — : raw_(raw)
68 Пустое тело функции.
```

<a id="sym-2070261"></a>

## absl::str_format_internal::FormatSinkImpl::~FormatSinkImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 70 · function

```
absl::str_format_internal::FormatSinkImpl::~FormatSinkImpl()
```

Передаёт управление Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает Flush()
```

<a id="sym-2070262"></a>

## absl::str_format_internal::FormatSinkImpl::Flush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 72 · function

```
void absl::str_format_internal::FormatSinkImpl::Flush()
```

AST · строки 72–75

```
73 Вызывает raw_.Write(string_view(buf_, static_cast<size_t>(pos_ - buf_)))
74 Записывает в pos_ значение buf_
```

<a id="sym-2070263"></a>

## absl::str_format_internal::FormatSinkImpl::Append

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 77 · function

```
void absl::str_format_internal::FormatSinkImpl::Append(size_t n,char c)
```

AST · строки 77–92

```
78 Если (n == 0)
78   Завершает вызов без значения
79 Обновляет size_ операцией += с n
80 Объявляет — auto raw_append = [&](size_t count) { memset(pos_, c, count); pos_ += count; };
84 Цикл с условием — while (n > Avail())
85   Обновляет n операцией -= с Avail()
86   Если (Avail() > 0)
87     Вызывает raw_append(Avail())
89   Вызывает Flush()
91 Вызывает raw_append(n)
```

<a id="sym-2070264"></a>

## absl::str_format_internal::FormatSinkImpl::Append::__anon696c49ca0102

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 80 · function

```
absl::str_format_internal::FormatSinkImpl::Append::__anon696c49ca0102(size_t count)
```

Лямбда AST · строки 80–83

```
80 Захват лямбды — [&]
81 Вызывает memset(pos_, c, count)
82 Обновляет pos_ операцией += с count
```

<a id="sym-2070265"></a>

## absl::str_format_internal::FormatSinkImpl::Append

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 94 · function

```
void absl::str_format_internal::FormatSinkImpl::Append(string_view v)
```

AST · строки 94–105

```
95 Объявляет — size_t n = v.size();
96 Если (n == 0)
96   Завершает вызов без значения
97 Обновляет size_ операцией += с n
98 Если (n >= Avail())
99   Вызывает Flush()
100   Вызывает raw_.Write(v)
101   Завершает вызов без значения
103 Вызывает memcpy(pos_, v.data(), n)
104 Обновляет pos_ операцией += с n
```

<a id="sym-2070266"></a>

## absl::str_format_internal::FormatSinkImpl::size

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 107 · function

```
size_t absl::str_format_internal::FormatSinkImpl::size() const
```

AST · строки 107–107

```
107 Возвращает size_
```

<a id="sym-2070267"></a>

## absl::str_format_internal::FormatSinkImpl::PutPaddedString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 110 · prototype

```
bool absl::str_format_internal::FormatSinkImpl::PutPaddedString(string_view v,int width,int precision,bool left)
```

Комментарий исходника

```
Put 'v' to 'sink' with specified width, precision, and left flag.
```

<a id="sym-2070268"></a>

## absl::str_format_internal::FormatSinkImpl::Wrap

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 113 · function

```
T absl::str_format_internal::FormatSinkImpl::Wrap()
```

Возвращает результат T с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает T(this)
```

<a id="sym-2070269"></a>

## absl::str_format_internal::FormatSinkImpl::Extract

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 118 · function

```
FormatSinkImpl * absl::str_format_internal::FormatSinkImpl::Extract(T * s)
```

AST · строки 118–120

```
119 Возвращает s->sink_
```

<a id="sym-2070270"></a>

## absl::str_format_internal::FormatSinkImpl::Avail

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 123 · function

```
size_t absl::str_format_internal::FormatSinkImpl::Avail() const
```

AST · строки 123–125

```
124 Возвращает static_cast<size_t>(buf_ + sizeof(buf_) - pos_)
```

<a id="sym-2070271"></a>

## absl::str_format_internal::operator |

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 146 · function

```
Flags absl::str_format_internal::operator |(Flags a,Flags b)
```

AST · строки 146–148

```
147 Возвращает static_cast<Flags>(static_cast<uint8_t>(a) | static_cast<uint8_t>(b))
```

<a id="sym-2070272"></a>

## absl::str_format_internal::FlagsContains

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 150 · function

```
bool absl::str_format_internal::FlagsContains(Flags haystack,Flags needle)
```

AST · строки 150–153

```
151 Возвращает (static_cast<uint8_t>(haystack) & static_cast<uint8_t>(needle)) == static_cast<uint8_t>(needle)
```

<a id="sym-2070273"></a>

## absl::str_format_internal::FlagsToString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 155 · prototype

```
std::string absl::str_format_internal::FlagsToString(Flags v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070274"></a>

## absl::str_format_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 157 · function

```
std::ostream & absl::str_format_internal::operator <<(std::ostream & os,Flags v)
```

Границы Ctags · строки 157–159

```
158 Возвращает os << FlagsToString(v)
```

<a id="sym-2070275"></a>

## absl::str_format_internal::FormatConversionCharInternal::FormatConversionCharInternal

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 186 · prototype

```
absl::str_format_internal::FormatConversionCharInternal::FormatConversionCharInternal()
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070276"></a>

## absl::str_format_internal::FormatConversionCharFromChar

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 209 · function

```
FormatConversionChar absl::str_format_internal::FormatConversionCharFromChar(char c)
```

AST с фрагментами · строки 209–218

```
210 Выбор ветви — switch (c)
211   Операция — #define ABSL_INTERNAL_X_VAL(id) \ case #id[0]: \ return FormatConversionCharInternal::id;
214   Фрагмент с неоднозначным синтаксисом — ABSL_INTERNAL_CONVERSION_CHARS_EXPAND_(ABSL_INTERNAL_X_VAL, )
215   Операция — #undef ABSL_INTERNAL_X_VAL
217 Возвращает FormatConversionCharInternal::kNone
```

<a id="sym-2070277"></a>

## absl::str_format_internal::FormatConversionCharIsUpper

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 220 · function

```
bool absl::str_format_internal::FormatConversionCharIsUpper(FormatConversionChar c)
```

AST · строки 220–230

```
221 Если (c == FormatConversionCharInternal::X || c == FormatConversionCharInternal::F || c == FormatConversionCharInternal::E || c == FormatConversionCharInternal::G || c == FormatConversionCharInternal::A)
226   Возвращает true
227 Иначе
228   Возвращает false
```

<a id="sym-2070278"></a>

## absl::str_format_internal::FormatConversionCharIsFloat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 232 · function

```
bool absl::str_format_internal::FormatConversionCharIsFloat(FormatConversionChar c)
```

AST · строки 232–245

```
233 Если (c == FormatConversionCharInternal::a || c == FormatConversionCharInternal::e || c == FormatConversionCharInternal::f || c == FormatConversionCharInternal::g || c == FormatConversionCharInternal::A || c == FormatConversionCharInternal::E || c == FormatConversionCharInternal::F || c == FormatConversionCharInternal::G)
241   Возвращает true
242 Иначе
243   Возвращает false
```

<a id="sym-2070279"></a>

## absl::str_format_internal::FormatConversionCharToChar

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 247 · function

```
char absl::str_format_internal::FormatConversionCharToChar(FormatConversionChar c)
```

AST с фрагментами · строки 247–263

```
248 Если (c == FormatConversionCharInternal::kNone)
249   Возвращает '\0'
251   Операция — #define ABSL_INTERNAL_X_VAL(e) \ } else if (c == FormatConversionCharInternal::e) { \ return #e[0];
254   Операция — #define ABSL_INTERNAL_X_SEP
255   Вызывает ABSL_INTERNAL_CONVERSION_CHARS_EXPAND_(ABSL_INTERNAL_X_VAL, ABSL_INTERNAL_X_SEP)
257 Иначе
258   Возвращает '\0'
261 Операция — #undef ABSL_INTERNAL_X_VAL
262 Операция — #undef ABSL_INTERNAL_X_SEP
```

<a id="sym-2070280"></a>

## absl::str_format_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 266 · function

```
std::ostream & absl::str_format_internal::operator <<(std::ostream & os,FormatConversionChar v)
```

Границы Ctags · строки 266–270

```
267 Объявляет — char c = FormatConversionCharToChar(v);
268 Если (!c)
268   Записывает в c значение '?'
269 Возвращает os << c
```

<a id="sym-2070281"></a>

## absl::str_format_internal::FormatConversionSpecImpl::is_basic

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 277 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::is_basic() const
```

Результат определяет оператор == для левого операнда flags_ и правого операнда Flags::kBasic.

AST · строки 277–277

```
277 Возвращает flags_ == Flags::kBasic
```

<a id="sym-2070282"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_left_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 278 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_left_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kLeft. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает FlagsContains(flags_, Flags::kLeft)
```

<a id="sym-2070283"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_show_pos_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 279 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_show_pos_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kShowPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает FlagsContains(flags_, Flags::kShowPos)
```

<a id="sym-2070284"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_sign_col_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 282 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_sign_col_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kSignCol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–284

```
283 Возвращает FlagsContains(flags_, Flags::kSignCol)
```

<a id="sym-2070285"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_alt_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 285 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_alt_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kAlt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает FlagsContains(flags_, Flags::kAlt)
```

<a id="sym-2070286"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_zero_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 286 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_zero_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает FlagsContains(flags_, Flags::kZero)
```

<a id="sym-2070287"></a>

## absl::str_format_internal::FormatConversionSpecImpl::length_mod

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 288 · function

```
LengthMod absl::str_format_internal::FormatConversionSpecImpl::length_mod() const
```

AST · строки 288–288

```
288 Возвращает length_mod_
```

<a id="sym-2070288"></a>

## absl::str_format_internal::FormatConversionSpecImpl::conversion_char

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 290 · function

```
FormatConversionChar absl::str_format_internal::FormatConversionSpecImpl::conversion_char() const
```

AST · строки 290–295

```
293 Операция — static_assert(offsetof(FormatConversionSpecImpl, conv_) == 0, "");
294 Возвращает conv_
```

<a id="sym-2070289"></a>

## absl::str_format_internal::FormatConversionSpecImpl::set_conversion_char

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 297 · function

```
void absl::str_format_internal::FormatConversionSpecImpl::set_conversion_char(FormatConversionChar c)
```

Выполняет присваивание conv_ из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 297–297

```
297 Записывает в conv_ значение c
```

<a id="sym-2070290"></a>

## absl::str_format_internal::FormatConversionSpecImpl::width

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 301 · function

```
int absl::str_format_internal::FormatConversionSpecImpl::width() const
```

AST · строки 301–301

```
301 Возвращает width_
```

<a id="sym-2070291"></a>

## absl::str_format_internal::FormatConversionSpecImpl::precision

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 304 · function

```
int absl::str_format_internal::FormatConversionSpecImpl::precision() const
```

AST · строки 304–304

```
304 Возвращает precision_
```

<a id="sym-2070292"></a>

## absl::str_format_internal::FormatConversionSpecImpl::Wrap

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 307 · function

```
T absl::str_format_internal::FormatConversionSpecImpl::Wrap()
```

Возвращает результат T с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–309

```
308 Возвращает T(*this)
```

<a id="sym-2070293"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetFlags

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 321 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetFlags(Flags f,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->flags_ из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–323

```
322 Записывает в conv->flags_ значение f
```

<a id="sym-2070294"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetLengthMod

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 324 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetLengthMod(LengthMod l,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->length_mod_ из l. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–326

```
325 Записывает в conv->length_mod_ значение l
```

<a id="sym-2070295"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetConversionChar

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 327 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetConversionChar(FormatConversionChar c,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->conv_ из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–330

```
329 Записывает в conv->conv_ значение c
```

<a id="sym-2070296"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetWidth

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 331 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetWidth(int w,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->width_ из w. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–333

```
332 Записывает в conv->width_ значение w
```

<a id="sym-2070297"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetPrecision

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 334 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetPrecision(int p,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->precision_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–336

```
335 Записывает в conv->precision_ значение p
```

<a id="sym-2070298"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::FlagsToString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 337 · function

```
std::string absl::str_format_internal::FormatConversionSpecImplFriend::FlagsToString(const FormatConversionSpecImpl & spec)
```

Возвращает результат str_format_internal::FlagsToString с аргументами spec.flags_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает str_format_internal::FlagsToString(spec.flags_)
```

<a id="sym-2070299"></a>

## absl::str_format_internal::FormatConversionCharSetUnion

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 347 · function

```
FormatConversionCharSet absl::str_format_internal::FormatConversionCharSetUnion(FormatConversionCharSet a)
```

AST · строки 347–350

```
349 Возвращает a
```

<a id="sym-2070300"></a>

## absl::str_format_internal::FormatConversionCharSetUnion

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 353 · function

```
FormatConversionCharSet absl::str_format_internal::FormatConversionCharSetUnion(FormatConversionCharSet a,CharSet...rest)
```

AST · строки 353–358

```
355 Возвращает static_cast<FormatConversionCharSet>( static_cast<uint64_t>(a) | static_cast<uint64_t>(FormatConversionCharSetUnion(rest...)))
```

<a id="sym-2070301"></a>

## absl::str_format_internal::FormatConversionCharToConvInt

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 360 · function

```
uint64_t absl::str_format_internal::FormatConversionCharToConvInt(FormatConversionChar c)
```

AST · строки 360–362

```
361 Возвращает uint64_t{1} << (1 + static_cast<uint8_t>(c))
```

<a id="sym-2070302"></a>

## absl::str_format_internal::FormatConversionCharToConvInt

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 364 · function

```
uint64_t absl::str_format_internal::FormatConversionCharToConvInt(char conv)
```

AST с фрагментами · строки 364–375

```
365 Фрагмент с неоднозначным синтаксисом — return
366 Операция — #define ABSL_INTERNAL_CHAR_SET_CASE(c) \ conv == #c[0] \ ? FormatConversionCharToConvInt(FormatConversionCharInternal::c) \ :
370 Вызывает ABSL_INTERNAL_CONVERSION_CHARS_EXPAND_(ABSL_INTERNAL_CHAR_SET_CASE, ) #undef ABSL_INTERNAL_CHAR_SET_CASE conv == '*' ? 1 : 0
```

<a id="sym-2070303"></a>

## absl::str_format_internal::FormatConversionCharToConvValue

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 377 · function

```
FormatConversionCharSet absl::str_format_internal::FormatConversionCharToConvValue(char conv)
```

AST · строки 377–380

```
378 Возвращает static_cast<FormatConversionCharSet>( FormatConversionCharToConvInt(conv))
```

<a id="sym-2070304"></a>

## absl::str_format_internal::operator |

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 407 · function

```
FormatConversionCharSet absl::str_format_internal::operator |(FormatConversionCharSet a,FormatConversionCharSet b)
```

Возвращает результат FormatConversionCharSetUnion с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает FormatConversionCharSetUnion(a, b)
```

<a id="sym-2070305"></a>

## absl::str_format_internal::ToFormatConversionCharSet

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 414 · function

```
FormatConversionCharSet absl::str_format_internal::ToFormatConversionCharSet(char c)
```

AST · строки 414–417

```
415 Возвращает static_cast<FormatConversionCharSet>( FormatConversionCharToConvValue(c))
```

<a id="sym-2070306"></a>

## absl::str_format_internal::ToFormatConversionCharSet

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 420 · function

```
FormatConversionCharSet absl::str_format_internal::ToFormatConversionCharSet(FormatConversionCharSet c)
```

AST · строки 420–423

```
422 Возвращает c
```

<a id="sym-2070307"></a>

## absl::str_format_internal::ToFormatConversionCharSet

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 426 · prototype

```
void absl::str_format_internal::ToFormatConversionCharSet(T)
```

Явное объявление · строки 426–426

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070308"></a>

## absl::str_format_internal::Contains

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 429 · function

```
bool absl::str_format_internal::Contains(FormatConversionCharSet set,char c)
```

AST · строки 429–432

```
430 Возвращает (static_cast<uint64_t>(set) & static_cast<uint64_t>(FormatConversionCharToConvValue(c))) != 0
```

<a id="sym-2070309"></a>

## absl::str_format_internal::Contains

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 435 · function

```
bool absl::str_format_internal::Contains(FormatConversionCharSet set,FormatConversionCharSet c)
```

AST · строки 435–439

```
437 Возвращает (static_cast<uint64_t>(set) & static_cast<uint64_t>(c)) == static_cast<uint64_t>(c)
```

<a id="sym-2070310"></a>

## absl::str_format_internal::Contains

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 442 · function

```
bool absl::str_format_internal::Contains(FormatConversionCharSet set,FormatConversionChar c)
```

AST · строки 442–444

```
443 Возвращает (static_cast<uint64_t>(set) & FormatConversionCharToConvInt(c)) != 0
```

<a id="sym-2070311"></a>

## absl::str_format_internal::Excess

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/extension.h, строка 447 · function

```
size_t absl::str_format_internal::Excess(size_t used,size_t capacity)
```

AST · строки 447–449

```
448 Возвращает used < capacity ? capacity - used : 0
```

<a id="sym-2070312"></a>

## absl::str_format_internal::ConvertFloatImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/float_conversion.h, строка 24 · prototype

```
bool absl::str_format_internal::ConvertFloatImpl(float v,const FormatConversionSpecImpl & conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070313"></a>

## absl::str_format_internal::ConvertFloatImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/float_conversion.h, строка 27 · prototype

```
bool absl::str_format_internal::ConvertFloatImpl(double v,const FormatConversionSpecImpl & conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070314"></a>

## absl::str_format_internal::ConvertFloatImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/float_conversion.h, строка 30 · prototype

```
bool absl::str_format_internal::ConvertFloatImpl(long double v,const FormatConversionSpecImpl & conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070315"></a>

## absl::str_format_internal::BufferRawSink::BufferRawSink

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 41 · function

```
absl::str_format_internal::BufferRawSink::BufferRawSink(char * buffer,size_t size)
```

AST · строки 41–41

```
41 Инициализирует — : buffer_(buffer), size_(size)
41 Пустое тело функции.
```

<a id="sym-2070316"></a>

## absl::str_format_internal::BufferRawSink::total_written

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 43 · function

```
size_t absl::str_format_internal::BufferRawSink::total_written() const
```

AST · строки 43–43

```
43 Возвращает total_written_
```

<a id="sym-2070317"></a>

## absl::str_format_internal::BufferRawSink::Write

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 44 · prototype

```
void absl::str_format_internal::BufferRawSink::Write(string_view v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070318"></a>

## absl::str_format_internal::FILERawSink::FILERawSink

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 57 · function

```
absl::str_format_internal::FILERawSink::FILERawSink(std::FILE * output)
```

AST · строки 57–57

```
57 Инициализирует — : output_(output)
57 Пустое тело функции.
```

<a id="sym-2070319"></a>

## absl::str_format_internal::FILERawSink::Write

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 59 · prototype

```
void absl::str_format_internal::FILERawSink::Write(string_view v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070320"></a>

## absl::str_format_internal::FILERawSink::count

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 61 · function

```
size_t absl::str_format_internal::FILERawSink::count() const
```

AST · строки 61–61

```
61 Возвращает count_
```

<a id="sym-2070321"></a>

## absl::str_format_internal::FILERawSink::error

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 62 · function

```
int absl::str_format_internal::FILERawSink::error() const
```

AST · строки 62–62

```
62 Возвращает error_
```

<a id="sym-2070322"></a>

## absl::str_format_internal::AbslFormatFlush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 71 · function

```
void absl::str_format_internal::AbslFormatFlush(std::string * out,string_view s)
```

AST · строки 71–73

```
72 Вызывает out->append(s.data(), s.size())
```

<a id="sym-2070323"></a>

## absl::str_format_internal::AbslFormatFlush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 74 · function

```
void absl::str_format_internal::AbslFormatFlush(std::ostream * out,string_view s)
```

AST · строки 74–76

```
75 Вызывает out->write(s.data(), static_cast<std::streamsize>(s.size()))
```

<a id="sym-2070324"></a>

## absl::str_format_internal::AbslFormatFlush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 78 · function

```
void absl::str_format_internal::AbslFormatFlush(FILERawSink * sink,string_view v)
```

Передаёт управление sink->Write с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 78–80

```
79 Вызывает sink->Write(v)
```

<a id="sym-2070325"></a>

## absl::str_format_internal::AbslFormatFlush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 82 · function

```
void absl::str_format_internal::AbslFormatFlush(BufferRawSink * sink,string_view v)
```

Передаёт управление sink->Write с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 82–84

```
83 Вызывает sink->Write(v)
```

<a id="sym-2070326"></a>

## absl::str_format_internal::InvokeFlush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/output.h, строка 89 · function

```
decltype(AbslFormatFlush (out,s)) absl::str_format_internal::InvokeFlush(T * out,string_view s)
```

Передаёт управление AbslFormatFlush с аргументами out, s. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает AbslFormatFlush(out, s)
```

<a id="sym-2070327"></a>

## absl::str_format_internal::LengthModToString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 40 · prototype

```
std::string absl::str_format_internal::LengthModToString(LengthMod v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070328"></a>

## absl::str_format_internal::ConsumeUnboundConversionNoInline

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 42 · prototype

```
const char * absl::str_format_internal::ConsumeUnboundConversionNoInline(const char * p,const char * end,UnboundConversion * conv,int * next_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070329"></a>

## absl::str_format_internal::ParseFormatString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 57 · function

```
bool absl::str_format_internal::ParseFormatString(string_view src,Consumer consumer)
```

AST · строки 57–112

```
58 Объявляет — int next_arg = 0;
59 Объявляет — const char* p = src.data();
60 Объявляет — const char* const end = p + src.size();
61 Цикл с условием — while (p != end)
62   Объявляет — const char* percent = static_cast<const char*>(memchr(p, '%', static_cast<size_t>(end - p)));
64   Если (!percent)
66     Возвращает consumer.Append(string_view(p, static_cast<size_t>(end - p)))
69   Если (ABSL_PREDICT_FALSE(!consumer.Append( string_view(p, static_cast<size_t>(percent - p)))))
71     Возвращает false
73   Если (ABSL_PREDICT_FALSE(percent + 1 >= end))
73     Возвращает false
75   Объявляет — auto tag = GetTagForChar(percent[1]);
76   Если (tag.is_conv())
77     Если (ABSL_PREDICT_FALSE(next_arg < 0))
82       Возвращает false
84     Записывает в p значение percent + 2
89     Объявляет — UnboundConversion conv;
90     Записывает в conv.conv значение tag.as_conv()
91     Записывает в conv.arg_position значение ++next_arg
92     Если (ABSL_PREDICT_FALSE( !consumer.ConvertOne(conv, string_view(percent + 1, 1))))
94       Возвращает false
96   Иначе
96     Если (percent[1] != '%')
97       Объявляет — UnboundConversion conv;
98       Записывает в p значение ConsumeUnboundConversionNoInline(percent + 1, end, &conv, &next_arg)
99       Если (ABSL_PREDICT_FALSE(p == nullptr))
99         Возвращает false
100       Если (ABSL_PREDICT_FALSE(!consumer.ConvertOne( conv, string_view(percent + 1, static_cast<size_t>(p - (percent + 1))))))
103         Возвращает false
105     Иначе
106       Если (ABSL_PREDICT_FALSE(!consumer.Append("%")))
106         Возвращает false
107       Записывает в p значение percent + 2
108       Переходит к следующей итерации — continue;
111 Возвращает true
```

<a id="sym-2070330"></a>

## absl::str_format_internal::EnsureConstexpr

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 116 · function

```
bool absl::str_format_internal::EnsureConstexpr(string_view s)
```

AST · строки 116–118

```
117 Возвращает s.empty() || s[0] == s[0]
```

<a id="sym-2070331"></a>

## absl::str_format_internal::ParsedFormatBase::ParsedFormatBase

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 122 · prototype

```
absl::str_format_internal::ParsedFormatBase::ParsedFormatBase(string_view format,bool allow_ignored,std::initializer_list<FormatConversionCharSet> convs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070332"></a>

## absl::str_format_internal::ParsedFormatBase::ParsedFormatBase

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 126 · function

```
absl::str_format_internal::ParsedFormatBase::ParsedFormatBase(const ParsedFormatBase & other)
```

AST · строки 126–126

```
126 Записывает в *this значение other
```

<a id="sym-2070333"></a>

## absl::str_format_internal::ParsedFormatBase::ParsedFormatBase

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 128 · function

```
absl::str_format_internal::ParsedFormatBase::ParsedFormatBase(ParsedFormatBase && other)
```

AST · строки 128–128

```
128 Записывает в *this значение std::move(other)
```

<a id="sym-2070334"></a>

## absl::str_format_internal::ParsedFormatBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 130 · function

```
ParsedFormatBase & absl::str_format_internal::ParsedFormatBase::operator =(const ParsedFormatBase & other)
```

Границы Ctags · строки 130–138

```
131 Если (this == &other)
131   Возвращает *this
132 Записывает в has_error_ значение other.has_error_
133 Записывает в items_ значение other.items_
134 Объявляет — size_t text_size = items_.empty() ? 0 : items_.back().text_end;
135 Вызывает data_.reset(new char[text_size])
136 Вызывает memcpy(data_.get(), other.data_.get(), text_size)
137 Возвращает *this
```

<a id="sym-2070335"></a>

## absl::str_format_internal::ParsedFormatBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 140 · function

```
ParsedFormatBase & absl::str_format_internal::ParsedFormatBase::operator =(ParsedFormatBase && other)
```

Границы Ctags · строки 140–148

```
141 Если (this == &other)
141   Возвращает *this
142 Записывает в has_error_ значение other.has_error_
143 Записывает в data_ значение std::move(other.data_)
144 Записывает в items_ значение std::move(other.items_)
146 Вызывает other.items_.clear()
147 Возвращает *this
```

<a id="sym-2070336"></a>

## absl::str_format_internal::ParsedFormatBase::ProcessFormat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 151 · function

```
bool absl::str_format_internal::ParsedFormatBase::ProcessFormat(Consumer consumer) const
```

AST · строки 151–165

```
152 Объявляет — const char* const base = data_.get();
153 Объявляет — string_view text(base, 0);
154 Перебор — for (const auto& item : items_)
155   Объявляет — const char* const end = text.data() + text.size();
156   Записывает в text значение string_view(end, static_cast<size_t>((base + item.text_end) - end))
158   Если (item.is_conversion)
159     Если (!consumer.ConvertOne(item.conv, text))
159       Возвращает false
160   Иначе
161     Если (!consumer.Append(text))
161       Возвращает false
164 Возвращает !has_error_
```

<a id="sym-2070337"></a>

## absl::str_format_internal::ParsedFormatBase::has_error

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 167 · function

```
bool absl::str_format_internal::ParsedFormatBase::has_error() const
```

AST · строки 167–167

```
167 Возвращает has_error_
```

<a id="sym-2070338"></a>

## absl::str_format_internal::ParsedFormatBase::MatchesConversions

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 172 · prototype

```
bool absl::str_format_internal::ParsedFormatBase::MatchesConversions(bool allow_ignored,std::initializer_list<FormatConversionCharSet> convs) const
```

Комментарий исходника

```
Returns whether the conversions match and if !allow_ignored it verifies
that all conversions are used by the format.
```

<a id="sym-2070339"></a>

## absl::str_format_internal::ExtendedParsedFormat::ExtendedParsedFormat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 222 · function

```
absl::str_format_internal::ExtendedParsedFormat::ExtendedParsedFormat(string_view format)
```

AST · строки 222–231

```
230 Инициализирует — : ExtendedParsedFormat(format, false)
230 Пустое тело функции.
```

<a id="sym-2070340"></a>

## absl::str_format_internal::ExtendedParsedFormat::New

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 245 · function

```
std::unique_ptr<ExtendedParsedFormat> absl::str_format_internal::ExtendedParsedFormat::New(string_view format)
```

Возвращает результат New с аргументами format, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–247

```
246 Возвращает New(format, false)
```

<a id="sym-2070341"></a>

## absl::str_format_internal::ExtendedParsedFormat::NewAllowIgnored

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 248 · function

```
std::unique_ptr<ExtendedParsedFormat> absl::str_format_internal::ExtendedParsedFormat::NewAllowIgnored(string_view format)
```

Возвращает результат New с аргументами format, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает New(format, true)
```

<a id="sym-2070342"></a>

## absl::str_format_internal::ExtendedParsedFormat::New

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 254 · function

```
std::unique_ptr<ExtendedParsedFormat> absl::str_format_internal::ExtendedParsedFormat::New(string_view format,bool allow_ignored)
```

AST · строки 254–260

```
256 Объявляет — std::unique_ptr<ExtendedParsedFormat> conv( new ExtendedParsedFormat(format, allow_ignored));
258 Если (conv->has_error())
258   Возвращает nullptr
259 Возвращает conv
```

<a id="sym-2070343"></a>

## absl::str_format_internal::ExtendedParsedFormat::ExtendedParsedFormat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_format/parser.h, строка 262 · function

```
absl::str_format_internal::ExtendedParsedFormat::ExtendedParsedFormat(string_view s,bool allow_ignored)
```

AST · строки 262–263

```
263 Инициализирует — : ParsedFormatBase(s, allow_ignored, {C...})
263 Пустое тело функции.
```

<a id="sym-2070344"></a>

## absl::strings_internal::AlphaNumFormatterImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 69 · function

```
void absl::strings_internal::AlphaNumFormatterImpl::operator ()(std::string * out,const T & t) const
```

AST · строки 69–71

```
70 Вызывает StrAppend(out, AlphaNum(t))
```

<a id="sym-2070345"></a>

## absl::strings_internal::AlphaNumFormatterImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 73 · function

```
void absl::strings_internal::AlphaNumFormatterImpl::operator ()(std::string * out,const AlphaNum & t) const
```

Передаёт управление StrAppend с аргументами out, t. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает StrAppend(out, t)
```

<a id="sym-2070346"></a>

## absl::strings_internal::StreamFormatterImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 90 · function

```
void absl::strings_internal::StreamFormatterImpl::operator ()(std::string * out,const T & t)
```

AST · строки 90–100

```
93 Если (strm_)
94   Вызывает strm_->clear()
95   Вызывает strm_->str(out)
96 Иначе
97   Вызывает strm_.reset(new strings_internal::OStringStream(out))
99 Операция — *strm_ << t
```

<a id="sym-2070347"></a>

## absl::strings_internal::PairFormatterImpl::PairFormatterImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 111 · function

```
absl::strings_internal::PairFormatterImpl::PairFormatterImpl(F1 f1,absl::string_view sep,F2 f2)
```

AST · строки 111–112

```
112 Инициализирует — : f1_(std::move(f1)), sep_(sep), f2_(std::move(f2))
112 Пустое тело функции.
```

<a id="sym-2070348"></a>

## absl::strings_internal::PairFormatterImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 115 · function

```
void absl::strings_internal::PairFormatterImpl::operator ()(std::string * out,const T & p)
```

AST · строки 115–119

```
116 Вызывает f1_(out, p.first)
117 Вызывает out->append(sep_)
118 Вызывает f2_(out, p.second)
```

<a id="sym-2070349"></a>

## absl::strings_internal::PairFormatterImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 122 · function

```
void absl::strings_internal::PairFormatterImpl::operator ()(std::string * out,const T & p) const
```

AST · строки 122–126

```
123 Вызывает f1_(out, p.first)
124 Вызывает out->append(sep_)
125 Вызывает f2_(out, p.second)
```

<a id="sym-2070350"></a>

## absl::strings_internal::DereferenceFormatterImpl::DereferenceFormatterImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 140 · function

```
absl::strings_internal::DereferenceFormatterImpl::DereferenceFormatterImpl()
```

AST · строки 140–140

```
140 Инициализирует — : f_()
140 Пустое тело функции.
```

<a id="sym-2070351"></a>

## absl::strings_internal::DereferenceFormatterImpl::DereferenceFormatterImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 141 · function

```
absl::strings_internal::DereferenceFormatterImpl::DereferenceFormatterImpl(Formatter && f)
```

AST · строки 141–142

```
142 Инициализирует — : f_(std::forward<Formatter>(f))
142 Пустое тело функции.
```

<a id="sym-2070352"></a>

## absl::strings_internal::DereferenceFormatterImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 145 · function

```
void absl::strings_internal::DereferenceFormatterImpl::operator ()(std::string * out,const T & t)
```

Передаёт управление f_ с аргументами out, *t. Сам вызов записан как отдельная инструкция.

AST · строки 145–147

```
146 Вызывает f_(out, *t)
```

<a id="sym-2070353"></a>

## absl::strings_internal::DereferenceFormatterImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 150 · function

```
void absl::strings_internal::DereferenceFormatterImpl::operator ()(std::string * out,const T & t) const
```

Передаёт управление f_ с аргументами out, *t. Сам вызов записан как отдельная инструкция.

AST · строки 150–152

```
151 Вызывает f_(out, *t)
```

<a id="sym-2070354"></a>

## absl::strings_internal::JoinAlgorithm

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 203 · function

```
std::string absl::strings_internal::JoinAlgorithm(Iterator start,Iterator end,absl::string_view s,Formatter && f)
```

AST · строки 203–213

```
205 Объявляет — std::string result;
206 Объявляет — absl::string_view sep("");
207 Цикл — for (Iterator it = start; it != end; ++it)
208   Вызывает result.append(sep.data(), sep.size())
209   Вызывает f(&result, *it)
210   Записывает в sep значение s
212 Возвращает result
```

<a id="sym-2070355"></a>

## absl::strings_internal::JoinAlgorithm

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 234 · function

```
std::string absl::strings_internal::JoinAlgorithm(Iterator start,Iterator end,absl::string_view s,NoFormatter)
```

AST · строки 234–270

```
236 Объявляет — std::string result;
237 Если (start != end)
239   Объявляет — auto&& start_value = *start;
242   Объявляет — uint64_t result_size = start_value.size();
243   Цикл — for (Iterator it = start; ++it != end;)
244     Обновляет result_size операцией += с s.size()
245     Обновляет result_size операцией += с (*it).size()
248   Если (result_size > 0)
249     Объявляет — constexpr uint64_t kMaxSize = uint64_t{(std::numeric_limits<size_t>::max)()};
251     Вызывает ABSL_INTERNAL_CHECK(result_size <= kMaxSize, "size_t overflow")
252     Вызывает STLStringResizeUninitialized(&result, static_cast<size_t>(result_size))
255     Объявляет — char* result_buf = &*result.begin();
257     Вызывает memcpy(result_buf, start_value.data(), start_value.size())
258     Обновляет result_buf операцией += с start_value.size()
259     Цикл — for (Iterator it = start; ++it != end;)
260       Вызывает memcpy(result_buf, s.data(), s.size())
261       Обновляет result_buf операцией += с s.size()
262       Объявляет — auto&& value = *it;
263       Вызывает memcpy(result_buf, value.data(), value.size())
264       Обновляет result_buf операцией += с value.size()
269 Возвращает result
```

<a id="sym-2070356"></a>

## absl::strings_internal::JoinTupleLoop::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 280 · function

```
void absl::strings_internal::JoinTupleLoop::operator ()(std::string * out,const Tup & tup,absl::string_view sep,Formatter && fmt)
```

AST · строки 280–285

```
282 Если (I > 0)
282   Вызывает out->append(sep.data(), sep.size())
283 Вызывает fmt(out, std::get<I>(tup))
284 Вызывает JoinTupleLoop<I + 1, N>()(out, tup, sep, fmt)
```

<a id="sym-2070357"></a>

## absl::strings_internal::JoinTupleLoop::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 290 · function

```
void absl::strings_internal::JoinTupleLoop::operator ()(std::string *,const Tup &,absl::string_view,Formatter &&)
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-2070358"></a>

## absl::strings_internal::JoinAlgorithm

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 294 · function

```
std::string absl::strings_internal::JoinAlgorithm(const std::tuple<T...> & tup,absl::string_view sep,Formatter && fmt)
```

AST · строки 294–299

```
296 Объявляет — std::string result;
297 Вызывает JoinTupleLoop<0, sizeof...(T)>()(&result, tup, sep, fmt)
298 Возвращает result
```

<a id="sym-2070359"></a>

## absl::strings_internal::JoinRange

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 302 · function

```
std::string absl::strings_internal::JoinRange(Iterator first,Iterator last,absl::string_view separator)
```

AST · строки 302–308

```
305 Операция — typedef typename std::iterator_traits<Iterator>::value_type ValueType;
306 Операция — typedef typename DefaultFormatter<ValueType>::Type Formatter;
307 Возвращает JoinAlgorithm(first, last, separator, Formatter())
```

<a id="sym-2070360"></a>

## absl::strings_internal::JoinRange

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 311 · function

```
std::string absl::strings_internal::JoinRange(const Range & range,absl::string_view separator,Formatter && fmt)
```

AST · строки 311–316

```
313 Объявляет — using std::begin;
314 Объявляет — using std::end;
315 Возвращает JoinAlgorithm(begin(range), end(range), separator, fmt)
```

<a id="sym-2070361"></a>

## absl::strings_internal::JoinRange

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 319 · function

```
std::string absl::strings_internal::JoinRange(const Range & range,absl::string_view separator)
```

AST · строки 319–323

```
320 Объявляет — using std::begin;
321 Объявляет — using std::end;
322 Возвращает JoinRange(begin(range), end(range), separator)
```

<a id="sym-2070362"></a>

## absl::strings_internal::JoinTuple

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_join_internal.h, строка 326 · function

```
std::string absl::strings_internal::JoinTuple(const Tuple & value,absl::string_view separator,std::index_sequence<I...>)
```

AST · строки 326–332

```
328 Возвращает JoinRange( std::initializer_list<absl::string_view>{ static_cast<const AlphaNum&>(std::get<I>(value)).Piece()...}, separator)
```

<a id="sym-2070363"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 60 · function

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(const char * s)
```

AST · строки 60–61

```
61 Инициализирует — : value_(s)
61 Пустое тело функции.
```

<a id="sym-2070364"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 62 · function

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(char * s)
```

AST · строки 62–62

```
62 Инициализирует — : value_(s)
62 Пустое тело функции.
```

<a id="sym-2070365"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 63 · function

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(absl::string_view s)
```

AST · строки 63–64

```
64 Инициализирует — : value_(s)
64 Пустое тело функции.
```

<a id="sym-2070366"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 65 · function

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(const std::string & s)
```

AST · строки 65–66

```
66 Инициализирует — : value_(s)
66 Пустое тело функции.
```

<a id="sym-2070367"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 69 · prototype

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(std::string && s)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070368"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 70 · prototype

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(const std::string && s)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070369"></a>

## absl::strings_internal::ConvertibleToStringView::value

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 72 · function

```
absl::string_view absl::strings_internal::ConvertibleToStringView::value() const
```

AST · строки 72–72

```
72 Возвращает value_
```

<a id="sym-2070370"></a>

## absl::strings_internal::SplitIterator::SplitIterator

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 94 · function

```
absl::strings_internal::SplitIterator::SplitIterator(State state,const Splitter * splitter)
```

AST · строки 94–120

```
95 Инициализирует — : pos_(0), state_(state), splitter_(splitter), delimiter_(splitter->delimiter()), predicate_(splitter->predicate())
109 Если (splitter_->text().data() == nullptr)
110   Записывает в state_ значение kEndState
111   Записывает в pos_ значение splitter_->text().size()
112   Завершает вызов без значения
115 Если (state_ == kEndState)
116   Записывает в pos_ значение splitter_->text().size()
117 Иначе
118   Операция — ++(*this)
```

<a id="sym-2070371"></a>

## absl::strings_internal::SplitIterator::at_end

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 122 · function

```
bool absl::strings_internal::SplitIterator::at_end() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда kEndState.

AST · строки 122–122

```
122 Возвращает state_ == kEndState
```

<a id="sym-2070372"></a>

## absl::strings_internal::SplitIterator::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 124 · function

```
reference absl::strings_internal::SplitIterator::operator *() const
```

AST · строки 124–124

```
124 Возвращает curr_
```

<a id="sym-2070373"></a>

## absl::strings_internal::SplitIterator::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 125 · function

```
pointer absl::strings_internal::SplitIterator::operator ->() const
```

Применяет унарный оператор & к curr_ и возвращает результат.

AST · строки 125–125

```
125 Возвращает &curr_
```

<a id="sym-2070374"></a>

## absl::strings_internal::SplitIterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 127 · function

```
SplitIterator & absl::strings_internal::SplitIterator::operator ++()
```

Границы Ctags · строки 127–141

```
128 Тело цикла — do
129   Если (state_ == kLastState)
130     Записывает в state_ значение kEndState
131     Возвращает *this
133   Объявляет — const absl::string_view text = splitter_->text();
134   Объявляет — const absl::string_view d = delimiter_.Find(text, pos_);
135   Если (d.data() == text.data() + text.size())
135     Записывает в state_ значение kLastState
136   Записывает в curr_ значение text.substr(pos_, static_cast<size_t>(d.data() - (text.data() + pos_)))
138   Обновляет pos_ операцией += с curr_.size() + d.size()
128 Условие продолжения — (!predicate_(curr_))
140 Возвращает *this
```

<a id="sym-2070375"></a>

## absl::strings_internal::SplitIterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 143 · function

```
SplitIterator absl::strings_internal::SplitIterator::operator ++(int)
```

AST · строки 143–147

```
144 Объявляет — SplitIterator old(*this);
145 Операция — ++(*this)
146 Возвращает old
```

<a id="sym-2070376"></a>

## absl::strings_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 149 · function

```
bool absl::strings_internal::operator ==(const SplitIterator & a,const SplitIterator & b)
```

AST · строки 149–151

```
150 Возвращает a.state_ == b.state_ && a.pos_ == b.pos_
```

<a id="sym-2070377"></a>

## absl::strings_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 153 · function

```
bool absl::strings_internal::operator !=(const SplitIterator & a,const SplitIterator & b)
```

AST · строки 153–155

```
154 Возвращает !(a == b)
```

<a id="sym-2070378"></a>

## absl::strings_internal::IsInitializerListDispatch

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 196 · prototype

```
std::false_type absl::strings_internal::IsInitializerListDispatch(...)
```

Комментарий исходника

```
IsInitializerList<T>::value is true iff T is an std::initializer_list. More
details below in Splitter<> where this is used.
```

<a id="sym-2070379"></a>

## absl::strings_internal::IsInitializerListDispatch

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 198 · prototype

```
std::true_type absl::strings_internal::IsInitializerListDispatch(std::initializer_list<T> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070380"></a>

## absl::strings_internal::Splitter::Splitter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 286 · function

```
absl::strings_internal::Splitter::Splitter(StringType input_text,Delimiter d,Predicate p)
```

AST · строки 286–289

```
287 Инициализирует — : text_(std::move(input_text)), delimiter_(std::move(d)), predicate_(std::move(p))
289 Пустое тело функции.
```

<a id="sym-2070381"></a>

## absl::strings_internal::Splitter::text

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 291 · function

```
absl::string_view absl::strings_internal::Splitter::text() const
```

AST · строки 291–291

```
291 Возвращает text_
```

<a id="sym-2070382"></a>

## absl::strings_internal::Splitter::delimiter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 292 · function

```
const Delimiter & absl::strings_internal::Splitter::delimiter() const
```

Границы Ctags · строки 292–292

```
292 Возвращает delimiter_
```

<a id="sym-2070383"></a>

## absl::strings_internal::Splitter::predicate

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 293 · function

```
const Predicate & absl::strings_internal::Splitter::predicate() const
```

Границы Ctags · строки 293–293

```
293 Возвращает predicate_
```

<a id="sym-2070384"></a>

## absl::strings_internal::Splitter::begin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 298 · function

```
const_iterator absl::strings_internal::Splitter::begin() const
```

AST · строки 298–298

```
298 Возвращает {const_iterator::kInitState, this}
```

<a id="sym-2070385"></a>

## absl::strings_internal::Splitter::end

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 299 · function

```
const_iterator absl::strings_internal::Splitter::end() const
```

AST · строки 299–299

```
299 Возвращает {const_iterator::kEndState, this}
```

<a id="sym-2070386"></a>

## absl::strings_internal::Splitter::operator Container

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 309 · function

```
absl::strings_internal::Splitter::operator Container() const
```

Границы Ctags · строки 309–312

```
310 Возвращает ConvertToContainer<Container, typename Container::value_type, HasMappedType<Container>::value>()(*this)
```

<a id="sym-2070387"></a>

## absl::strings_internal::Splitter::operator Container

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 320 · function

```
absl::strings_internal::Splitter::operator Container() const
```

Границы Ctags · строки 320–323

```
321 Возвращает ConvertToContainer<Container, typename Container::value_type, HasMappedType<Container>::value>()(*this)
```

<a id="sym-2070388"></a>

## absl::strings_internal::Splitter::operator std::pair<First,Second>

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 334 · function

```
absl::strings_internal::Splitter::operator std::pair<First,Second>() const
```

Границы Ctags · строки 334–336

```
335 Возвращает ConvertToPair<First, Second>()
```

<a id="sym-2070389"></a>

## absl::strings_internal::Splitter::operator std::pair<First,Second>

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 343 · function

```
absl::strings_internal::Splitter::operator std::pair<First,Second>() const
```

Границы Ctags · строки 343–345

```
344 Возвращает ConvertToPair<First, Second>()
```

<a id="sym-2070390"></a>

## absl::strings_internal::Splitter::ConvertToPair

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 349 · function

```
std::pair<First,Second> absl::strings_internal::Splitter::ConvertToPair() const
```

AST · строки 349–359

```
350 Объявляет — absl::string_view first, second;
351 Объявляет — auto it = begin();
352 Если (it != end())
353   Записывает в first значение *it
354   Если (++it != end())
355     Записывает в second значение *it
358 Возвращает {First(first), Second(second)}
```

<a id="sym-2070391"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 370 · function

```
Container absl::strings_internal::Splitter::ConvertToContainer::operator ()(const Splitter & splitter) const
```

AST · строки 370–377

```
371 Объявляет — Container c;
372 Объявляет — auto it = std::inserter(c, c.end());
373 Перебор — for (const auto& sp : splitter)
374   Записывает в *it++ значение ValueType(sp)
376 Возвращает c
```

<a id="sym-2070392"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 388 · function

```
std::vector<absl::string_view,A> absl::strings_internal::Splitter::ConvertToContainer::operator ()(const Splitter & splitter) const
```

AST · строки 388–412

```
390 Операция — struct raw_view { const char* data; size_t size; operator absl::string_view() const { // NOLINT(runtime/explicit) return {data, size}; } }
397 Объявляет — std::vector<absl::string_view, A> v;
398 Объявляет — std::array<raw_view, 16> ar;
399 Цикл — for (auto it = splitter.begin(); !it.at_end();)
400   Объявляет — size_t index = 0;
401   Тело цикла — do
402     Записывает в ar[index].data значение it->data()
403     Записывает в ar[index].size значение it->size()
404     Операция — ++it
401   Условие продолжения — (++index != ar.size() && !it.at_end())
408   Вызывает v.insert(v.end(), ar.begin(), ar.begin() + static_cast<ptrdiff_t>(index))
411 Возвращает v
```

<a id="sym-2070393"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()::raw_view::operator absl::string_view

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 393 · function

```
absl::strings_internal::Splitter::ConvertToContainer::operator ()::raw_view::operator absl::string_view() const
```

Границы Ctags · строки 393–395

```
394 Возвращает {data, size}
```

<a id="sym-2070394"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 423 · function

```
std::vector<std::string,A> absl::strings_internal::Splitter::ConvertToContainer::operator ()(const Splitter & splitter) const
```

AST · строки 423–426

```
424 Объявляет — const std::vector<absl::string_view> v = splitter;
425 Возвращает std::vector<std::string, A>(v.begin(), v.end())
```

<a id="sym-2070395"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 439 · function

```
Container absl::strings_internal::Splitter::ConvertToContainer::operator ()(const Splitter & splitter) const
```

AST · строки 439–452

```
440 Объявляет — Container m;
441 Объявляет — iterator it;
442 Объявляет — bool insert = true;
443 Перебор — for (const absl::string_view sv : splitter)
444   Если (insert)
445     Записывает в it значение InsertOrEmplace(&m, sv)
446   Иначе
447     Записывает в it->second значение Second(sv)
449   Записывает в insert значение !insert
451 Возвращает m
```

<a id="sym-2070396"></a>

## absl::strings_internal::Splitter::ConvertToContainer::InsertOrEmplace

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 457 · function

```
absl::enable_if_t<HasEmplace<M>::value,iterator> absl::strings_internal::Splitter::ConvertToContainer::InsertOrEmplace(M * m,absl::string_view key)
```

AST · строки 457–463

```
461 Возвращает ToIter(m->emplace(std::piecewise_construct, std::make_tuple(key), std::tuple<>()))
```

<a id="sym-2070397"></a>

## absl::strings_internal::Splitter::ConvertToContainer::InsertOrEmplace

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 465 · function

```
absl::enable_if_t<!HasEmplace<M>::value,iterator> absl::strings_internal::Splitter::ConvertToContainer::InsertOrEmplace(M * m,absl::string_view key)
```

AST · строки 465–468

```
467 Возвращает ToIter(m->insert(std::make_pair(First(key), Second(""))))
```

<a id="sym-2070398"></a>

## absl::strings_internal::Splitter::ConvertToContainer::ToIter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 470 · function

```
iterator absl::strings_internal::Splitter::ConvertToContainer::ToIter(std::pair<iterator,bool> pair)
```

AST · строки 470–472

```
471 Возвращает pair.first
```

<a id="sym-2070399"></a>

## absl::strings_internal::Splitter::ConvertToContainer::ToIter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/str_split_internal.h, строка 473 · function

```
iterator absl::strings_internal::Splitter::ConvertToContainer::ToIter(iterator iter)
```

AST · строки 473–473

```
473 Возвращает iter
```

<a id="sym-2070400"></a>

## absl::strings_internal::StringConstant::TryConstexprEval

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/string_constant.h, строка 39 · function

```
bool absl::strings_internal::StringConstant::TryConstexprEval(absl::string_view view)
```

AST · строки 39–41

```
40 Возвращает view.empty() || 2 * view[0] != 1
```

<a id="sym-2070401"></a>

## absl::strings_internal::StringConstant::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/string_constant.h, строка 45 · function

```
absl::string_view absl::strings_internal::StringConstant::operator ()() const
```

AST · строки 45–45

```
45 Возвращает value
```

<a id="sym-2070402"></a>

## absl::strings_internal::StringConstant::TryConstexprEval

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/string_constant.h, строка 49 · prototype

```
static_assert (,"The input string_view must point to constant data.") absl::strings_internal::StringConstant::TryConstexprEval(value)
```

Комментарий исходника

```
Check to be sure `view` points to constant data.
Otherwise, it can't be constant evaluated.
```

<a id="sym-2070403"></a>

## absl::strings_internal::MakeStringConstant

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/string_constant.h, строка 64 · function

```
StringConstant<T> absl::strings_internal::MakeStringConstant(T)
```

AST · строки 64–66

```
65 Возвращает {}
```

<a id="sym-2070404"></a>

## absl::strings_internal::StringifySink::Append

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/stringify_sink.h, строка 30 · prototype

```
void absl::strings_internal::StringifySink::Append(size_t count,char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070405"></a>

## absl::strings_internal::StringifySink::Append

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/stringify_sink.h, строка 32 · prototype

```
void absl::strings_internal::StringifySink::Append(string_view v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070406"></a>

## absl::strings_internal::AbslFormatFlush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/stringify_sink.h, строка 35 · function

```
void absl::strings_internal::AbslFormatFlush(StringifySink * sink,absl::string_view v)
```

Передаёт управление sink->Append с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает sink->Append(v)
```

<a id="sym-2070407"></a>

## absl::strings_internal::ExtractStringification

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/stringify_sink.h, строка 47 · function

```
string_view absl::strings_internal::ExtractStringification(StringifySink & sink,const T & v)
```

AST · строки 47–50

```
48 Вызывает AbslStringify(sink, v)
49 Возвращает sink.buffer_
```

<a id="sym-2070408"></a>

## absl::strings_internal::EncodeUTF8Char

Source/ThirdParty/abseil/20240722.0/include/absl/strings/internal/utf8.h, строка 44 · prototype

```
size_t absl::strings_internal::EncodeUTF8Char(char * buffer,char32_t utf8_char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070409"></a>

## absl::StrContains

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 46 · function

```
ABSL_NAMESPACE_BEGIN bool absl::StrContains(absl::string_view haystack,absl::string_view needle)
```

AST · строки 46–49

```
48 Возвращает haystack.find(needle, 0) != haystack.npos
```

<a id="sym-2070410"></a>

## absl::StrContains

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 51 · function

```
bool absl::StrContains(absl::string_view haystack,char needle)
```

AST · строки 51–53

```
52 Возвращает haystack.find(needle) != haystack.npos
```

<a id="sym-2070411"></a>

## absl::StartsWith

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 58 · function

```
bool absl::StartsWith(absl::string_view text,absl::string_view prefix)
```

AST · строки 58–63

```
60 Возвращает prefix.empty() || (text.size() >= prefix.size() && memcmp(text.data(), prefix.data(), prefix.size()) == 0)
```

<a id="sym-2070412"></a>

## absl::EndsWith

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 68 · function

```
bool absl::EndsWith(absl::string_view text,absl::string_view suffix)
```

AST · строки 68–74

```
70 Возвращает suffix.empty() || (text.size() >= suffix.size() && memcmp(text.data() + (text.size() - suffix.size()), suffix.data(), suffix.size()) == 0)
```

<a id="sym-2070413"></a>

## absl::StrContainsIgnoreCase

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 79 · prototype

```
bool absl::StrContainsIgnoreCase(absl::string_view haystack,absl::string_view needle)
```

Комментарий исходника

```
StrContainsIgnoreCase()

Returns whether a given ASCII string `haystack` contains the ASCII substring
`needle`, ignoring case in the comparison.
```

<a id="sym-2070414"></a>

## absl::StrContainsIgnoreCase

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 82 · prototype

```
bool absl::StrContainsIgnoreCase(absl::string_view haystack,char needle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070415"></a>

## absl::EqualsIgnoreCase

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 89 · prototype

```
bool absl::EqualsIgnoreCase(absl::string_view piece1,absl::string_view piece2)
```

Комментарий исходника

```
EqualsIgnoreCase()

Returns whether given ASCII strings `piece1` and `piece2` are equal, ignoring
case in the comparison.
```

<a id="sym-2070416"></a>

## absl::StartsWithIgnoreCase

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 96 · prototype

```
bool absl::StartsWithIgnoreCase(absl::string_view text,absl::string_view prefix)
```

Комментарий исходника

```
StartsWithIgnoreCase()

Returns whether a given ASCII string `text` starts with `prefix`,
ignoring case in the comparison.
```

<a id="sym-2070417"></a>

## absl::EndsWithIgnoreCase

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 103 · prototype

```
bool absl::EndsWithIgnoreCase(absl::string_view text,absl::string_view suffix)
```

Комментарий исходника

```
EndsWithIgnoreCase()

Returns whether a given ASCII string `text` ends with `suffix`, ignoring
case in the comparison.
```

<a id="sym-2070418"></a>

## absl::FindLongestCommonPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 108 · prototype

```
absl::string_view absl::FindLongestCommonPrefix(absl::string_view a,absl::string_view b)
```

Комментарий исходника

```
Yields the longest prefix in common between both input strings.
Pointer-wise, the returned result is a subset of input "a".
```

<a id="sym-2070419"></a>

## absl::FindLongestCommonSuffix

Source/ThirdParty/abseil/20240722.0/include/absl/strings/match.h, строка 113 · prototype

```
absl::string_view absl::FindLongestCommonSuffix(absl::string_view a,absl::string_view b)
```

Комментарий исходника

```
Yields the longest suffix in common between both input strings.
Pointer-wise, the returned result is a subset of input "a".
```

<a id="sym-2070420"></a>

## absl::SimpleAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 63 · prototype

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT bool absl::SimpleAtoi(absl::string_view str,absl::Nonnull<int_type * > out)
```

Комментарий исходника

```
SimpleAtoi()

Converts the given string (optionally followed or preceded by ASCII
whitespace) into an integer value, returning `true` if successful. The string
must reflect a base-10 integer whose value falls within the range of the
integer type (optionally preceded by a `+` or `-`). If any errors are
encountered, this function returns `false`, leaving `out` in an unspecified
state.
```

<a id="sym-2070421"></a>

## absl::SimpleAtof

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 75 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtof(absl::string_view str,absl::Nonnull<float * > out)
```

Комментарий исходника

```
SimpleAtof()

Converts the given string (optionally followed or preceded by ASCII
whitespace) into a float, which may be rounded on overflow or underflow,
returning `true` if successful.
See https://en.cppreference.com/w/c/string/byte/strtof for details about the
allowed formats for `str`, except SimpleAtof() is locale-independent and will
always use the "C" locale. If any errors are encountered, this function
returns `false`, leaving `out` in an unspecified state.
```

<a id="sym-2070422"></a>

## absl::SimpleAtod

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 87 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtod(absl::string_view str,absl::Nonnull<double * > out)
```

Комментарий исходника

```
SimpleAtod()

Converts the given string (optionally followed or preceded by ASCII
whitespace) into a double, which may be rounded on overflow or underflow,
returning `true` if successful.
See https://en.cppreference.com/w/c/string/byte/strtof for details about the
allowed formats for `str`, except SimpleAtod is locale-independent and will
always use the "C" locale. If any errors are encountered, this function
returns `false`, leaving `out` in an unspecified state.
```

<a id="sym-2070423"></a>

## absl::SimpleAtob

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 98 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtob(absl::string_view str,absl::Nonnull<bool * > out)
```

Комментарий исходника

```
SimpleAtob()

Converts the given string into a boolean, returning `true` if successful.
The following case-insensitive strings are interpreted as boolean `true`:
"true", "t", "yes", "y", "1". The following case-insensitive strings
are interpreted as boolean `false`: "false", "f", "no", "n", "0". If any
errors are encountered, this function returns `false`, leaving `out` in an
unspecified state.
```

<a id="sym-2070424"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 112 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::Nonnull<int_type * > out)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070445)

Комментарий исходника

```
SimpleHexAtoi()

Converts a hexadecimal string (optionally followed or preceded by ASCII
whitespace) to an integer, returning `true` if successful. Only valid base-16
hexadecimal integers whose value falls within the range of the integer type
(optionally preceded by a `+` or `-`) can be converted. A valid hexadecimal
value may include both upper and lowercase character symbols, and may
optionally include a leading "0x" (or "0X") number prefix, which is ignored
by this function. If any errors are encountered, this function returns
`false`, leaving `out` in an unspecified state.
```

<a id="sym-2070425"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 116 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::Nonnull<absl::int128 * > out)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070446)

Комментарий исходника

```
Overloads of SimpleHexAtoi() for 128 bit integers.
```

<a id="sym-2070426"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 118 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::Nonnull<absl::uint128 * > out)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070447)

<a id="sym-2070427"></a>

## absl::numbers_internal::PutTwoDigits

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 141 · prototype

```
void absl::numbers_internal::PutTwoDigits(uint32_t i,absl::Nonnull<char * > buf)
```

Комментарий исходника

```
Writes a two-character representation of 'i' to 'buf'. 'i' must be in the
range 0 <= i < 100, and buf must have space for two characters. Example:
char buf[2];
PutTwoDigits(42, buf);
// buf[0] == '4'
// buf[1] == '2'
```

<a id="sym-2070428"></a>

## absl::numbers_internal::safe_strto32_base

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 145 · prototype

```
bool absl::numbers_internal::safe_strto32_base(absl::string_view text,absl::Nonnull<int32_t * > value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070429"></a>

## absl::numbers_internal::safe_strto64_base

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 147 · prototype

```
bool absl::numbers_internal::safe_strto64_base(absl::string_view text,absl::Nonnull<int64_t * > value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070430"></a>

## absl::numbers_internal::safe_strto128_base

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 149 · prototype

```
bool absl::numbers_internal::safe_strto128_base(absl::string_view text,absl::Nonnull<absl::int128 * > value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070431"></a>

## absl::numbers_internal::safe_strtou32_base

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 151 · prototype

```
bool absl::numbers_internal::safe_strtou32_base(absl::string_view text,absl::Nonnull<uint32_t * > value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070432"></a>

## absl::numbers_internal::safe_strtou64_base

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 153 · prototype

```
bool absl::numbers_internal::safe_strtou64_base(absl::string_view text,absl::Nonnull<uint64_t * > value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070433"></a>

## absl::numbers_internal::safe_strtou128_base

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 155 · prototype

```
bool absl::numbers_internal::safe_strtou128_base(absl::string_view text,absl::Nonnull<absl::uint128 * > value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070434"></a>

## absl::numbers_internal::SixDigitsToBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 167 · prototype

```
size_t absl::numbers_internal::SixDigitsToBuffer(double d,absl::Nonnull<char * > buffer)
```

Комментарий исходника

```
Helper function for fast formatting of floating-point values.
The result is the same as printf's "%g", a.k.a. "%.6g"; that is, six
significant digits are returned, trailing zeros are removed, and numbers
outside the range 0.0001-999999 are output using scientific notation
(1.23456e+06). This routine is heavily optimized.
Required buffer size is `kSixDigitsToBufferSize`.
```

<a id="sym-2070435"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 173 · prototype

```
absl::Nonnull<char * > absl::numbers_internal::FastIntToBuffer(int32_t i,absl::Nonnull<char * > buffer)
```

Комментарий исходника

```
WARNING: These functions may write more characters than necessary, because
they are intended for speed. All functions take an output buffer
as an argument and return a pointer to the last byte they wrote, which is the
terminating '\0'. At most `kFastToBufferSize` bytes are written.
```

<a id="sym-2070436"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 175 · prototype

```
absl::Nonnull<char * > absl::numbers_internal::FastIntToBuffer(uint32_t n,absl::Nonnull<char * > out_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070437"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 177 · prototype

```
absl::Nonnull<char * > absl::numbers_internal::FastIntToBuffer(int64_t i,absl::Nonnull<char * > buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070438"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 179 · prototype

```
absl::Nonnull<char * > absl::numbers_internal::FastIntToBuffer(uint64_t i,absl::Nonnull<char * > buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070439"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 185 · function

```
absl::Nonnull<char * > absl::numbers_internal::FastIntToBuffer(int_type i,absl::Nonnull<char * > buffer)
```

Границы Ctags · строки 185–208

```
187 Операция — static_assert(sizeof(i) <= 64 / 8, "FastIntToBuffer works only with 64-bit-or-less integers.");
193 Объявляет — constexpr bool kIsSigned = static_cast<int_type>(1) - 2 < 0;
194 Объявляет — constexpr bool kUse64Bit = sizeof(i) > 32 / 8;
195 Если (kIsSigned)
196   Если (kUse64Bit)
197     Возвращает FastIntToBuffer(static_cast<int64_t>(i), buffer)
198   Иначе
199     Возвращает FastIntToBuffer(static_cast<int32_t>(i), buffer)
201 Иначе
202   Если (kUse64Bit)
203     Возвращает FastIntToBuffer(static_cast<uint64_t>(i), buffer)
204   Иначе
205     Возвращает FastIntToBuffer(static_cast<uint32_t>(i), buffer)
```

<a id="sym-2070440"></a>

## absl::numbers_internal::safe_strtoi_base

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 213 · function

```
ABSL_MUST_USE_RESULT bool absl::numbers_internal::safe_strtoi_base(absl::string_view s,absl::Nonnull<int_type * > out,int base)
```

AST · строки 213–249

```
216 Операция — static_assert(sizeof(*out) == 4 || sizeof(*out) == 8, "SimpleAtoi works only with 32-bit or 64-bit integers.");
218 Операция — static_assert(!std::is_floating_point<int_type>::value, "Use SimpleAtof or SimpleAtod instead.");
220 Объявляет — bool parsed;
225 Объявляет — constexpr bool kIsSigned = static_cast<int_type>(1) - 2 < 0;
226 Объявляет — constexpr bool kUse64Bit = sizeof(*out) == 64 / 8;
227 Если (kIsSigned)
228   Если (kUse64Bit)
229     Объявляет — int64_t val;
230     Записывает в parsed значение numbers_internal::safe_strto64_base(s, &val, base)
231     Записывает в *out значение static_cast<int_type>(val)
232   Иначе
233     Объявляет — int32_t val;
234     Записывает в parsed значение numbers_internal::safe_strto32_base(s, &val, base)
235     Записывает в *out значение static_cast<int_type>(val)
237 Иначе
238   Если (kUse64Bit)
239     Объявляет — uint64_t val;
240     Записывает в parsed значение numbers_internal::safe_strtou64_base(s, &val, base)
241     Записывает в *out значение static_cast<int_type>(val)
242   Иначе
243     Объявляет — uint32_t val;
244     Записывает в parsed значение numbers_internal::safe_strtou32_base(s, &val, base)
245     Записывает в *out значение static_cast<int_type>(val)
248 Возвращает parsed
```

<a id="sym-2070441"></a>

## absl::numbers_internal::FastHexToBufferZeroPad16

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 257 · function

```
size_t absl::numbers_internal::FastHexToBufferZeroPad16(uint64_t val,absl::Nonnull<char * > out)
```

AST · строки 257–278

```
258 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAVE_SSSE3
259   Объявляет — uint64_t be = absl::big_endian::FromHost64(val);
260   Объявляет — const auto kNibbleMask = _mm_set1_epi8(0xf);
261   Объявляет — const auto kHexDigits = _mm_setr_epi8('0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f');
263   Объявляет — auto v = _mm_loadl_epi64(reinterpret_cast<__m128i*>(&be));
264   Объявляет — auto v4 = _mm_srli_epi64(v, 4);
265   Объявляет — auto il = _mm_unpacklo_epi8(v4, v);
266   Объявляет — auto m = _mm_and_si128(il, kNibbleMask);
267   Объявляет — auto hexchars = _mm_shuffle_epi8(kHexDigits, m);
268   Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(out), hexchars)
269   Ветка препроцессора — #else
270     Цикл — for (int i = 0; i < 8; ++i)
271       Объявляет — auto byte = (val >> (56 - 8 * i)) & 0xFF;
272       Объявляет — auto* hex = &absl::numbers_internal::kHexTable[byte * 2];
273       Вызывает std::memcpy(out + 2 * i, hex, 2)
277 Возвращает 16 - static_cast<size_t>(countl_zero(val | 0x1) / 4)
```

<a id="sym-2070442"></a>

## absl::SimpleAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 283 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtoi(absl::string_view str,absl::Nonnull<int_type * > out)
```

Возвращает результат numbers_internal::safe_strtoi_base с аргументами str, out, 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает numbers_internal::safe_strtoi_base(str, out, 10)
```

<a id="sym-2070443"></a>

## absl::SimpleAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 288 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtoi(absl::string_view str,absl::Nonnull<absl::int128 * > out)
```

Возвращает результат numbers_internal::safe_strto128_base с аргументами str, out, 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает numbers_internal::safe_strto128_base(str, out, 10)
```

<a id="sym-2070444"></a>

## absl::SimpleAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 293 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtoi(absl::string_view str,absl::Nonnull<absl::uint128 * > out)
```

Возвращает результат numbers_internal::safe_strtou128_base с аргументами str, out, 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает numbers_internal::safe_strtou128_base(str, out, 10)
```

<a id="sym-2070445"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 299 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::Nonnull<int_type * > out)
```

Возвращает результат numbers_internal::safe_strtoi_base с аргументами str, out, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает numbers_internal::safe_strtoi_base(str, out, 16)
```

<a id="sym-2070446"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 304 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::Nonnull<absl::int128 * > out)
```

Возвращает результат numbers_internal::safe_strto128_base с аргументами str, out, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает numbers_internal::safe_strto128_base(str, out, 16)
```

<a id="sym-2070447"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/abseil/20240722.0/include/absl/strings/numbers.h, строка 309 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::Nonnull<absl::uint128 * > out)
```

Возвращает результат numbers_internal::safe_strtou128_base с аргументами str, out, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает numbers_internal::safe_strtou128_base(str, out, 16)
```

<a id="sym-2070448"></a>

## absl::Hex::Hex

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 187 · function

```
absl::Hex::Hex(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<sizeof (Int)==1&&!std::is_pointer<Int>::value>::type * =nullptr)
```

AST · строки 187–191

```
191 Инициализирует — : Hex(spec, static_cast<uint8_t>(v))
191 Пустое тело функции.
```

<a id="sym-2070449"></a>

## absl::Hex::Hex

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 193 · function

```
absl::Hex::Hex(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<sizeof (Int)==2&&!std::is_pointer<Int>::value>::type * =nullptr)
```

AST · строки 193–197

```
197 Инициализирует — : Hex(spec, static_cast<uint16_t>(v))
197 Пустое тело функции.
```

<a id="sym-2070450"></a>

## absl::Hex::Hex

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 199 · function

```
absl::Hex::Hex(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<sizeof (Int)==4&&!std::is_pointer<Int>::value>::type * =nullptr)
```

AST · строки 199–203

```
203 Инициализирует — : Hex(spec, static_cast<uint32_t>(v))
203 Пустое тело функции.
```

<a id="sym-2070451"></a>

## absl::Hex::Hex

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 205 · function

```
absl::Hex::Hex(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<sizeof (Int)==8&&!std::is_pointer<Int>::value>::type * =nullptr)
```

AST · строки 205–209

```
209 Инициализирует — : Hex(spec, static_cast<uint64_t>(v))
209 Пустое тело функции.
```

<a id="sym-2070452"></a>

## absl::Hex::Hex

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 211 · function

```
absl::Hex::Hex(absl::Nullable<Pointee * > v,PadSpec spec=absl::kNoPad)
```

AST · строки 211–212

```
212 Инициализирует — : Hex(spec, reinterpret_cast<uintptr_t>(v))
212 Пустое тело функции.
```

<a id="sym-2070453"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 215 · function

```
void absl::AbslStringify(S & sink,Hex hex)
```

AST · строки 215–233

```
216 Операция — static_assert( numbers_internal::kFastToBufferSize >= 32, "This function only works when output buffer >= 32 bytes long");
219 Объявляет — char buffer[numbers_internal::kFastToBufferSize];
220 Объявляет — char* const end = &buffer[numbers_internal::kFastToBufferSize];
221 Объявляет — auto real_width = absl::numbers_internal::FastHexToBufferZeroPad16(hex.value, end - 16);
223 Если (real_width >= hex.width)
224   Вызывает sink.Append(absl::string_view(end - real_width, real_width))
225 Иначе
228   Вызывает std::memset(end - 32, hex.fill, 16)
230   Вызывает std::memset(end - real_width - 16, hex.fill, 16)
231   Вызывает sink.Append(absl::string_view(end - hex.width, hex.width))
```

<a id="sym-2070454"></a>

## absl::Hex::Hex

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 236 · function

```
absl::Hex::Hex(PadSpec spec,uint64_t v)
```

AST · строки 236–242

```
237 Инициализирует — : value(v), width(spec == absl::kNoPad ? 1 : spec >= absl::kSpacePad2 ? spec - absl::kSpacePad2 + 2 : spec - absl::kZeroPad2 + 2), fill(spec >= absl::kSpacePad2 ? ' ' : '0')
242 Пустое тело функции.
```

<a id="sym-2070455"></a>

## absl::Dec::Dec

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 259 · function

```
absl::Dec::Dec(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<(sizeof (Int)<=8)>::type * =nullptr)
```

AST · строки 259–267

```
261 Инициализирует — : value(v >= 0 ? static_cast<uint64_t>(v) : uint64_t{0} - static_cast<uint64_t>(v)), width(spec == absl::kNoPad ? 1 : spec >= absl::kSpacePad2 ? spec - absl::kSpacePad2 + 2 : spec - absl::kZeroPad2 + 2), fill(spec >= absl::kSpacePad2 ? ' ' : '0'), neg(v < 0)
267 Пустое тело функции.
```

<a id="sym-2070456"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 270 · function

```
void absl::AbslStringify(S & sink,Dec dec)
```

AST · строки 270–299

```
271 Вызывает assert(dec.width <= numbers_internal::kFastToBufferSize)
272 Объявляет — char buffer[numbers_internal::kFastToBufferSize];
273 Объявляет — char* const end = &buffer[numbers_internal::kFastToBufferSize];
274 Объявляет — char* const minfill = end - dec.width;
275 Объявляет — char* writer = end;
276 Объявляет — uint64_t val = dec.value;
277 Цикл с условием — while (val > 9)
278   Записывает в *--writer значение '0' + (val % 10)
279   Обновляет val операцией /= с 10
281 Записывает в *--writer значение '0' + static_cast<char>(val)
282 Если (dec.neg)
282   Записывает в *--writer значение '-'
284 Объявляет — ptrdiff_t fillers = writer - minfill;
285 Если (fillers > 0)
288   Объявляет — bool add_sign_again = false;
289   Если (dec.neg && dec.fill == '0')
290     Операция — ++writer
291     Записывает в add_sign_again значение true
293   Обновляет writer операцией -= с fillers
294   Вызывает std::fill_n(writer, fillers, dec.fill)
295   Если (add_sign_again)
295     Записывает в *--writer значение '-'
298 Вызывает sink.Append(absl::string_view(writer, static_cast<size_t>(end - writer)))
```

<a id="sym-2070457"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 319 · prototype

```
absl::AlphaNum::AlphaNum(std::initializer_list<T>)
```

Явное объявление · строки 319–319

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070458"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 321 · function

```
absl::AlphaNum::AlphaNum(int x)
```

AST · строки 321–324

```
322 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
324 Пустое тело функции.
```

<a id="sym-2070459"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 325 · function

```
absl::AlphaNum::AlphaNum(unsigned int x)
```

AST · строки 325–328

```
326 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
328 Пустое тело функции.
```

<a id="sym-2070460"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 329 · function

```
absl::AlphaNum::AlphaNum(long x)
```

AST · строки 329–332

```
330 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
332 Пустое тело функции.
```

<a id="sym-2070461"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 333 · function

```
absl::AlphaNum::AlphaNum(unsigned long x)
```

AST · строки 333–336

```
334 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
336 Пустое тело функции.
```

<a id="sym-2070462"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 337 · function

```
absl::AlphaNum::AlphaNum(long long x)
```

AST · строки 337–340

```
338 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
340 Пустое тело функции.
```

<a id="sym-2070463"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 341 · function

```
absl::AlphaNum::AlphaNum(unsigned long long x)
```

AST · строки 341–344

```
342 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
344 Пустое тело функции.
```

<a id="sym-2070464"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 346 · function

```
absl::AlphaNum::AlphaNum(float f)
```

AST · строки 346–347

```
347 Инициализирует — : piece_(digits_, numbers_internal::SixDigitsToBuffer(f, digits_))
347 Пустое тело функции.
```

<a id="sym-2070465"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 348 · function

```
absl::AlphaNum::AlphaNum(double f)
```

AST · строки 348–349

```
349 Инициализирует — : piece_(digits_, numbers_internal::SixDigitsToBuffer(f, digits_))
349 Пустое тело функции.
```

<a id="sym-2070466"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 352 · function

```
absl::AlphaNum::AlphaNum(const strings_internal::AlphaNumBuffer<size> & buf ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 352–355

```
355 Инициализирует — : piece_(&buf.data[0], buf.size)
355 Пустое тело функции.
```

<a id="sym-2070467"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 357 · function

```
absl::AlphaNum::AlphaNum(absl::Nullable<const char * > c_str ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 357–359

```
359 Инициализирует — : piece_(NullSafeStringView(c_str))
359 Пустое тело функции.
```

<a id="sym-2070468"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 360 · function

```
absl::AlphaNum::AlphaNum(absl::string_view pc ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 360–362

```
362 Инициализирует — : piece_(pc)
362 Пустое тело функции.
```

<a id="sym-2070469"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 366 · function

```
absl::AlphaNum::AlphaNum(const T & v ABSL_ATTRIBUTE_LIFETIME_BOUND,strings_internal::StringifySink && sink ABSL_ATTRIBUTE_LIFETIME_BOUND={})
```

AST · строки 366–369

```
369 Инициализирует — : piece_(strings_internal::ExtractStringification(sink, v))
369 Пустое тело функции.
```

<a id="sym-2070470"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 372 · function

```
absl::AlphaNum::AlphaNum(const std::basic_string<char,std::char_traits<char>,Allocator> & str ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 372–375

```
375 Инициализирует — : piece_(str)
375 Пустое тело функции.
```

<a id="sym-2070471"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 378 · prototype

```
absl::AlphaNum::AlphaNum(char c)
```

Явное объявление · строки 378–378

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070472"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 380 · prototype

```
absl::AlphaNum::AlphaNum(const AlphaNum &)
```

Явное объявление · строки 380–380

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070473"></a>

## absl::AlphaNum::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 381 · prototype

```
AlphaNum & absl::AlphaNum::operator =(const AlphaNum &)
```

Явное объявление · строки 381–381

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070474"></a>

## absl::AlphaNum::size

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 383 · function

```
absl::string_view::size_type absl::AlphaNum::size() const
```

Возвращает результат piece_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает piece_.size()
```

<a id="sym-2070475"></a>

## absl::AlphaNum::data

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 384 · function

```
absl::Nullable<const char * > absl::AlphaNum::data() const
```

Возвращает результат piece_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает piece_.data()
```

<a id="sym-2070476"></a>

## absl::AlphaNum::Piece

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 385 · function

```
absl::string_view absl::AlphaNum::Piece() const
```

AST · строки 385–385

```
385 Возвращает piece_
```

<a id="sym-2070477"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 415 · function

```
absl::AlphaNum::AlphaNum(T e)
```

AST · строки 415–415

```
415 Инициализирует — : AlphaNum(static_cast<bool>(e))
415 Пустое тело функции.
```

<a id="sym-2070478"></a>

## absl::strings_internal::CatPieces

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 453 · prototype

```
std::string absl::strings_internal::CatPieces(std::initializer_list<absl::string_view> pieces)
```

Комментарий исходника

```
Do not call directly - this is not part of the public API.
```

<a id="sym-2070479"></a>

## absl::strings_internal::AppendPieces

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 454 · prototype

```
void absl::strings_internal::AppendPieces(absl::Nonnull<std::string * > dest,std::initializer_list<absl::string_view> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070480"></a>

## absl::strings_internal::IntegerToString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 458 · function

```
std::string absl::strings_internal::IntegerToString(Integer i)
```

AST · строки 458–472

```
461 Объявляет — constexpr size_t kMaxDigits10 = 22;
462 Объявляет — std::string result;
463 Вызывает strings_internal::STLStringResizeUninitialized(&result, kMaxDigits10)
464 Объявляет — char* start = &result[0];
466 Объявляет — char* end = numbers_internal::FastIntToBuffer(i, start);
467 Объявляет — auto size = static_cast<size_t>(end - start);
468 Вызывает assert((size < result.size()) && "StrCat(Integer) does not fit into kMaxDigits10")
470 Вызывает result.erase(size)
471 Возвращает result
```

<a id="sym-2070481"></a>

## absl::strings_internal::FloatToString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 474 · function

```
std::string absl::strings_internal::FloatToString(Float f)
```

AST · строки 474–481

```
475 Объявляет — std::string result;
476 Вызывает strings_internal::STLStringResizeUninitialized( &result, numbers_internal::kSixDigitsToBufferSize)
478 Объявляет — char* start = &result[0];
479 Вызывает result.erase(numbers_internal::SixDigitsToBuffer(f, start))
480 Возвращает result
```

<a id="sym-2070482"></a>

## absl::strings_internal::SingleArgStrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 487 · function

```
std::string absl::strings_internal::SingleArgStrCat(int x)
```

Возвращает результат IntegerToString с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает IntegerToString(x)
```

<a id="sym-2070483"></a>

## absl::strings_internal::SingleArgStrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 488 · function

```
std::string absl::strings_internal::SingleArgStrCat(unsigned int x)
```

Возвращает результат IntegerToString с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–490

```
489 Возвращает IntegerToString(x)
```

<a id="sym-2070484"></a>

## absl::strings_internal::SingleArgStrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 492 · function

```
std::string absl::strings_internal::SingleArgStrCat(long x)
```

Возвращает результат IntegerToString с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–492

```
492 Возвращает IntegerToString(x)
```

<a id="sym-2070485"></a>

## absl::strings_internal::SingleArgStrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 494 · function

```
std::string absl::strings_internal::SingleArgStrCat(unsigned long x)
```

Возвращает результат IntegerToString с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–496

```
495 Возвращает IntegerToString(x)
```

<a id="sym-2070486"></a>

## absl::strings_internal::SingleArgStrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 498 · function

```
std::string absl::strings_internal::SingleArgStrCat(long long x)
```

Возвращает результат IntegerToString с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает IntegerToString(x)
```

<a id="sym-2070487"></a>

## absl::strings_internal::SingleArgStrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 500 · function

```
std::string absl::strings_internal::SingleArgStrCat(unsigned long long x)
```

Возвращает результат IntegerToString с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–502

```
501 Возвращает IntegerToString(x)
```

<a id="sym-2070488"></a>

## absl::strings_internal::SingleArgStrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 503 · function

```
std::string absl::strings_internal::SingleArgStrCat(float x)
```

Возвращает результат FloatToString с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает FloatToString(x)
```

<a id="sym-2070489"></a>

## absl::strings_internal::SingleArgStrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 504 · function

```
std::string absl::strings_internal::SingleArgStrCat(double x)
```

Возвращает результат FloatToString с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–504

```
504 Возвращает FloatToString(x)
```

<a id="sym-2070490"></a>

## absl::StrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 530 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrCat()
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 530–530

```
530 Возвращает std::string()
```

<a id="sym-2070491"></a>

## absl::StrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 533 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(strings_internal::EnableIfFastCase<T> a)
```

Возвращает результат strings_internal::SingleArgStrCat с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 533–536

```
535 Возвращает strings_internal::SingleArgStrCat(a)
```

<a id="sym-2070492"></a>

## absl::StrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 537 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a)
```

Границы Ctags · строки 537–539

```
538 Возвращает std::string(a.data(), a.size())
```

<a id="sym-2070493"></a>

## absl::StrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 541 · prototype

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a,const AlphaNum & b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 596](symbols-2066.md#sym-2065025) · [строка 757](symbols-2066.md#sym-2065047) · [строка 166](symbols-2068.md#sym-2067516)

<a id="sym-2070494"></a>

## absl::StrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 542 · prototype

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 596](symbols-2066.md#sym-2065025) · [строка 757](symbols-2066.md#sym-2065047) · [строка 166](symbols-2068.md#sym-2067516)

<a id="sym-2070495"></a>

## absl::StrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 544 · prototype

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 596](symbols-2066.md#sym-2065025) · [строка 757](symbols-2066.md#sym-2065047) · [строка 166](symbols-2068.md#sym-2067516)

<a id="sym-2070496"></a>

## absl::StrCat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 549 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e,const AV &...args)
```

Границы Ctags · строки 549–555

```
552 Возвращает strings_internal::CatPieces( {a.Piece(), b.Piece(), c.Piece(), d.Piece(), e.Piece(), static_cast<const AlphaNum&>(args).Piece()...})
```

<a id="sym-2070497"></a>

## absl::StrAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 584 · function

```
void absl::StrAppend(absl::Nonnull<std::string * >)
```

AST · строки 584–584

```
584 Пустое тело функции.
```

<a id="sym-2070498"></a>

## absl::StrAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 585 · prototype

```
void absl::StrAppend(absl::Nonnull<std::string * > dest,const AlphaNum & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 310](symbols-2067.md#sym-2066197) · [строка 670](symbols-2067.md#sym-2066218)

<a id="sym-2070499"></a>

## absl::StrAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 586 · prototype

```
void absl::StrAppend(absl::Nonnull<std::string * > dest,const AlphaNum & a,const AlphaNum & b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 310](symbols-2067.md#sym-2066197) · [строка 670](symbols-2067.md#sym-2066218)

<a id="sym-2070500"></a>

## absl::StrAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 588 · prototype

```
void absl::StrAppend(absl::Nonnull<std::string * > dest,const AlphaNum & a,const AlphaNum & b,const AlphaNum & c)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 310](symbols-2067.md#sym-2066197) · [строка 670](symbols-2067.md#sym-2066218)

<a id="sym-2070501"></a>

## absl::StrAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 590 · prototype

```
void absl::StrAppend(absl::Nonnull<std::string * > dest,const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 310](symbols-2067.md#sym-2066197) · [строка 670](symbols-2067.md#sym-2066218)

<a id="sym-2070502"></a>

## absl::StrAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 595 · function

```
void absl::StrAppend(absl::Nonnull<std::string * > dest,const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e,const AV &...args)
```

AST · строки 595–601

```
598 Вызывает strings_internal::AppendPieces( dest, {a.Piece(), b.Piece(), c.Piece(), d.Piece(), e.Piece(), static_cast<const AlphaNum&>(args).Piece()...})
```

<a id="sym-2070503"></a>

## absl::SixDigits

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_cat.h, строка 607 · function

```
strings_internal::AlphaNumBuffer<numbers_internal::kSixDigitsToBufferSize> absl::SixDigits(double d)
```

AST · строки 607–612

```
608 Объявляет — strings_internal::AlphaNumBuffer<numbers_internal::kSixDigitsToBufferSize> result;
610 Записывает в result.size значение numbers_internal::SixDigitsToBuffer(d, &result.data[0])
611 Возвращает result
```

<a id="sym-2070504"></a>

## absl::UntypedFormatSpec::UntypedFormatSpec

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 107 · prototype

```
absl::UntypedFormatSpec::UntypedFormatSpec()
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070505"></a>

## absl::UntypedFormatSpec::UntypedFormatSpec

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 108 · prototype

```
absl::UntypedFormatSpec::UntypedFormatSpec(const UntypedFormatSpec &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070506"></a>

## absl::UntypedFormatSpec::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 109 · prototype

```
UntypedFormatSpec & absl::UntypedFormatSpec::operator =(const UntypedFormatSpec &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070507"></a>

## absl::UntypedFormatSpec::UntypedFormatSpec

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 111 · function

```
absl::UntypedFormatSpec::UntypedFormatSpec(string_view s)
```

AST · строки 111–111

```
111 Инициализирует — : spec_(s)
111 Пустое тело функции.
```

<a id="sym-2070508"></a>

## absl::UntypedFormatSpec::UntypedFormatSpec

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 114 · function

```
absl::UntypedFormatSpec::UntypedFormatSpec(absl::Nonnull<const str_format_internal::ParsedFormatBase * > pc)
```

AST · строки 114–116

```
116 Инициализирует — : spec_(pc)
116 Пустое тело функции.
```

<a id="sym-2070509"></a>

## absl::FormatStreamed

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 133 · function

```
str_format_internal::StreamedWrapper<T> absl::FormatStreamed(const T & v)
```

AST · строки 133–135

```
134 Возвращает str_format_internal::StreamedWrapper<T>(v)
```

<a id="sym-2070510"></a>

## absl::FormatCountCapture::FormatCountCapture

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 155 · function

```
absl::FormatCountCapture::FormatCountCapture(absl::Nonnull<int * > p)
```

AST · строки 155–155

```
155 Инициализирует — : p_(p)
155 Пустое тело функции.
```

<a id="sym-2070511"></a>

## absl::FormatCountCapture::Unused

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 164 · function

```
absl::Nonnull<int * > absl::FormatCountCapture::Unused()
```

AST · строки 164–164

```
164 Возвращает p_
```

<a id="sym-2070512"></a>

## absl::StrFormat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 362 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrFormat(const FormatSpec<Args...> & format,const Args &...args)
```

Границы Ctags · строки 362–367

```
364 Возвращает str_format_internal::FormatPack( str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2070513"></a>

## absl::StrAppendFormat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 380 · function

```
std::string & absl::StrAppendFormat(absl::Nonnull<std::string * > dst,const FormatSpec<Args...> & format,const Args &...args)
```

Границы Ctags · строки 380–386

```
383 Возвращает str_format_internal::AppendPack( dst, str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2070514"></a>

## absl::StreamFormat

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 399 · function

```
ABSL_MUST_USE_RESULT str_format_internal::Streamable absl::StreamFormat(const FormatSpec<Args...> & format,const Args &...args)
```

Границы Ctags · строки 399–404

```
401 Возвращает str_format_internal::Streamable( str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2070515"></a>

## absl::PrintF

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 420 · function

```
int absl::PrintF(const FormatSpec<Args...> & format,const Args &...args)
```

AST · строки 420–424

```
421 Возвращает str_format_internal::FprintF( stdout, str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2070516"></a>

## absl::FPrintF

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 440 · function

```
int absl::FPrintF(absl::Nonnull<std::FILE * > output,const FormatSpec<Args...> & format,const Args &...args)
```

AST · строки 440–445

```
442 Возвращает str_format_internal::FprintF( output, str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2070517"></a>

## absl::SNPrintF

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 469 · function

```
int absl::SNPrintF(absl::Nonnull<char * > output,std::size_t size,const FormatSpec<Args...> & format,const Args &...args)
```

AST · строки 469–474

```
471 Возвращает str_format_internal::SnprintF( output, size, str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2070518"></a>

## absl::FormatRawSink::FormatRawSink

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 503 · function

```
absl::FormatRawSink::FormatRawSink(absl::Nonnull<T * > raw)
```

AST · строки 503–504

```
504 Инициализирует — : sink_(raw)
504 Пустое тело функции.
```

<a id="sym-2070519"></a>

## absl::Format

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 528 · function

```
bool absl::Format(FormatRawSink raw_sink,const FormatSpec<Args...> & format,const Args &...args)
```

AST · строки 528–534

```
530 Возвращает str_format_internal::FormatUntyped( str_format_internal::FormatRawSinkImpl::Extract(raw_sink), str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2070520"></a>

## absl::FormatUntyped

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 585 · function

```
ABSL_MUST_USE_RESULT bool absl::FormatUntyped(FormatRawSink raw_sink,const UntypedFormatSpec & format,absl::Span<const FormatArg> args)
```

AST · строки 585–591

```
588 Возвращает str_format_internal::FormatUntyped( str_format_internal::FormatRawSinkImpl::Extract(raw_sink), str_format_internal::UntypedFormatSpecImpl::Extract(format), args)
```

<a id="sym-2070521"></a>

## absl::FormatConversionSpec::is_basic

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 713 · function

```
bool absl::FormatConversionSpec::is_basic() const
```

Возвращает результат impl_.is_basic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–713

```
713 Возвращает impl_.is_basic()
```

<a id="sym-2070522"></a>

## absl::FormatConversionSpec::has_left_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 720 · function

```
bool absl::FormatConversionSpec::has_left_flag() const
```

Возвращает результат impl_.has_left_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–720

```
720 Возвращает impl_.has_left_flag()
```

<a id="sym-2070523"></a>

## absl::FormatConversionSpec::has_show_pos_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 728 · function

```
bool absl::FormatConversionSpec::has_show_pos_flag() const
```

Возвращает результат impl_.has_show_pos_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–728

```
728 Возвращает impl_.has_show_pos_flag()
```

<a id="sym-2070524"></a>

## absl::FormatConversionSpec::has_sign_col_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 735 · function

```
bool absl::FormatConversionSpec::has_sign_col_flag() const
```

Возвращает результат impl_.has_sign_col_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–735

```
735 Возвращает impl_.has_sign_col_flag()
```

<a id="sym-2070525"></a>

## absl::FormatConversionSpec::has_alt_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 743 · function

```
bool absl::FormatConversionSpec::has_alt_flag() const
```

Возвращает результат impl_.has_alt_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–743

```
743 Возвращает impl_.has_alt_flag()
```

<a id="sym-2070526"></a>

## absl::FormatConversionSpec::has_zero_flag

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 750 · function

```
bool absl::FormatConversionSpec::has_zero_flag() const
```

Возвращает результат impl_.has_zero_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–750

```
750 Возвращает impl_.has_zero_flag()
```

<a id="sym-2070527"></a>

## absl::FormatConversionSpec::conversion_char

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 755 · function

```
FormatConversionChar absl::FormatConversionSpec::conversion_char() const
```

Возвращает результат impl_.conversion_char без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–757

```
756 Возвращает impl_.conversion_char()
```

<a id="sym-2070528"></a>

## absl::FormatConversionSpec::width

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 764 · function

```
int absl::FormatConversionSpec::width() const
```

Возвращает результат impl_.width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–764

```
764 Возвращает impl_.width()
```

<a id="sym-2070529"></a>

## absl::FormatConversionSpec::precision

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 771 · function

```
int absl::FormatConversionSpec::precision() const
```

Возвращает результат impl_.precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–771

```
771 Возвращает impl_.precision()
```

<a id="sym-2070530"></a>

## absl::FormatConversionSpec::FormatConversionSpec

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 774 · function

```
absl::FormatConversionSpec::FormatConversionSpec(str_format_internal::FormatConversionSpecImpl impl)
```

AST · строки 774–776

```
776 Инициализирует — : impl_(impl)
776 Пустое тело функции.
```

<a id="sym-2070531"></a>

## absl::operator |

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 785 · function

```
FormatConversionCharSet absl::operator |(FormatConversionCharSet a,FormatConversionCharSet b)
```

AST · строки 785–789

```
787 Возвращает static_cast<FormatConversionCharSet>(static_cast<uint64_t>(a) | static_cast<uint64_t>(b))
```

<a id="sym-2070532"></a>

## absl::FormatSink::Append

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 843 · function

```
void absl::FormatSink::Append(size_t count,char ch)
```

Передаёт управление sink_->Append с аргументами count, ch. Сам вызов записан как отдельная инструкция.

AST · строки 843–843

```
843 Вызывает sink_->Append(count, ch)
```

<a id="sym-2070533"></a>

## absl::FormatSink::Append

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 847 · function

```
void absl::FormatSink::Append(string_view v)
```

Передаёт управление sink_->Append с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 847–847

```
847 Вызывает sink_->Append(v)
```

<a id="sym-2070534"></a>

## absl::FormatSink::PutPaddedString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 855 · function

```
bool absl::FormatSink::PutPaddedString(string_view v,int width,int precision,bool left)
```

Возвращает результат sink_->PutPaddedString с аргументами v, width, precision, left. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–857

```
856 Возвращает sink_->PutPaddedString(v, width, precision, left)
```

<a id="sym-2070535"></a>

## absl::AbslFormatFlush

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 860 · function

```
void absl::AbslFormatFlush(absl::Nonnull<FormatSink * > sink,absl::string_view v)
```

Передаёт управление sink->Append с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 860–863

```
862 Вызывает sink->Append(v)
```

<a id="sym-2070536"></a>

## absl::FormatSink::FormatSink

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_format.h, строка 867 · function

```
absl::FormatSink::FormatSink(absl::Nonnull<str_format_internal::FormatSinkImpl * > s)
```

AST · строки 867–868

```
868 Инициализирует — : sink_(s)
868 Пустое тело функции.
```

<a id="sym-2070537"></a>

## absl::AlphaNumFormatter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 96 · function

```
ABSL_NAMESPACE_BEGIN strings_internal::AlphaNumFormatterImpl absl::AlphaNumFormatter()
```

Возвращает результат strings_internal::AlphaNumFormatterImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает strings_internal::AlphaNumFormatterImpl()
```

<a id="sym-2070538"></a>

## absl::StreamFormatter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 103 · function

```
strings_internal::StreamFormatterImpl absl::StreamFormatter()
```

Возвращает результат strings_internal::StreamFormatterImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает strings_internal::StreamFormatterImpl()
```

<a id="sym-2070539"></a>

## absl::PairFormatter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 114 · function

```
strings_internal::PairFormatterImpl<FirstFormatter,SecondFormatter> absl::PairFormatter(FirstFormatter f1,absl::string_view sep,SecondFormatter f2)
```

AST · строки 114–117

```
115 Возвращает strings_internal::PairFormatterImpl<FirstFormatter, SecondFormatter>( std::move(f1), sep, std::move(f2))
```

<a id="sym-2070540"></a>

## absl::PairFormatter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 124 · function

```
strings_internal::PairFormatterImpl<strings_internal::AlphaNumFormatterImpl,strings_internal::AlphaNumFormatterImpl> absl::PairFormatter(absl::string_view sep)
```

AST · строки 124–126

```
125 Возвращает PairFormatter(AlphaNumFormatter(), sep, AlphaNumFormatter())
```

<a id="sym-2070541"></a>

## absl::DereferenceFormatter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 135 · function

```
strings_internal::DereferenceFormatterImpl<Formatter> absl::DereferenceFormatter(Formatter && f)
```

AST · строки 135–139

```
137 Возвращает strings_internal::DereferenceFormatterImpl<Formatter>( std::forward<Formatter>(f))
```

<a id="sym-2070542"></a>

## absl::DereferenceFormatter

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 145 · function

```
strings_internal::DereferenceFormatterImpl<strings_internal::AlphaNumFormatterImpl> absl::DereferenceFormatter()
```

AST · строки 145–148

```
146 Возвращает strings_internal::DereferenceFormatterImpl< strings_internal::AlphaNumFormatterImpl>(AlphaNumFormatter())
```

<a id="sym-2070543"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 239 · function

```
std::string absl::StrJoin(Iterator start,Iterator end,absl::string_view sep,Formatter && fmt)
```

Возвращает результат strings_internal::JoinAlgorithm с аргументами start, end, sep, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает strings_internal::JoinAlgorithm(start, end, sep, fmt)
```

<a id="sym-2070544"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 245 · function

```
std::string absl::StrJoin(const Range & range,absl::string_view separator,Formatter && fmt)
```

Возвращает результат strings_internal::JoinRange с аргументами range, separator, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает strings_internal::JoinRange(range, separator, fmt)
```

<a id="sym-2070545"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 253 · function

```
std::string absl::StrJoin(std::initializer_list<T> il,absl::string_view separator,Formatter && fmt)
```

Возвращает результат strings_internal::JoinRange с аргументами il, separator, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает strings_internal::JoinRange(il, separator, fmt)
```

<a id="sym-2070546"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 259 · function

```
std::string absl::StrJoin(std::initializer_list<absl::string_view> il,absl::string_view separator,Formatter && fmt)
```

Возвращает результат strings_internal::JoinRange с аргументами il, separator, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает strings_internal::JoinRange(il, separator, fmt)
```

<a id="sym-2070547"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 265 · function

```
std::string absl::StrJoin(const std::tuple<T...> & value,absl::string_view separator,Formatter && fmt)
```

Возвращает результат strings_internal::JoinAlgorithm с аргументами value, separator, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает strings_internal::JoinAlgorithm(value, separator, fmt)
```

<a id="sym-2070548"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 271 · function

```
std::string absl::StrJoin(Iterator start,Iterator end,absl::string_view separator)
```

Возвращает результат strings_internal::JoinRange с аргументами start, end, separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–273

```
272 Возвращает strings_internal::JoinRange(start, end, separator)
```

<a id="sym-2070549"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 276 · function

```
std::string absl::StrJoin(const Range & range,absl::string_view separator)
```

Возвращает результат strings_internal::JoinRange с аргументами range, separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–278

```
277 Возвращает strings_internal::JoinRange(range, separator)
```

<a id="sym-2070550"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 282 · function

```
std::string absl::StrJoin(std::initializer_list<T> il,absl::string_view separator)
```

Возвращает результат strings_internal::JoinRange с аргументами il, separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–284

```
283 Возвращает strings_internal::JoinRange(il, separator)
```

<a id="sym-2070551"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 286 · function

```
std::string absl::StrJoin(std::initializer_list<absl::string_view> il,absl::string_view separator)
```

Возвращает результат strings_internal::JoinRange с аргументами il, separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает strings_internal::JoinRange(il, separator)
```

<a id="sym-2070552"></a>

## absl::StrJoin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_join.h, строка 292 · function

```
std::string absl::StrJoin(const std::tuple<T...> & value,absl::string_view separator)
```

Возвращает результат strings_internal::JoinTuple с аргументами value, separator, std::index_sequence_for<T...>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–296

```
294 Возвращает strings_internal::JoinTuple(value, separator, std::index_sequence_for<T...>{})
```

<a id="sym-2070553"></a>

## absl::StrReplaceAll

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 69 · prototype

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT std::string absl::StrReplaceAll(absl::string_view s,std::initializer_list<std::pair<absl::string_view,absl::string_view>> replacements)
```

Комментарий исходника

```
StrReplaceAll()

Replaces character sequences within a given string with replacements provided
within an initializer list of key/value pairs. Candidate replacements are
considered in order as they occur within the string, with earlier matches
taking precedence, and longer matches taking precedence for candidates
starting at the same position in the string. Once a substitution is made, the
replaced text is not considered for any further substitutions.

Example:

std::string s = absl::StrReplaceAll(
"$who bought $count #Noun. Thanks $who!",
{{"$count", absl::StrCat(5)},
{"$who", "Bob"},
{"#Noun", "Apples"}});
EXPECT_EQ("Bob bought 5 Apples. Thanks Bob!", s);
```

<a id="sym-2070554"></a>

## absl::StrReplaceAll

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 98 · prototype

```
std::string absl::StrReplaceAll(absl::string_view s,const StrToStrMapping & replacements)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070561)

Комментарий исходника

```
Overload of `StrReplaceAll()` to accept a container of key/value replacement
pairs (typically either an associative map or a `std::vector` of `std::pair`
elements). A vector of pairs is generally more efficient.

Examples:

std::map<const absl::string_view, const absl::string_view> replacements;
replacements["$who"] = "Bob";
replacements["$count"] = "5";
replacements["#Noun"] = "Apples";
std::string s = absl::StrReplaceAll(
"$who bought $count #Noun. Thanks $who!",
replacements);
EXPECT_EQ("Bob bought 5 Apples. Thanks Bob!", s);

// A std::vector of std::pair elements can be more efficient.
std::vector<std::pair<const absl::string_view, std::string>> replacements;
replacements.push_back({"&", "&amp;"});
replacements.push_back({"<", "&lt;"});
replacements.push_back({">", "&gt;"});
std::string s = absl::StrReplaceAll("if (ptr < &foo)",
replacements);
EXPECT_EQ("if (ptr &lt; &amp;foo)", s);
```

<a id="sym-2070555"></a>

## absl::StrReplaceAll

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 114 · prototype

```
int absl::StrReplaceAll(std::initializer_list<std::pair<absl::string_view,absl::string_view>> replacements,absl::Nonnull<std::string * > target)
```

Комментарий исходника

```
Overload of `StrReplaceAll()` to replace character sequences within a given
output string *in place* with replacements provided within an initializer
list of key/value pairs, returning the number of substitutions that occurred.

Example:

std::string s = std::string("$who bought $count #Noun. Thanks $who!");
int count;
count = absl::StrReplaceAll({{"$count", absl::StrCat(5)},
{"$who", "Bob"},
{"#Noun", "Apples"}}, &s);
EXPECT_EQ(count, 4);
EXPECT_EQ("Bob bought 5 Apples. Thanks Bob!", s);
```

<a id="sym-2070556"></a>

## absl::StrReplaceAll

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 132 · prototype

```
int absl::StrReplaceAll(const StrToStrMapping & replacements,absl::Nonnull<std::string * > target)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070562)

Комментарий исходника

```
Overload of `StrReplaceAll()` to replace patterns within a given output
string *in place* with replacements provided within a container of key/value
pairs.

Example:

std::string s = std::string("if (ptr < &foo)");
int count = absl::StrReplaceAll({{"&", "&amp;"},
{"<", "&lt;"},
{">", "&gt;"}}, &s);
EXPECT_EQ(count, 2);
EXPECT_EQ("if (ptr &lt; &amp;foo)", s);
```

<a id="sym-2070557"></a>

## absl::strings_internal::ViableSubstitution::ViableSubstitution

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 143 · function

```
absl::strings_internal::ViableSubstitution::ViableSubstitution(absl::string_view old_str,absl::string_view replacement_str,size_t offset_val)
```

AST · строки 143–145

```
145 Инициализирует — : old(old_str), replacement(replacement_str), offset(offset_val)
145 Пустое тело функции.
```

<a id="sym-2070558"></a>

## absl::strings_internal::ViableSubstitution::OccursBefore

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 149 · function

```
bool absl::strings_internal::ViableSubstitution::OccursBefore(const ViableSubstitution & y) const
```

AST · строки 149–152

```
150 Если (offset != y.offset)
150   Возвращает offset < y.offset
151 Возвращает old.size() > y.old.size()
```

<a id="sym-2070559"></a>

## absl::strings_internal::FindSubstitutions

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 160 · function

```
std::vector<ViableSubstitution> absl::strings_internal::FindSubstitutions(absl::string_view s,const StrToStrMapping & replacements)
```

AST · строки 160–187

```
162 Объявляет — std::vector<ViableSubstitution> subs;
163 Вызывает subs.reserve(replacements.size())
165 Перебор — for (const auto& rep : replacements)
166   Объявляет — using std::get;
167   Объявляет — absl::string_view old(get<0>(rep));
169   Объявляет — size_t pos = s.find(old);
170   Если (pos == s.npos)
170     Переходит к следующей итерации — continue;
175   Если (old.empty())
175     Переходит к следующей итерации — continue;
177   Вызывает subs.emplace_back(old, get<1>(rep), pos)
181   Объявляет — size_t index = subs.size();
182   Цикл с условием — while (--index && subs[index - 1].OccursBefore(subs[index]))
183     Вызывает std::swap(subs[index], subs[index - 1])
186 Возвращает subs
```

<a id="sym-2070560"></a>

## absl::strings_internal::ApplySubstitutions

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 189 · prototype

```
int absl::strings_internal::ApplySubstitutions(absl::string_view s,absl::Nonnull<std::vector<ViableSubstitution> * > subs_ptr,absl::Nonnull<std::string * > result_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070561"></a>

## absl::StrReplaceAll

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 196 · function

```
std::string absl::StrReplaceAll(absl::string_view s,const StrToStrMapping & replacements)
```

AST · строки 196–203

```
198 Объявляет — auto subs = strings_internal::FindSubstitutions(s, replacements);
199 Объявляет — std::string result;
200 Вызывает result.reserve(s.size())
201 Вызывает strings_internal::ApplySubstitutions(s, &subs, &result)
202 Возвращает result
```

<a id="sym-2070562"></a>

## absl::StrReplaceAll

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_replace.h, строка 206 · function

```
int absl::StrReplaceAll(const StrToStrMapping & replacements,absl::Nonnull<std::string * > target)
```

AST · строки 206–217

```
208 Объявляет — auto subs = strings_internal::FindSubstitutions(*target, replacements);
209 Если (subs.empty())
209   Возвращает 0
211 Объявляет — std::string result;
212 Вызывает result.reserve(target->size())
213 Объявляет — int substitutions = strings_internal::ApplySubstitutions(*target, &subs, &result);
215 Вызывает target->swap(result)
216 Возвращает substitutions
```

<a id="sym-2070563"></a>

## absl::ByString::ByString

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 126 · prototype

```
absl::ByString::ByString(absl::string_view sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070564"></a>

## absl::ByString::Find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 127 · prototype

```
absl::string_view absl::ByString::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070565"></a>

## absl::ByAsciiWhitespace::Find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 148 · prototype

```
absl::string_view absl::ByAsciiWhitespace::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070566"></a>

## absl::ByChar::ByChar

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 176 · function

```
absl::ByChar::ByChar(char c)
```

AST · строки 176–176

```
176 Инициализирует — : c_(c)
176 Пустое тело функции.
```

<a id="sym-2070567"></a>

## absl::ByChar::Find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 177 · prototype

```
absl::string_view absl::ByChar::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070568"></a>

## absl::ByAnyChar::ByAnyChar

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 202 · prototype

```
absl::ByAnyChar::ByAnyChar(absl::string_view sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070569"></a>

## absl::ByAnyChar::Find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 203 · prototype

```
absl::string_view absl::ByAnyChar::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070570"></a>

## absl::ByLength::ByLength

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 233 · prototype

```
absl::ByLength::ByLength(ptrdiff_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070571"></a>

## absl::ByLength::Find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 234 · prototype

```
absl::string_view absl::ByLength::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070572"></a>

## absl::strings_internal::MaxSplitsImpl::MaxSplitsImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 279 · function

```
absl::strings_internal::MaxSplitsImpl::MaxSplitsImpl(Delimiter delimiter,int limit)
```

AST · строки 279–280

```
280 Инициализирует — : delimiter_(delimiter), limit_(limit), count_(0)
280 Пустое тело функции.
```

<a id="sym-2070573"></a>

## absl::strings_internal::MaxSplitsImpl::Find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 281 · function

```
absl::string_view absl::strings_internal::MaxSplitsImpl::Find(absl::string_view text,size_t pos)
```

AST · строки 281–287

```
282 Если (count_++ == limit_)
283   Возвращает absl::string_view(text.data() + text.size(), 0)
286 Возвращает delimiter_.Find(text, pos)
```

<a id="sym-2070574"></a>

## absl::MaxSplits

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 312 · function

```
strings_internal::MaxSplitsImpl<typename strings_internal::SelectDelimiter<Delimiter>::type> absl::MaxSplits(Delimiter delimiter,int limit)
```

AST · строки 312–317

```
313 Операция — typedef typename strings_internal::SelectDelimiter<Delimiter>::type DelimiterType;
315 Возвращает strings_internal::MaxSplitsImpl<DelimiterType>( DelimiterType(delimiter), limit)
```

<a id="sym-2070575"></a>

## absl::AllowEmpty::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 348 · function

```
bool absl::AllowEmpty::operator ()(absl::string_view) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 348–348

```
348 Возвращает true
```

<a id="sym-2070576"></a>

## absl::SkipEmpty::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 366 · function

```
bool absl::SkipEmpty::operator ()(absl::string_view sp) const
```

AST · строки 366–366

```
366 Возвращает !sp.empty()
```

<a id="sym-2070577"></a>

## absl::SkipWhitespace::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 384 · function

```
bool absl::SkipWhitespace::operator ()(absl::string_view sp) const
```

AST · строки 384–387

```
385 Записывает в sp значение absl::StripAsciiWhitespace(sp)
386 Возвращает !sp.empty()
```

<a id="sym-2070578"></a>

## absl::StrSplit

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 517 · function

```
strings_internal::Splitter<typename strings_internal::SelectDelimiter<Delimiter>::type,AllowEmpty,absl::string_view> absl::StrSplit(strings_internal::ConvertibleToStringView text,Delimiter d)
```

AST · строки 517–523

```
518 Операция — using DelimiterType = typename strings_internal::SelectDelimiter<Delimiter>::type;
520 Возвращает strings_internal::Splitter<DelimiterType, AllowEmpty, absl::string_view>( text.value(), DelimiterType(d), AllowEmpty())
```

<a id="sym-2070579"></a>

## absl::StrSplit

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 530 · function

```
strings_internal::Splitter<typename strings_internal::SelectDelimiter<Delimiter>::type,AllowEmpty,std::string> absl::StrSplit(StringType && text,Delimiter d)
```

AST · строки 530–535

```
531 Операция — using DelimiterType = typename strings_internal::SelectDelimiter<Delimiter>::type;
533 Возвращает strings_internal::Splitter<DelimiterType, AllowEmpty, std::string>( std::move(text), DelimiterType(d), AllowEmpty())
```

<a id="sym-2070580"></a>

## absl::StrSplit

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 541 · function

```
strings_internal::Splitter<typename strings_internal::SelectDelimiter<Delimiter>::type,Predicate,absl::string_view> absl::StrSplit(strings_internal::ConvertibleToStringView text,Delimiter d,Predicate p)
```

AST · строки 541–548

```
543 Операция — using DelimiterType = typename strings_internal::SelectDelimiter<Delimiter>::type;
545 Возвращает strings_internal::Splitter<DelimiterType, Predicate, absl::string_view>( text.value(), DelimiterType(std::move(d)), std::move(p))
```

<a id="sym-2070581"></a>

## absl::StrSplit

Source/ThirdParty/abseil/20240722.0/include/absl/strings/str_split.h, строка 555 · function

```
strings_internal::Splitter<typename strings_internal::SelectDelimiter<Delimiter>::type,Predicate,std::string> absl::StrSplit(StringType && text,Delimiter d,Predicate p)
```

AST · строки 555–560

```
556 Операция — using DelimiterType = typename strings_internal::SelectDelimiter<Delimiter>::type;
558 Возвращает strings_internal::Splitter<DelimiterType, Predicate, std::string>( std::move(text), DelimiterType(d), std::move(p))
```

<a id="sym-2070582"></a>

## absl::string_view::string_view

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 181 · function

```
absl::string_view::string_view()
```

AST · строки 181–181

```
181 Инициализирует — : ptr_(nullptr), length_(0)
181 Пустое тело функции.
```

<a id="sym-2070583"></a>

## absl::string_view::string_view

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 186 · function

```
absl::string_view::string_view(const std::basic_string<char,std::char_traits<char>,Allocator> & str ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 186–193

```
193 Инициализирует — : string_view(str.data(), str.size(), SkipCheckLengthTag{})
193 Пустое тело функции.
```

<a id="sym-2070584"></a>

## absl::string_view::string_view

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 199 · function

```
absl::string_view::string_view(absl::Nonnull<const char * > str)
```

AST · строки 199–201

```
201 Инициализирует — : ptr_(str), length_(str ? StrlenInternal(str) : 0)
201 Пустое тело функции.
```

<a id="sym-2070585"></a>

## absl::string_view::string_view

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 204 · function

```
absl::string_view::string_view(absl::Nullable<const char * > data,size_type len)
```

AST · строки 204–205

```
205 Инициализирует — : ptr_(data), length_(CheckLengthInternal(len))
205 Пустое тело функции.
```

<a id="sym-2070586"></a>

## absl::string_view::begin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 217 · function

```
const_iterator absl::string_view::begin() const
```

AST · строки 217–217

```
217 Возвращает ptr_
```

<a id="sym-2070587"></a>

## absl::string_view::end

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 224 · function

```
const_iterator absl::string_view::end() const
```

AST · строки 224–224

```
224 Возвращает ptr_ + length_
```

<a id="sym-2070588"></a>

## absl::string_view::cbegin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 230 · function

```
const_iterator absl::string_view::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает begin()
```

<a id="sym-2070589"></a>

## absl::string_view::cend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 237 · function

```
const_iterator absl::string_view::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает end()
```

<a id="sym-2070590"></a>

## absl::string_view::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 243 · function

```
const_reverse_iterator absl::string_view::rbegin() const
```

AST · строки 243–245

```
244 Возвращает const_reverse_iterator(end())
```

<a id="sym-2070591"></a>

## absl::string_view::rend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 252 · function

```
const_reverse_iterator absl::string_view::rend() const
```

AST · строки 252–254

```
253 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2070592"></a>

## absl::string_view::crbegin

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 260 · function

```
const_reverse_iterator absl::string_view::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает rbegin()
```

<a id="sym-2070593"></a>

## absl::string_view::crend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 267 · function

```
const_reverse_iterator absl::string_view::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает rend()
```

<a id="sym-2070594"></a>

## absl::string_view::size

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 274 · function

```
size_type absl::string_view::size() const
```

AST · строки 274–274

```
274 Возвращает length_
```

<a id="sym-2070595"></a>

## absl::string_view::length

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 279 · function

```
size_type absl::string_view::length() const
```

Возвращает результат size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает size()
```

<a id="sym-2070596"></a>

## absl::string_view::max_size

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 284 · function

```
size_type absl::string_view::max_size() const
```

AST · строки 284–284

```
284 Возвращает kMaxSize
```

<a id="sym-2070597"></a>

## absl::string_view::empty

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 289 · function

```
bool absl::string_view::empty() const
```

Результат определяет оператор == для левого операнда length_ и правого операнда 0.

AST · строки 289–289

```
289 Возвращает length_ == 0
```

<a id="sym-2070598"></a>

## absl::string_view::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 295 · function

```
const_reference absl::string_view::operator [](size_type i) const
```

AST · строки 295–297

```
296 Возвращает ABSL_HARDENING_ASSERT(i < size()), ptr_[i]
```

<a id="sym-2070599"></a>

## absl::string_view::at

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 304 · function

```
const_reference absl::string_view::at(size_type i) const
```

AST · строки 304–310

```
305 Возвращает ABSL_PREDICT_TRUE(i < size()) ? ptr_[i] : ((void)base_internal::ThrowStdOutOfRange( "absl::string_view::at"), ptr_[i])
```

<a id="sym-2070600"></a>

## absl::string_view::front

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 315 · function

```
const_reference absl::string_view::front() const
```

AST · строки 315–317

```
316 Возвращает ABSL_HARDENING_ASSERT(!empty()), ptr_[0]
```

<a id="sym-2070601"></a>

## absl::string_view::back

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 322 · function

```
const_reference absl::string_view::back() const
```

AST · строки 322–324

```
323 Возвращает ABSL_HARDENING_ASSERT(!empty()), ptr_[size() - 1]
```

<a id="sym-2070602"></a>

## absl::string_view::data

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 333 · function

```
const_pointer absl::string_view::data() const
```

AST · строки 333–333

```
333 Возвращает ptr_
```

<a id="sym-2070603"></a>

## absl::string_view::remove_prefix

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 341 · function

```
void absl::string_view::remove_prefix(size_type n)
```

AST · строки 341–345

```
342 Вызывает ABSL_HARDENING_ASSERT(n <= length_)
343 Обновляет ptr_ операцией += с n
344 Обновляет length_ операцией -= с n
```

<a id="sym-2070604"></a>

## absl::string_view::remove_suffix

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 351 · function

```
void absl::string_view::remove_suffix(size_type n)
```

AST · строки 351–354

```
352 Вызывает ABSL_HARDENING_ASSERT(n <= length_)
353 Обновляет length_ операцией -= с n
```

<a id="sym-2070605"></a>

## absl::string_view::swap

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 359 · function

```
void absl::string_view::swap(string_view & s)
```

AST · строки 359–363

```
360 Объявляет — auto t = *this;
361 Записывает в *this значение s
362 Записывает в s значение t
```

<a id="sym-2070606"></a>

## absl::string_view::operator std::basic_string<char,traits_type,A>

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 369 · function

```
absl::string_view::operator std::basic_string<char,traits_type,A>() const
```

Границы Ctags · строки 369–372

```
370 Если (!data())
370   Возвращает {}
371 Возвращает std::basic_string<char, traits_type, A>(data(), size())
```

<a id="sym-2070607"></a>

## absl::string_view::copy

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 378 · function

```
size_type absl::string_view::copy(char * buf,size_type n,size_type pos=0) const
```

AST · строки 378–388

```
379 Если (ABSL_PREDICT_FALSE(pos > length_))
380   Вызывает base_internal::ThrowStdOutOfRange("absl::string_view::copy")
382 Объявляет — size_type rlen = (std::min)(length_ - pos, n);
383 Если (rlen > 0)
384   Объявляет — const char* start = ptr_ + pos;
385   Вызывает traits_type::copy(buf, start, rlen)
387 Возвращает rlen
```

<a id="sym-2070608"></a>

## absl::string_view::substr

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 396 · function

```
string_view absl::string_view::substr(size_type pos=0,size_type n=npos) const
```

AST · строки 396–402

```
397 Возвращает ABSL_PREDICT_FALSE(pos > length_) ? (base_internal::ThrowStdOutOfRange( "absl::string_view::substr"), string_view()) : string_view(ptr_ + pos, Min(n, length_ - pos))
```

<a id="sym-2070609"></a>

## absl::string_view::compare

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 410 · function

```
int absl::string_view::compare(string_view x) const
```

AST · строки 410–416

```
411 Возвращает CompareImpl(length_, x.length_, Min(length_, x.length_) == 0 ? 0 : ABSL_INTERNAL_STRING_VIEW_MEMCMP( ptr_, x.ptr_, Min(length_, x.length_)))
```

<a id="sym-2070610"></a>

## absl::string_view::compare

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 420 · function

```
int absl::string_view::compare(size_type pos1,size_type count1,string_view v) const
```

AST · строки 420–422

```
421 Возвращает substr(pos1, count1).compare(v)
```

<a id="sym-2070611"></a>

## absl::string_view::compare

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 426 · function

```
int absl::string_view::compare(size_type pos1,size_type count1,string_view v,size_type pos2,size_type count2) const
```

AST · строки 426–429

```
428 Возвращает substr(pos1, count1).compare(v.substr(pos2, count2))
```

<a id="sym-2070612"></a>

## absl::string_view::compare

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 433 · function

```
int absl::string_view::compare(absl::Nonnull<const char * > s) const
```

AST · строки 433–435

```
434 Возвращает compare(string_view(s))
```

<a id="sym-2070613"></a>

## absl::string_view::compare

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 439 · function

```
int absl::string_view::compare(size_type pos1,size_type count1,absl::Nonnull<const char * > s) const
```

AST · строки 439–442

```
441 Возвращает substr(pos1, count1).compare(string_view(s))
```

<a id="sym-2070614"></a>

## absl::string_view::compare

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 446 · function

```
int absl::string_view::compare(size_type pos1,size_type count1,absl::Nonnull<const char * > s,size_type count2) const
```

AST · строки 446–449

```
448 Возвращает substr(pos1, count1).compare(string_view(s, count2))
```

<a id="sym-2070615"></a>

## absl::string_view::find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 458 · prototype

```
size_type absl::string_view::find(string_view s,size_type pos=0) const
```

Комментарий исходника

```
string_view::find()

Finds the first occurrence of the substring `s` within the `string_view`,
returning the position of the first character's match, or `npos` if no
match was found.
```

<a id="sym-2070616"></a>

## absl::string_view::find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 462 · prototype

```
size_type absl::string_view::find(char c,size_type pos=0) const
```

Комментарий исходника

```
Overload of `string_view::find()` for finding the given character `c`
within the `string_view`.
```

<a id="sym-2070617"></a>

## absl::string_view::find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 466 · function

```
size_type absl::string_view::find(absl::Nonnull<const char * > s,size_type pos,size_type count) const
```

AST · строки 466–469

```
468 Возвращает find(string_view(s, count), pos)
```

<a id="sym-2070618"></a>

## absl::string_view::find

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 473 · function

```
size_type absl::string_view::find(absl::Nonnull<const char * > s,size_type pos=0) const
```

AST · строки 473–475

```
474 Возвращает find(string_view(s), pos)
```

<a id="sym-2070619"></a>

## absl::string_view::rfind

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 482 · prototype

```
size_type absl::string_view::rfind(string_view s,size_type pos=npos) const
```

Комментарий исходника

```
string_view::rfind()

Finds the last occurrence of a substring `s` within the `string_view`,
returning the position of the first character's match, or `npos` if no
match was found.
```

<a id="sym-2070620"></a>

## absl::string_view::rfind

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 486 · prototype

```
size_type absl::string_view::rfind(char c,size_type pos=npos) const
```

Комментарий исходника

```
Overload of `string_view::rfind()` for finding the last given character `c`
within the `string_view`.
```

<a id="sym-2070621"></a>

## absl::string_view::rfind

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 490 · function

```
size_type absl::string_view::rfind(absl::Nonnull<const char * > s,size_type pos,size_type count) const
```

AST · строки 490–493

```
492 Возвращает rfind(string_view(s, count), pos)
```

<a id="sym-2070622"></a>

## absl::string_view::rfind

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 497 · function

```
size_type absl::string_view::rfind(absl::Nonnull<const char * > s,size_type pos=npos) const
```

AST · строки 497–499

```
498 Возвращает rfind(string_view(s), pos)
```

<a id="sym-2070623"></a>

## absl::string_view::find_first_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 506 · prototype

```
size_type absl::string_view::find_first_of(string_view s,size_type pos=0) const
```

Комментарий исходника

```
string_view::find_first_of()

Finds the first occurrence of any of the characters in `s` within the
`string_view`, returning the start position of the match, or `npos` if no
match was found.
```

<a id="sym-2070624"></a>

## absl::string_view::find_first_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 510 · function

```
size_type absl::string_view::find_first_of(char c,size_type pos=0) const
```

Возвращает результат find с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–512

```
511 Возвращает find(c, pos)
```

<a id="sym-2070625"></a>

## absl::string_view::find_first_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 516 · function

```
size_type absl::string_view::find_first_of(absl::Nonnull<const char * > s,size_type pos,size_type count) const
```

AST · строки 516–519

```
518 Возвращает find_first_of(string_view(s, count), pos)
```

<a id="sym-2070626"></a>

## absl::string_view::find_first_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 523 · function

```
size_type absl::string_view::find_first_of(absl::Nonnull<const char * > s,size_type pos=0) const
```

AST · строки 523–526

```
525 Возвращает find_first_of(string_view(s), pos)
```

<a id="sym-2070627"></a>

## absl::string_view::find_last_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 533 · prototype

```
size_type absl::string_view::find_last_of(string_view s,size_type pos=npos) const
```

Комментарий исходника

```
string_view::find_last_of()

Finds the last occurrence of any of the characters in `s` within the
`string_view`, returning the start position of the match, or `npos` if no
match was found.
```

<a id="sym-2070628"></a>

## absl::string_view::find_last_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 537 · function

```
size_type absl::string_view::find_last_of(char c,size_type pos=npos) const
```

Возвращает результат rfind с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–539

```
538 Возвращает rfind(c, pos)
```

<a id="sym-2070629"></a>

## absl::string_view::find_last_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 543 · function

```
size_type absl::string_view::find_last_of(absl::Nonnull<const char * > s,size_type pos,size_type count) const
```

AST · строки 543–546

```
545 Возвращает find_last_of(string_view(s, count), pos)
```

<a id="sym-2070630"></a>

## absl::string_view::find_last_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 550 · function

```
size_type absl::string_view::find_last_of(absl::Nonnull<const char * > s,size_type pos=npos) const
```

AST · строки 550–553

```
552 Возвращает find_last_of(string_view(s), pos)
```

<a id="sym-2070631"></a>

## absl::string_view::find_first_not_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 560 · prototype

```
size_type absl::string_view::find_first_not_of(string_view s,size_type pos=0) const
```

Комментарий исходника

```
string_view::find_first_not_of()

Finds the first occurrence of any of the characters not in `s` within the
`string_view`, returning the start position of the first non-match, or
`npos` if no non-match was found.
```

<a id="sym-2070632"></a>

## absl::string_view::find_first_not_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 564 · prototype

```
size_type absl::string_view::find_first_not_of(char c,size_type pos=0) const
```

Комментарий исходника

```
Overload of `string_view::find_first_not_of()` for finding a character
that is not `c` within the `string_view`.
```

<a id="sym-2070633"></a>

## absl::string_view::find_first_not_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 568 · function

```
size_type absl::string_view::find_first_not_of(absl::Nonnull<const char * > s,size_type pos,size_type count) const
```

AST · строки 568–571

```
570 Возвращает find_first_not_of(string_view(s, count), pos)
```

<a id="sym-2070634"></a>

## absl::string_view::find_first_not_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 575 · function

```
size_type absl::string_view::find_first_not_of(absl::Nonnull<const char * > s,size_type pos=0) const
```

AST · строки 575–578

```
577 Возвращает find_first_not_of(string_view(s), pos)
```

<a id="sym-2070635"></a>

## absl::string_view::find_last_not_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 585 · prototype

```
size_type absl::string_view::find_last_not_of(string_view s,size_type pos=npos) const
```

Комментарий исходника

```
string_view::find_last_not_of()

Finds the last occurrence of any of the characters not in `s` within the
`string_view`, returning the start position of the last non-match, or
`npos` if no non-match was found.
```

<a id="sym-2070636"></a>

## absl::string_view::find_last_not_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 590 · prototype

```
size_type absl::string_view::find_last_not_of(char c,size_type pos=npos) const
```

Комментарий исходника

```
Overload of `string_view::find_last_not_of()` for finding a character
that is not `c` within the `string_view`.
```

<a id="sym-2070637"></a>

## absl::string_view::find_last_not_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 594 · function

```
size_type absl::string_view::find_last_not_of(absl::Nonnull<const char * > s,size_type pos,size_type count) const
```

AST · строки 594–597

```
596 Возвращает find_last_not_of(string_view(s, count), pos)
```

<a id="sym-2070638"></a>

## absl::string_view::find_last_not_of

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 601 · function

```
size_type absl::string_view::find_last_not_of(absl::Nonnull<const char * > s,size_type pos=npos) const
```

AST · строки 601–604

```
603 Возвращает find_last_not_of(string_view(s), pos)
```

<a id="sym-2070639"></a>

## absl::string_view::starts_with

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 614 · function

```
bool absl::string_view::starts_with(string_view s) const
```

AST · строки 614–618

```
615 Возвращает s.empty() || (size() >= s.size() && ABSL_INTERNAL_STRING_VIEW_MEMCMP(data(), s.data(), s.size()) == 0)
```

<a id="sym-2070640"></a>

## absl::string_view::starts_with

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 622 · function

```
bool absl::string_view::starts_with(char c) const
```

AST · строки 622–624

```
623 Возвращает !empty() && front() == c
```

<a id="sym-2070641"></a>

## absl::string_view::starts_with

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 628 · function

```
bool absl::string_view::starts_with(const char * s) const
```

AST · строки 628–630

```
629 Возвращает starts_with(string_view(s))
```

<a id="sym-2070642"></a>

## absl::string_view::ends_with

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 639 · function

```
bool absl::string_view::ends_with(string_view s) const
```

AST · строки 639–643

```
640 Возвращает s.empty() || (size() >= s.size() && ABSL_INTERNAL_STRING_VIEW_MEMCMP( data() + (size() - s.size()), s.data(), s.size()) == 0)
```

<a id="sym-2070643"></a>

## absl::string_view::ends_with

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 647 · function

```
bool absl::string_view::ends_with(char c) const
```

AST · строки 647–649

```
648 Возвращает !empty() && back() == c
```

<a id="sym-2070644"></a>

## absl::string_view::ends_with

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 653 · function

```
bool absl::string_view::ends_with(const char * s) const
```

AST · строки 653–655

```
654 Возвращает ends_with(string_view(s))
```

<a id="sym-2070645"></a>

## absl::string_view::string_view

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 662 · function

```
absl::string_view::string_view(absl::Nullable<const char * > data,size_type len,SkipCheckLengthTag)
```

AST · строки 662–664

```
664 Инициализирует — : ptr_(data), length_(len)
664 Пустое тело функции.
```

<a id="sym-2070646"></a>

## absl::string_view::CheckLengthInternal

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 669 · function

```
size_type absl::string_view::CheckLengthInternal(size_type len)
```

AST · строки 669–671

```
670 Возвращает ABSL_HARDENING_ASSERT(len <= kMaxSize), len
```

<a id="sym-2070647"></a>

## absl::string_view::StrlenInternal

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 673 · function

```
size_type absl::string_view::StrlenInternal(absl::Nonnull<const char * > str)
```

AST · строки 673–689

```
674 Ветка препроцессора — #if defined(_MSC_VER) && !defined(__clang__)
676   Объявляет — const char* begin = str;
677   Цикл с условием — while (*str != '\0')
677     Операция — ++str
678   Возвращает str - begin
679   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_strlen) || \
685     Возвращает __builtin_strlen(str)
686     Ветка препроцессора — #else
687       Возвращает str ? strlen(str) : 0
```

<a id="sym-2070648"></a>

## absl::string_view::Min

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 691 · function

```
size_t absl::string_view::Min(size_type length_a,size_type length_b)
```

AST · строки 691–693

```
692 Возвращает length_a < length_b ? length_a : length_b
```

<a id="sym-2070649"></a>

## absl::string_view::CompareImpl

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 695 · function

```
int absl::string_view::CompareImpl(size_type length_a,size_type length_b,int compare_result)
```

AST · строки 695–700

```
697 Возвращает compare_result == 0 ? static_cast<int>(length_a > length_b) - static_cast<int>(length_a < length_b) : (compare_result < 0 ? -1 : 1)
```

<a id="sym-2070650"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 709 · function

```
bool absl::operator ==(string_view x,string_view y)
```

AST · строки 709–713

```
710 Возвращает x.size() == y.size() && (x.empty() || ABSL_INTERNAL_STRING_VIEW_MEMCMP(x.data(), y.data(), x.size()) == 0)
```

<a id="sym-2070651"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 715 · function

```
bool absl::operator !=(string_view x,string_view y)
```

AST · строки 715–717

```
716 Возвращает !(x == y)
```

<a id="sym-2070652"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 719 · function

```
bool absl::operator <(string_view x,string_view y)
```

AST · строки 719–721

```
720 Возвращает x.compare(y) < 0
```

<a id="sym-2070653"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 723 · function

```
bool absl::operator >(string_view x,string_view y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 723–725

```
724 Возвращает y < x
```

<a id="sym-2070654"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 727 · function

```
bool absl::operator <=(string_view x,string_view y)
```

AST · строки 727–729

```
728 Возвращает !(y < x)
```

<a id="sym-2070655"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 731 · function

```
bool absl::operator >=(string_view x,string_view y)
```

AST · строки 731–733

```
732 Возвращает !(x < y)
```

<a id="sym-2070656"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 736 · prototype

```
std::ostream & absl::operator <<(std::ostream & o,string_view piece)
```

Комментарий исходника

```
IO Insertion Operator
```

<a id="sym-2070657"></a>

## absl::ClippedSubstr

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 752 · function

```
ABSL_NAMESPACE_BEGIN string_view absl::ClippedSubstr(string_view s,size_t pos,size_t n=string_view::npos)
```

AST · строки 752–756

```
754 Записывает в pos значение (std::min)(pos, static_cast<size_t>(s.size()))
755 Возвращает s.substr(pos, n)
```

<a id="sym-2070658"></a>

## absl::NullSafeStringView

Source/ThirdParty/abseil/20240722.0/include/absl/strings/string_view.h, строка 763 · function

```
string_view absl::NullSafeStringView(absl::Nullable<const char * > p)
```

AST · строки 763–765

```
764 Возвращает p ? string_view(p) : string_view()
```

<a id="sym-2070659"></a>

## absl::ConsumePrefix

Source/ThirdParty/abseil/20240722.0/include/absl/strings/strip.h, строка 47 · function

```
ABSL_NAMESPACE_BEGIN bool absl::ConsumePrefix(absl::Nonnull<absl::string_view * > str,absl::string_view expected)
```

AST · строки 47–52

```
49 Если (!absl::StartsWith(*str, expected))
49   Возвращает false
50 Вызывает str->remove_prefix(expected.size())
51 Возвращает true
```

<a id="sym-2070660"></a>

## absl::ConsumeSuffix

Source/ThirdParty/abseil/20240722.0/include/absl/strings/strip.h, строка 64 · function

```
bool absl::ConsumeSuffix(absl::Nonnull<absl::string_view * > str,absl::string_view expected)
```

AST · строки 64–69

```
66 Если (!absl::EndsWith(*str, expected))
66   Возвращает false
67 Вызывает str->remove_suffix(expected.size())
68 Возвращает true
```

<a id="sym-2070661"></a>

## absl::StripPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/strings/strip.h, строка 76 · function

```
ABSL_MUST_USE_RESULT absl::string_view absl::StripPrefix(absl::string_view str,absl::string_view prefix)
```

Границы Ctags · строки 76–80

```
78 Если (absl::StartsWith(str, prefix))
78   Вызывает str.remove_prefix(prefix.size())
79 Возвращает str
```

<a id="sym-2070662"></a>

## absl::StripSuffix

Source/ThirdParty/abseil/20240722.0/include/absl/strings/strip.h, строка 87 · function

```
ABSL_MUST_USE_RESULT absl::string_view absl::StripSuffix(absl::string_view str,absl::string_view suffix)
```

Границы Ctags · строки 87–91

```
89 Если (absl::EndsWith(str, suffix))
89   Вызывает str.remove_suffix(suffix.size())
90 Возвращает str
```

<a id="sym-2070663"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 109 · function

```
absl::substitute_internal::Arg::Arg(absl::Nullable<const char * > value)
```

AST · строки 109–110

```
110 Инициализирует — : piece_(absl::NullSafeStringView(value))
110 Пустое тело функции.
```

<a id="sym-2070664"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 112 · function

```
absl::substitute_internal::Arg::Arg(const std::basic_string<char,std::char_traits<char>,Allocator> & value)
```

AST · строки 112–115

```
115 Инициализирует — : piece_(value)
115 Пустое тело функции.
```

<a id="sym-2070665"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 116 · function

```
absl::substitute_internal::Arg::Arg(absl::string_view value)
```

AST · строки 116–117

```
117 Инициализирует — : piece_(value)
117 Пустое тело функции.
```

<a id="sym-2070666"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 126 · function

```
absl::substitute_internal::Arg::Arg(char value)
```

AST · строки 126–129

```
127 Инициализирует — : piece_(scratch_, 1)
128 Записывает в scratch_[0] значение value
```

<a id="sym-2070667"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 130 · function

```
absl::substitute_internal::Arg::Arg(short value)
```

AST · строки 130–134

```
131 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
134 Пустое тело функции.
```

<a id="sym-2070668"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 135 · function

```
absl::substitute_internal::Arg::Arg(unsigned short value)
```

AST · строки 135–139

```
136 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
139 Пустое тело функции.
```

<a id="sym-2070669"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 140 · function

```
absl::substitute_internal::Arg::Arg(int value)
```

AST · строки 140–144

```
141 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
144 Пустое тело функции.
```

<a id="sym-2070670"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 145 · function

```
absl::substitute_internal::Arg::Arg(unsigned int value)
```

AST · строки 145–149

```
146 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
149 Пустое тело функции.
```

<a id="sym-2070671"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 150 · function

```
absl::substitute_internal::Arg::Arg(long value)
```

AST · строки 150–154

```
151 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
154 Пустое тело функции.
```

<a id="sym-2070672"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 155 · function

```
absl::substitute_internal::Arg::Arg(unsigned long value)
```

AST · строки 155–159

```
156 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
159 Пустое тело функции.
```

<a id="sym-2070673"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 160 · function

```
absl::substitute_internal::Arg::Arg(long long value)
```

AST · строки 160–164

```
161 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
164 Пустое тело функции.
```

<a id="sym-2070674"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 165 · function

```
absl::substitute_internal::Arg::Arg(unsigned long long value)
```

AST · строки 165–169

```
166 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
169 Пустое тело функции.
```

<a id="sym-2070675"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 170 · function

```
absl::substitute_internal::Arg::Arg(float value)
```

AST · строки 170–172

```
171 Инициализирует — : piece_(scratch_, numbers_internal::SixDigitsToBuffer(value, scratch_))
171 Пустое тело функции.
```

<a id="sym-2070676"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 173 · function

```
absl::substitute_internal::Arg::Arg(double value)
```

AST · строки 173–175

```
174 Инициализирует — : piece_(scratch_, numbers_internal::SixDigitsToBuffer(value, scratch_))
174 Пустое тело функции.
```

<a id="sym-2070677"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 176 · function

```
absl::substitute_internal::Arg::Arg(bool value)
```

AST · строки 176–177

```
177 Инициализирует — : piece_(value ? "true" : "false")
177 Пустое тело функции.
```

<a id="sym-2070678"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 181 · function

```
absl::substitute_internal::Arg::Arg(const T & v,strings_internal::StringifySink && sink={})
```

AST · строки 181–183

```
183 Инициализирует — : piece_(strings_internal::ExtractStringification(sink, v))
183 Пустое тело функции.
```

<a id="sym-2070679"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 185 · prototype

```
absl::substitute_internal::Arg::Arg(Hex hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070680"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 186 · prototype

```
absl::substitute_internal::Arg::Arg(Dec dec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070681"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 196 · function

```
absl::substitute_internal::Arg::Arg(T value)
```

AST · строки 196–197

```
197 Инициализирует — : Arg(static_cast<bool>(value))
197 Пустое тело функции.
```

<a id="sym-2070682"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 201 · prototype

```
absl::substitute_internal::Arg::Arg(absl::Nullable<const void * > value)
```

Комментарий исходника

```
`void*` values, with the exception of `char*`, are printed as
"0x<hex value>". However, in the case of `nullptr`, "NULL" is printed.
```

<a id="sym-2070683"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 213 · prototype

```
absl::substitute_internal::Arg::Arg(const Arg &)
```

Явное объявление · строки 213–213

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070684"></a>

## absl::substitute_internal::Arg::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 214 · prototype

```
Arg & absl::substitute_internal::Arg::operator =(const Arg &)
```

Явное объявление · строки 214–214

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070685"></a>

## absl::substitute_internal::Arg::piece

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 216 · function

```
absl::string_view absl::substitute_internal::Arg::piece() const
```

AST · строки 216–216

```
216 Возвращает piece_
```

<a id="sym-2070686"></a>

## absl::substitute_internal::SubstituteAndAppendArray

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 225 · prototype

```
void absl::substitute_internal::SubstituteAndAppendArray(absl::Nonnull<std::string * > output,absl::string_view format,absl::Nullable<const absl::string_view * > args_array,size_t num_args)
```

Комментарий исходника

```
Internal helper function. Don't call this from outside this implementation.
This interface may change without notice.
```

<a id="sym-2070687"></a>

## absl::substitute_internal::CalculateOneBit

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 230 · function

```
int absl::substitute_internal::CalculateOneBit(absl::Nonnull<const char * > format)
```

AST · строки 230–237

```
235 Возвращает (*format < '0' || *format > '9') ? (*format == '$' ? 0 : -1) : (1 << (*format - '0'))
```

<a id="sym-2070688"></a>

## absl::substitute_internal::SkipNumber

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 239 · function

```
const char * absl::substitute_internal::SkipNumber(absl::Nonnull<const char * > format)
```

AST · строки 239–241

```
240 Возвращает !*format ? format : (format + 1)
```

<a id="sym-2070689"></a>

## absl::substitute_internal::PlaceholderBitmask

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 243 · function

```
int absl::substitute_internal::PlaceholderBitmask(absl::Nonnull<const char * > format)
```

AST · строки 243–249

```
244 Возвращает !*format ? 0 : *format != '$' ? PlaceholderBitmask(format + 1) : (CalculateOneBit(format + 1) | PlaceholderBitmask(SkipNumber(format + 1)))
```

<a id="sym-2070690"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 276 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format)
```

Передаёт управление substitute_internal::SubstituteAndAppendArray с аргументами output, format, nullptr, 0. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, nullptr, 0)
```

<a id="sym-2070691"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 281 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0)
```

AST · строки 281–287

```
284 Объявляет — const absl::string_view args[] = {a0.piece()};
285 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070692"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 289 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1)
```

AST · строки 289–296

```
293 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece()};
294 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070693"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 298 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2)
```

AST · строки 298–306

```
303 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece()};
304 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070694"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 308 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3)
```

AST · строки 308–318

```
314 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece()};
316 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070695"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 320 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4)
```

AST · строки 320–331

```
327 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece()};
329 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070696"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 333 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5)
```

AST · строки 333–342

```
338 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece()};
340 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070697"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 344 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6)
```

AST · строки 344–355

```
350 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece(), a6.piece()};
353 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070698"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 357 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7)
```

AST · строки 357–368

```
363 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece(), a6.piece(), a7.piece()};
366 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070699"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 370 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8)
```

AST · строки 370–382

```
377 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece(), a6.piece(), a7.piece(), a8.piece()};
380 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070700"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 384 · function

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8,const substitute_internal::Arg & a9)
```

AST · строки 384–396

```
391 Объявляет — const absl::string_view args[] = { a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece(), a6.piece(), a7.piece(), a8.piece(), a9.piece()};
394 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2070701"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 401 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format)
```

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

Комментарий исходника

```
This body of functions catches cases where the number of placeholders
doesn't match the number of data arguments.
```

<a id="sym-2070702"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 409 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070703"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 418 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070704"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 428 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070705"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 439 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070706"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 451 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070707"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 464 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070708"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 475 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070709"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 487 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070710"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 499 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070711"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 512 · prototype

```
void absl::SubstituteAndAppend(absl::Nonnull<std::string * > output,absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8,const substitute_internal::Arg & a9)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-2071.md#sym-2070712) · [строка 551](symbols-2071.md#sym-2070713) · [строка 559](symbols-2071.md#sym-2070714) · [строка 567](symbols-2071.md#sym-2070715)

<a id="sym-2070712"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 542 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format)
```

Границы Ctags · строки 542–546

```
543 Объявляет — std::string result;
544 Вызывает SubstituteAndAppend(&result, format)
545 Возвращает result
```

<a id="sym-2070713"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 548 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0)
```

Границы Ctags · строки 548–553

```
550 Объявляет — std::string result;
551 Вызывает SubstituteAndAppend(&result, format, a0)
552 Возвращает result
```

<a id="sym-2070714"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 555 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1)
```

Границы Ctags · строки 555–561

```
558 Объявляет — std::string result;
559 Вызывает SubstituteAndAppend(&result, format, a0, a1)
560 Возвращает result
```

<a id="sym-2070715"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 563 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2)
```

Границы Ctags · строки 563–569

```
566 Объявляет — std::string result;
567 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2)
568 Возвращает result
```

<a id="sym-2070716"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 571 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3)
```

Границы Ctags · строки 571–578

```
575 Объявляет — std::string result;
576 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3)
577 Возвращает result
```

<a id="sym-2070717"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 580 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4)
```

Границы Ctags · строки 580–587

```
584 Объявляет — std::string result;
585 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4)
586 Возвращает result
```

<a id="sym-2070718"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 589 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5)
```

Границы Ctags · строки 589–597

```
594 Объявляет — std::string result;
595 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5)
596 Возвращает result
```

<a id="sym-2070719"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 599 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6)
```

Границы Ctags · строки 599–607

```
604 Объявляет — std::string result;
605 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5, a6)
606 Возвращает result
```

<a id="sym-2070720"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 609 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7)
```

Границы Ctags · строки 609–618

```
615 Объявляет — std::string result;
616 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5, a6, a7)
617 Возвращает result
```

<a id="sym-2070721"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 620 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8)
```

Границы Ctags · строки 620–629

```
626 Объявляет — std::string result;
627 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5, a6, a7, a8)
628 Возвращает result
```

<a id="sym-2070722"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 631 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8,const substitute_internal::Arg & a9)
```

Границы Ctags · строки 631–641

```
638 Объявляет — std::string result;
639 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9)
640 Возвращает result
```

<a id="sym-2070723"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 646 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format)
```

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

Комментарий исходника

```
This body of functions catches cases where the number of placeholders
doesn't match the number of data arguments.
```

<a id="sym-2070724"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 652 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070725"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 660 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070726"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 669 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070727"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 679 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070728"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 690 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070729"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 702 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070730"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 715 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070731"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 726 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070732"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 738 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070733"></a>

## absl::Substitute

Source/ThirdParty/abseil/20240722.0/include/absl/strings/substitute.h, строка 750 · prototype

```
std::string absl::Substitute(absl::Nonnull<const char * > format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8,const substitute_internal::Arg & a9)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2065.md#sym-2064960)

<a id="sym-2070734"></a>

## absl::Barrier::Barrier

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/barrier.h, строка 53 · function

```
absl::Barrier::Barrier(int num_threads)
```

AST · строки 53–54

```
54 Инициализирует — : num_to_block_(num_threads), num_to_exit_(num_threads)
54 Пустое тело функции.
```

<a id="sym-2070735"></a>

## absl::Barrier::Barrier

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/barrier.h, строка 56 · prototype

```
absl::Barrier::Barrier(const Barrier &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070736"></a>

## absl::Barrier::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/barrier.h, строка 57 · prototype

```
Barrier & absl::Barrier::operator =(const Barrier &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070737"></a>

## absl::Barrier::Block

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/barrier.h, строка 69 · prototype

```
bool absl::Barrier::Block()
```

Комментарий исходника

```
Barrier::Block()

Blocks the current thread, and returns only when the `num_threads`
threshold of threads utilizing this barrier has been reached. `Block()`
returns `true` for precisely one caller, which may then destroy the
barrier.

Memory ordering: For any threads X and Y, any action taken by X
before X calls `Block()` will be visible to Y after Y returns from
`Block()`.
```

<a id="sym-2070738"></a>

## absl::Barrier::ABSL_GUARDED_BY

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/barrier.h, строка 73 · prototype

```
int num_to_block_ absl::Barrier::ABSL_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2070739"></a>

## absl::Barrier::ABSL_GUARDED_BY

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/barrier.h, строка 74 · prototype

```
int num_to_exit_ absl::Barrier::ABSL_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2070740"></a>

## absl::BlockingCounter::BlockingCounter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/blocking_counter.h, строка 65 · prototype

```
absl::BlockingCounter::BlockingCounter(int initial_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070741"></a>

## absl::BlockingCounter::BlockingCounter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/blocking_counter.h, строка 67 · prototype

```
absl::BlockingCounter::BlockingCounter(const BlockingCounter &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070742"></a>

## absl::BlockingCounter::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/blocking_counter.h, строка 68 · prototype

```
BlockingCounter & absl::BlockingCounter::operator =(const BlockingCounter &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070743"></a>

## absl::BlockingCounter::DecrementCount

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/blocking_counter.h, строка 78 · prototype

```
bool absl::BlockingCounter::DecrementCount()
```

Комментарий исходника

```
BlockingCounter::DecrementCount()

Decrements the counter's "count" by one, and return "count == 0". This
function requires that "count != 0" when it is called.

Memory ordering: For any threads X and Y, any action taken by X
before it calls `DecrementCount()` is visible to thread Y after
Y's call to `DecrementCount()`, provided Y's call returns `true`.
```

<a id="sym-2070744"></a>

## absl::BlockingCounter::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/blocking_counter.h, строка 89 · prototype

```
void absl::BlockingCounter::Wait()
```

Комментарий исходника

```
BlockingCounter::Wait()

Blocks until the counter reaches zero. This function may be called at most
once. On return, `DecrementCount()` will have been called "initial_count"
times and the blocking counter may be destroyed.

Memory ordering: For any threads X and Y, any action taken by X
before X calls `DecrementCount()` is visible to Y after Y returns
from `Wait()`.
```

<a id="sym-2070745"></a>

## absl::BlockingCounter::ABSL_GUARDED_BY

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/blocking_counter.h, строка 94 · prototype

```
int num_waiting_ absl::BlockingCounter::ABSL_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2070746"></a>

## absl::BlockingCounter::ABSL_GUARDED_BY

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/blocking_counter.h, строка 95 · prototype

```
bool done_ absl::BlockingCounter::ABSL_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2070747"></a>

## absl::synchronization_internal::CreateThreadIdentity

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/create_thread_identity.h, строка 37 · prototype

```
base_internal::ThreadIdentity * absl::synchronization_internal::CreateThreadIdentity()
```

Комментарий исходника

```
Allocates and attaches a ThreadIdentity object for the calling thread.
For private use only.
```

<a id="sym-2070748"></a>

## absl::synchronization_internal::GetOrCreateCurrentThreadIdentity

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/create_thread_identity.h, строка 43 · function

```
base_internal::ThreadIdentity * absl::synchronization_internal::GetOrCreateCurrentThreadIdentity()
```

AST · строки 43–50

```
44 Объявляет — base_internal::ThreadIdentity* identity = base_internal::CurrentThreadIdentityIfPresent();
46 Если (ABSL_PREDICT_FALSE(identity == nullptr))
47   Возвращает CreateThreadIdentity()
49 Возвращает identity
```

<a id="sym-2070749"></a>

## absl::synchronization_internal::FutexImpl::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex.h, строка 101 · function

```
int absl::synchronization_internal::FutexImpl::Wait(std::atomic<int32_t> * v,int32_t val)
```

Возвращает результат WaitAbsoluteTimeout с аргументами v, val, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает WaitAbsoluteTimeout(v, val, nullptr)
```

<a id="sym-2070750"></a>

## absl::synchronization_internal::FutexImpl::WaitAbsoluteTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex.h, строка 107 · function

```
int absl::synchronization_internal::FutexImpl::WaitAbsoluteTimeout(std::atomic<int32_t> * v,int32_t val,const struct timespec * abs_timeout)
```

AST · строки 107–120

```
109 Объявляет — FutexTimespec ts;
112 Объявляет — auto err = syscall( SYS_futex, reinterpret_cast<int32_t*>(v), FUTEX_WAIT_BITSET | FUTEX_PRIVATE_FLAG | FUTEX_CLOCK_REALTIME, val, ToFutexTimespec(abs_timeout, &ts), nullptr, FUTEX_BITSET_MATCH_ANY);
116 Если (err != 0)
117   Возвращает -errno
119 Возвращает 0
```

<a id="sym-2070751"></a>

## absl::synchronization_internal::FutexImpl::WaitRelativeTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex.h, строка 124 · function

```
int absl::synchronization_internal::FutexImpl::WaitRelativeTimeout(std::atomic<int32_t> * v,int32_t val,const struct timespec * rel_timeout)
```

AST · строки 124–136

```
126 Объявляет — FutexTimespec ts;
129 Объявляет — auto err = syscall(SYS_futex, reinterpret_cast<int32_t*>(v), FUTEX_PRIVATE_FLAG, val, ToFutexTimespec(rel_timeout, &ts));
132 Если (err != 0)
133   Возвращает -errno
135 Возвращает 0
```

<a id="sym-2070752"></a>

## absl::synchronization_internal::FutexImpl::Wake

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex.h, строка 139 · function

```
int absl::synchronization_internal::FutexImpl::Wake(std::atomic<int32_t> * v,int32_t count)
```

AST · строки 139–146

```
140 Объявляет — auto err = syscall(SYS_futex, reinterpret_cast<int32_t*>(v), FUTEX_WAKE | FUTEX_PRIVATE_FLAG, count);
142 Если (ABSL_PREDICT_FALSE(err < 0))
143   Возвращает -errno
145 Возвращает 0
```

<a id="sym-2070753"></a>

## absl::synchronization_internal::FutexImpl::ToFutexTimespec

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex.h, строка 149 · function

```
FutexTimespec * absl::synchronization_internal::FutexImpl::ToFutexTimespec(const struct timespec * userspace_ts,FutexTimespec * futex_ts)
```

AST · строки 149–166

```
151 Если (userspace_ts == nullptr)
152   Возвращает nullptr
155 Операция — using FutexSeconds = decltype(futex_ts->tv_sec);
156 Операция — using FutexNanoseconds = decltype(futex_ts->tv_nsec);
158 Объявляет — constexpr auto kMaxSeconds{(std::numeric_limits<FutexSeconds>::max)()};
159 Если (userspace_ts->tv_sec > kMaxSeconds)
160   Записывает в futex_ts->tv_sec значение kMaxSeconds
161 Иначе
162   Записывает в futex_ts->tv_sec значение static_cast<FutexSeconds>(userspace_ts->tv_sec)
164 Записывает в futex_ts->tv_nsec значение static_cast<FutexNanoseconds>(userspace_ts->tv_nsec)
165 Возвращает futex_ts
```

<a id="sym-2070754"></a>

## absl::synchronization_internal::FutexWaiter::FutexWaiter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex_waiter.h, строка 37 · function

```
absl::synchronization_internal::FutexWaiter::FutexWaiter()
```

AST · строки 37–37

```
37 Инициализирует — : futex_(0)
37 Пустое тело функции.
```

<a id="sym-2070755"></a>

## absl::synchronization_internal::FutexWaiter::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex_waiter.h, строка 39 · prototype

```
bool absl::synchronization_internal::FutexWaiter::Wait(KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070756"></a>

## absl::synchronization_internal::FutexWaiter::Post

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex_waiter.h, строка 40 · prototype

```
void absl::synchronization_internal::FutexWaiter::Post()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070757"></a>

## absl::synchronization_internal::FutexWaiter::Poke

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex_waiter.h, строка 41 · prototype

```
void absl::synchronization_internal::FutexWaiter::Poke()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070758"></a>

## absl::synchronization_internal::FutexWaiter::WaitUntil

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/futex_waiter.h, строка 48 · prototype

```
int absl::synchronization_internal::FutexWaiter::WaitUntil(std::atomic<int32_t> * v,int32_t val,KernelTimeout t)
```

Комментарий исходника

```
Atomically check that `*v == val`, and if it is, then sleep until the
timeout `t` has been reached, or until woken by `Wake()`.
```

<a id="sym-2070759"></a>

## absl::synchronization_internal::GraphId::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 53 · function

```
bool absl::synchronization_internal::GraphId::operator ==(const GraphId & x) const
```

Результат определяет оператор == для левого операнда handle и правого операнда x.handle.

AST · строки 53–53

```
53 Возвращает handle == x.handle
```

<a id="sym-2070760"></a>

## absl::synchronization_internal::GraphId::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 54 · function

```
bool absl::synchronization_internal::GraphId::operator !=(const GraphId & x) const
```

Результат определяет оператор != для левого операнда handle и правого операнда x.handle.

AST · строки 54–54

```
54 Возвращает handle != x.handle
```

<a id="sym-2070761"></a>

## absl::synchronization_internal::InvalidGraphId

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 58 · function

```
GraphId absl::synchronization_internal::InvalidGraphId()
```

AST · строки 58–60

```
59 Возвращает GraphId{0}
```

<a id="sym-2070762"></a>

## absl::synchronization_internal::GraphCycles::GraphCycles

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 64 · prototype

```
absl::synchronization_internal::GraphCycles::GraphCycles()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070763"></a>

## absl::synchronization_internal::GraphCycles::~GraphCycles

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 65 · prototype

```
absl::synchronization_internal::GraphCycles::~GraphCycles()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070764"></a>

## absl::synchronization_internal::GraphCycles::GetId

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 70 · prototype

```
GraphId absl::synchronization_internal::GraphCycles::GetId(void * ptr)
```

Комментарий исходника

```
Return the id to use for ptr, assigning one if necessary.
Subsequent calls with the same ptr value will return the same id
until Remove().
```

<a id="sym-2070765"></a>

## absl::synchronization_internal::GraphCycles::RemoveNode

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 74 · prototype

```
void absl::synchronization_internal::GraphCycles::RemoveNode(void * ptr)
```

Комментарий исходника

```
Remove "ptr" from the graph.  Its corresponding node and all
edges to and from it are removed.
```

<a id="sym-2070766"></a>

## absl::synchronization_internal::GraphCycles::Ptr

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 78 · prototype

```
void * absl::synchronization_internal::GraphCycles::Ptr(GraphId id)
```

Комментарий исходника

```
Return the pointer associated with id, or nullptr if id is not
currently in the graph.
```

<a id="sym-2070767"></a>

## absl::synchronization_internal::GraphCycles::InsertEdge

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 83 · prototype

```
bool absl::synchronization_internal::GraphCycles::InsertEdge(GraphId source_node,GraphId dest_node)
```

Комментарий исходника

```
Attempt to insert an edge from source_node to dest_node.  If the
edge would introduce a cycle, return false without making any
changes. Otherwise add the edge and return true.
```

<a id="sym-2070768"></a>

## absl::synchronization_internal::GraphCycles::RemoveEdge

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 86 · prototype

```
void absl::synchronization_internal::GraphCycles::RemoveEdge(GraphId source_node,GraphId dest_node)
```

Комментарий исходника

```
Remove any edge that exists from source_node to dest_node.
```

<a id="sym-2070769"></a>

## absl::synchronization_internal::GraphCycles::HasNode

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 89 · prototype

```
bool absl::synchronization_internal::GraphCycles::HasNode(GraphId node)
```

Комментарий исходника

```
Return whether node exists in the graph.
```

<a id="sym-2070770"></a>

## absl::synchronization_internal::GraphCycles::HasEdge

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 92 · prototype

```
bool absl::synchronization_internal::GraphCycles::HasEdge(GraphId source_node,GraphId dest_node) const
```

Комментарий исходника

```
Return whether there is an edge directly from source_node to dest_node.
```

<a id="sym-2070771"></a>

## absl::synchronization_internal::GraphCycles::IsReachable

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 96 · prototype

```
bool absl::synchronization_internal::GraphCycles::IsReachable(GraphId source_node,GraphId dest_node) const
```

Комментарий исходника

```
Return whether dest_node is reachable from source_node
by following edges.
```

<a id="sym-2070772"></a>

## absl::synchronization_internal::GraphCycles::FindPath

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 110 · prototype

```
int absl::synchronization_internal::GraphCycles::FindPath(GraphId source,GraphId dest,int max_path_len,GraphId path[]) const
```

Комментарий исходника

```
Find a path from "source" to "dest".  If such a path exists,
place the nodes on the path in the array path[], and return
the number of nodes on the path.  If the path is longer than
max_path_len nodes, only the first max_path_len nodes are placed
in path[].  The client should compare the return value with
max_path_len" to see when this occurs.  If no path exists, return
0.  Any valid path stored in path[] will start with "source" and
end with "dest".  There is no guarantee that the path is the
shortest, but no node will appear twice in the path, except the
source and destination node if they are identical; therefore, the
return value is at most one greater than the number of nodes in
the graph.
```

<a id="sym-2070773"></a>

## absl::synchronization_internal::GraphCycles::UpdateStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 118 · prototype

```
void absl::synchronization_internal::GraphCycles::UpdateStackTrace(GraphId id,int priority,int (* get_stack_trace)(void **,int))
```

Комментарий исходника

```
Update the stack trace recorded for id with the current stack
trace if the last time it was updated had a smaller priority
than the priority passed on this call.

*get_stack_trace is called to get the stack trace.
```

<a id="sym-2070774"></a>

## absl::synchronization_internal::GraphCycles::GetStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 123 · prototype

```
int absl::synchronization_internal::GraphCycles::GetStackTrace(GraphId id,void *** ptr)
```

Комментарий исходника

```
Set *ptr to the beginning of the array that holds the recorded
stack trace for id and return the depth of the stack trace.
```

<a id="sym-2070775"></a>

## absl::synchronization_internal::GraphCycles::CheckInvariants

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 127 · prototype

```
bool absl::synchronization_internal::GraphCycles::CheckInvariants() const
```

Комментарий исходника

```
Check internal invariants. Crashes on failure, returns true on success.
Expensive: should only be called from graphcycles_test.cc.
```

<a id="sym-2070776"></a>

## absl::synchronization_internal::GraphCycles::TestOnlyAddNodes

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 132 · prototype

```
void absl::synchronization_internal::GraphCycles::TestOnlyAddNodes(uint32_t n)
```

Комментарий исходника

```
Test-only method to add more nodes. The nodes will not be valid, and this
method should only be used to test the behavior of the graph when it is
very full.
```

<a id="sym-2070777"></a>

## absl::synchronization_internal::GraphCycles::GraphCycles

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 138 · prototype

```
absl::synchronization_internal::GraphCycles::GraphCycles(const GraphCycles &)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070778"></a>

## absl::synchronization_internal::GraphCycles::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/graphcycles.h, строка 139 · prototype

```
GraphCycles & absl::synchronization_internal::GraphCycles::operator =(const GraphCycles &)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070779"></a>

## absl::synchronization_internal::KernelTimeout::KernelTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 45 · prototype

```
absl::synchronization_internal::KernelTimeout::KernelTimeout(absl::Time t)
```

Комментарий исходника

```
Construct an absolute timeout that should expire at `t`.
```

<a id="sym-2070780"></a>

## absl::synchronization_internal::KernelTimeout::KernelTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 48 · prototype

```
absl::synchronization_internal::KernelTimeout::KernelTimeout(absl::Duration d)
```

Комментарий исходника

```
Construct a relative timeout that should expire after `d`.
```

<a id="sym-2070781"></a>

## absl::synchronization_internal::KernelTimeout::KernelTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 51 · function

```
absl::synchronization_internal::KernelTimeout::KernelTimeout()
```

AST · строки 51–51

```
51 Инициализирует — : rep_(kNoTimeout)
51 Пустое тело функции.
```

<a id="sym-2070782"></a>

## absl::synchronization_internal::KernelTimeout::Never

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 55 · function

```
KernelTimeout absl::synchronization_internal::KernelTimeout::Never()
```

Возвращает результат KernelTimeout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает KernelTimeout()
```

<a id="sym-2070783"></a>

## absl::synchronization_internal::KernelTimeout::has_timeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 59 · function

```
bool absl::synchronization_internal::KernelTimeout::has_timeout() const
```

Результат определяет оператор != для левого операнда rep_ и правого операнда kNoTimeout.

AST · строки 59–59

```
59 Возвращает rep_ != kNoTimeout
```

<a id="sym-2070784"></a>

## absl::synchronization_internal::KernelTimeout::is_absolute_timeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 64 · function

```
bool absl::synchronization_internal::KernelTimeout::is_absolute_timeout() const
```

AST · строки 64–64

```
64 Возвращает (rep_ & 1) == 0
```

<a id="sym-2070785"></a>

## absl::synchronization_internal::KernelTimeout::is_relative_timeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 69 · function

```
bool absl::synchronization_internal::KernelTimeout::is_relative_timeout() const
```

AST · строки 69–69

```
69 Возвращает (rep_ & 1) == 1
```

<a id="sym-2070786"></a>

## absl::synchronization_internal::KernelTimeout::MakeAbsTimespec

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 75 · prototype

```
struct:timespec absl::synchronization_internal::KernelTimeout::MakeAbsTimespec() const
```

Комментарий исходника

```
Convert to `struct timespec` for interfaces that expect an absolute
timeout. If !has_timeout() or is_relative_timeout(), attempts to convert to
a reasonable absolute timeout, but callers should to test has_timeout() and
is_relative_timeout() and prefer to use a more appropriate interface.
```

<a id="sym-2070787"></a>

## absl::synchronization_internal::KernelTimeout::MakeRelativeTimespec

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 83 · prototype

```
struct:timespec absl::synchronization_internal::KernelTimeout::MakeRelativeTimespec() const
```

Комментарий исходника

```
Convert to `struct timespec` for interfaces that expect a relative
timeout. If !has_timeout() or is_absolute_timeout(), attempts to convert to
a reasonable relative timeout, but callers should to test has_timeout() and
is_absolute_timeout() and prefer to use a more appropriate interface. Since
the return value is a relative duration, it should be recomputed by calling
this method in the case of a spurious wakeup.
```

<a id="sym-2070788"></a>

## absl::synchronization_internal::KernelTimeout::MakeClockAbsoluteTimespec

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 94 · prototype

```
struct:timespec absl::synchronization_internal::KernelTimeout::MakeClockAbsoluteTimespec(clockid_t c) const
```

Комментарий исходника

```
Convert to `struct timespec` for interfaces that expect an absolute timeout
on a specific clock `c`. This is similar to `MakeAbsTimespec()`, but
callers usually want to use this method with `CLOCK_MONOTONIC` when
relative timeouts are requested, and when the appropriate interface expects
an absolute timeout relative to a specific clock (for example,
pthread_cond_clockwait() or sem_clockwait()). If !has_timeout(), attempts
to convert to a reasonable absolute timeout, but callers should to test
has_timeout() prefer to use a more appropriate interface.
```

<a id="sym-2070789"></a>

## absl::synchronization_internal::KernelTimeout::MakeAbsNanos

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 102 · prototype

```
int64_t absl::synchronization_internal::KernelTimeout::MakeAbsNanos() const
```

Комментарий исходника

```
Convert to unix epoch nanos for interfaces that expect an absolute timeout
in nanoseconds. If !has_timeout() or is_relative_timeout(), attempts to
convert to a reasonable absolute timeout, but callers should to test
has_timeout() and is_relative_timeout() and prefer to use a more
appropriate interface.
```

<a id="sym-2070790"></a>

## absl::synchronization_internal::KernelTimeout::InMillisecondsFromNow

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 113 · prototype

```
DWord absl::synchronization_internal::KernelTimeout::InMillisecondsFromNow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2070791"></a>

## absl::synchronization_internal::KernelTimeout::ToChronoTimePoint

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 120 · prototype

```
std::chrono::time_point<std::chrono::system_clock> absl::synchronization_internal::KernelTimeout::ToChronoTimePoint() const
```

Комментарий исходника

```
Convert to std::chrono::time_point for interfaces that expect an absolute
timeout, like std::condition_variable::wait_until(). If !has_timeout() or
is_relative_timeout(), attempts to convert to a reasonable absolute
timeout, but callers should test has_timeout() and is_relative_timeout()
and prefer to use a more appropriate interface.
```

<a id="sym-2070792"></a>

## absl::synchronization_internal::KernelTimeout::ToChronoDuration

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 129 · prototype

```
std::chrono::nanoseconds absl::synchronization_internal::KernelTimeout::ToChronoDuration() const
```

Комментарий исходника

```
Convert to std::chrono::time_point for interfaces that expect a relative
timeout, like std::condition_variable::wait_for(). If !has_timeout() or
is_absolute_timeout(), attempts to convert to a reasonable relative
timeout, but callers should test has_timeout() and is_absolute_timeout()
and prefer to use a more appropriate interface. Since the return value is a
relative duration, it should be recomputed by calling this method in the
case of a spurious wakeup.
```

<a id="sym-2070793"></a>

## absl::synchronization_internal::KernelTimeout::SupportsSteadyClock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 134 · function

```
bool absl::synchronization_internal::KernelTimeout::SupportsSteadyClock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–134

```
134 Возвращает true
```

<a id="sym-2070794"></a>

## absl::synchronization_internal::KernelTimeout::SteadyClockNow

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 140 · prototype

```
int64_t absl::synchronization_internal::KernelTimeout::SteadyClockNow()
```

Комментарий исходника

```
Returns the current time, expressed as a count of nanoseconds since the
epoch used by an arbitrary clock. The implementation tries to use a steady
(monotonic) clock if one is available.
```

<a id="sym-2070795"></a>

## absl::synchronization_internal::KernelTimeout::RawAbsNanos

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 160 · function

```
int64_t absl::synchronization_internal::KernelTimeout::RawAbsNanos() const
```

AST · строки 160–160

```
160 Возвращает static_cast<int64_t>(rep_ >> 1)
```

<a id="sym-2070796"></a>

## absl::synchronization_internal::KernelTimeout::InNanosecondsFromNow

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/kernel_timeout.h, строка 165 · prototype

```
int64_t absl::synchronization_internal::KernelTimeout::InNanosecondsFromNow() const
```

Комментарий исходника

```
Converts to nanoseconds from now. Since the return value is a relative
duration, it should be recomputed by calling this method in the case of a
spurious wakeup.
```

<a id="sym-2070797"></a>

## absl::synchronization_internal::PerThreadSem::PerThreadSem

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 43 · prototype

```
absl::synchronization_internal::PerThreadSem::PerThreadSem()
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070798"></a>

## absl::synchronization_internal::PerThreadSem::PerThreadSem

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 44 · prototype

```
absl::synchronization_internal::PerThreadSem::PerThreadSem(const PerThreadSem &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070799"></a>

## absl::synchronization_internal::PerThreadSem::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 45 · prototype

```
PerThreadSem & absl::synchronization_internal::PerThreadSem::operator =(const PerThreadSem &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070800"></a>

## absl::synchronization_internal::PerThreadSem::Tick

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 49 · prototype

```
void absl::synchronization_internal::PerThreadSem::Tick(base_internal::ThreadIdentity * identity)
```

Комментарий исходника

```
Routine invoked periodically (once a second) by a background thread.
Has no effect on user-visible state.
```

<a id="sym-2070801"></a>

## absl::synchronization_internal::PerThreadSem::SetThreadBlockedCounter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 61 · prototype

```
void absl::synchronization_internal::PerThreadSem::SetThreadBlockedCounter(std::atomic<int> * counter)
```

Комментарий исходника

```
---------------------------------------------------------------------------
Routines used by autosizing threadpools to detect when threads are
blocked.  Each thread has a counter pointer, initially zero.  If non-zero,
the implementation atomically increments the counter when it blocks on a
semaphore, a decrements it again when it wakes.  This allows a threadpool
to keep track of how many of its threads are blocked.
SetThreadBlockedCounter() should be used only by threadpool
implementations.  GetThreadBlockedCounter() should be used by modules that
block threads; if the pointer returned is non-zero, the location should be
incremented before the thread blocks, and decremented after it wakes.
```

<a id="sym-2070802"></a>

## absl::synchronization_internal::PerThreadSem::GetThreadBlockedCounter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 62 · prototype

```
std::atomic<int> * absl::synchronization_internal::PerThreadSem::GetThreadBlockedCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070803"></a>

## absl::synchronization_internal::PerThreadSem::Init

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 67 · prototype

```
void absl::synchronization_internal::PerThreadSem::Init(base_internal::ThreadIdentity * identity)
```

Комментарий исходника

```
Create the PerThreadSem associated with "identity".  Initializes count=0.
REQUIRES: May only be called by ThreadIdentity.
```

<a id="sym-2070804"></a>

## absl::synchronization_internal::PerThreadSem::Post

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 70 · prototype

```
void absl::synchronization_internal::PerThreadSem::Post(base_internal::ThreadIdentity * identity)
```

Комментарий исходника

```
Increments "identity"'s count.
```

<a id="sym-2070805"></a>

## absl::synchronization_internal::PerThreadSem::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 75 · prototype

```
bool absl::synchronization_internal::PerThreadSem::Wait(KernelTimeout t)
```

Комментарий исходника

```
Waits until either our count > 0 or t has expired.
If count > 0, decrements count and returns true.  Otherwise returns false.
!t.has_timeout() => Wait(t) will return true.
```

<a id="sym-2070806"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 94 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemInit)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2070807"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 96 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemPost)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2070808"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 98 · prototype

```
bool ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemWait)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2070809"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 100 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemPoke)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2070810"></a>

## absl::synchronization_internal::PerThreadSem::Init

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 104 · function

```
void absl::synchronization_internal::PerThreadSem::Init(absl::base_internal::ThreadIdentity * identity)
```

Границы Ctags · строки 104–107

```
106 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemInit)(identity)
```

<a id="sym-2070811"></a>

## absl::synchronization_internal::PerThreadSem::Post

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 109 · function

```
void absl::synchronization_internal::PerThreadSem::Post(absl::base_internal::ThreadIdentity * identity)
```

Границы Ctags · строки 109–112

```
111 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemPost)(identity)
```

<a id="sym-2070812"></a>

## absl::synchronization_internal::PerThreadSem::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/per_thread_sem.h, строка 114 · function

```
bool absl::synchronization_internal::PerThreadSem::Wait(absl::synchronization_internal::KernelTimeout t)
```

Границы Ctags · строки 114–117

```
116 Возвращает ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemWait)(t)
```

<a id="sym-2070813"></a>

## absl::synchronization_internal::PthreadWaiter::PthreadWaiter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/pthread_waiter.h, строка 34 · prototype

```
absl::synchronization_internal::PthreadWaiter::PthreadWaiter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070814"></a>

## absl::synchronization_internal::PthreadWaiter::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/pthread_waiter.h, строка 36 · prototype

```
bool absl::synchronization_internal::PthreadWaiter::Wait(KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070815"></a>

## absl::synchronization_internal::PthreadWaiter::Post

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/pthread_waiter.h, строка 37 · prototype

```
void absl::synchronization_internal::PthreadWaiter::Post()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070816"></a>

## absl::synchronization_internal::PthreadWaiter::Poke

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/pthread_waiter.h, строка 38 · prototype

```
void absl::synchronization_internal::PthreadWaiter::Poke()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070817"></a>

## absl::synchronization_internal::PthreadWaiter::TimedWait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/pthread_waiter.h, строка 43 · prototype

```
int absl::synchronization_internal::PthreadWaiter::TimedWait(KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070818"></a>

## absl::synchronization_internal::PthreadWaiter::InternalCondVarPoke

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/pthread_waiter.h, строка 46 · prototype

```
void absl::synchronization_internal::PthreadWaiter::InternalCondVarPoke()
```

Комментарий исходника

```
REQUIRES: mu_ must be held.
```

<a id="sym-2070819"></a>

## absl::synchronization_internal::SemWaiter::SemWaiter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/sem_waiter.h, строка 40 · prototype

```
absl::synchronization_internal::SemWaiter::SemWaiter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070820"></a>

## absl::synchronization_internal::SemWaiter::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/sem_waiter.h, строка 42 · prototype

```
bool absl::synchronization_internal::SemWaiter::Wait(KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070821"></a>

## absl::synchronization_internal::SemWaiter::Post

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/sem_waiter.h, строка 43 · prototype

```
void absl::synchronization_internal::SemWaiter::Post()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070822"></a>

## absl::synchronization_internal::SemWaiter::Poke

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/sem_waiter.h, строка 44 · prototype

```
void absl::synchronization_internal::SemWaiter::Poke()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070823"></a>

## absl::synchronization_internal::SemWaiter::TimedWait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/sem_waiter.h, строка 49 · prototype

```
int absl::synchronization_internal::SemWaiter::TimedWait(KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070824"></a>

## absl::synchronization_internal::StdcppWaiter::StdcppWaiter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/stdcpp_waiter.h, строка 34 · prototype

```
absl::synchronization_internal::StdcppWaiter::StdcppWaiter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070825"></a>

## absl::synchronization_internal::StdcppWaiter::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/stdcpp_waiter.h, строка 36 · prototype

```
bool absl::synchronization_internal::StdcppWaiter::Wait(KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070826"></a>

## absl::synchronization_internal::StdcppWaiter::Post

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/stdcpp_waiter.h, строка 37 · prototype

```
void absl::synchronization_internal::StdcppWaiter::Post()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070827"></a>

## absl::synchronization_internal::StdcppWaiter::Poke

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/stdcpp_waiter.h, строка 38 · prototype

```
void absl::synchronization_internal::StdcppWaiter::Poke()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070828"></a>

## absl::synchronization_internal::StdcppWaiter::InternalCondVarPoke

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/stdcpp_waiter.h, строка 44 · prototype

```
void absl::synchronization_internal::StdcppWaiter::InternalCondVarPoke()
```

Комментарий исходника

```
REQUIRES: mu_ must be held.
```

<a id="sym-2070829"></a>

## absl::synchronization_internal::ThreadPool::ThreadPool

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/thread_pool.h, строка 37 · function

```
absl::synchronization_internal::ThreadPool::ThreadPool(int num_threads)
```

AST · строки 37–42

```
38 Вызывает threads_.reserve(num_threads)
39 Цикл — for (int i = 0; i < num_threads; ++i)
40   Вызывает threads_.push_back(std::thread(&ThreadPool::WorkLoop, this))
```

<a id="sym-2070830"></a>

## absl::synchronization_internal::ThreadPool::ThreadPool

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/thread_pool.h, строка 44 · prototype

```
absl::synchronization_internal::ThreadPool::ThreadPool(const ThreadPool &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070831"></a>

## absl::synchronization_internal::ThreadPool::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/thread_pool.h, строка 45 · prototype

```
ThreadPool & absl::synchronization_internal::ThreadPool::operator =(const ThreadPool &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070832"></a>

## absl::synchronization_internal::ThreadPool::~ThreadPool

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/thread_pool.h, строка 47 · function

```
absl::synchronization_internal::ThreadPool::~ThreadPool()
```

AST · строки 47–57

```
49 Объявляет — absl::MutexLock l(&mu_);
50 Цикл — for (size_t i = 0; i < threads_.size(); i++)
51   Вызывает queue_.push(nullptr)
54 Перебор — for (auto &t : threads_)
55   Вызывает t.join()
```

<a id="sym-2070833"></a>

## absl::synchronization_internal::ThreadPool::Schedule

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/thread_pool.h, строка 60 · function

```
void absl::synchronization_internal::ThreadPool::Schedule(absl::AnyInvocable<void ()> func)
```

AST · строки 60–64

```
61 Вызывает assert(func != nullptr)
62 Объявляет — absl::MutexLock l(&mu_);
63 Вызывает queue_.push(std::move(func))
```

<a id="sym-2070834"></a>

## absl::synchronization_internal::ThreadPool::WorkAvailable

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/thread_pool.h, строка 67 · function

```
bool absl::synchronization_internal::ThreadPool::WorkAvailable() const
```

Границы Ctags · строки 67–69

```
68 Возвращает !queue_.empty()
```

<a id="sym-2070835"></a>

## absl::synchronization_internal::ThreadPool::WorkLoop

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/thread_pool.h, строка 71 · function

```
void absl::synchronization_internal::ThreadPool::WorkLoop()
```

AST · строки 71–85

```
72 Цикл с условием — while (true)
73   Объявляет — absl::AnyInvocable<void()> func;
75   Объявляет — absl::MutexLock l(&mu_);
76   Вызывает mu_.Await(absl::Condition(this, &ThreadPool::WorkAvailable))
77   Записывает в func значение std::move(queue_.front())
78   Вызывает queue_.pop()
80   Если (func == nullptr)
81     Выходит из ближайшего цикла или switch — break;
83   Вызывает func()
```

<a id="sym-2070836"></a>

## absl::synchronization_internal::ThreadPool::ABSL_GUARDED_BY

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/thread_pool.h, строка 88 · prototype

```
std::queue<absl::AnyInvocable<void ()>> queue_ absl::synchronization_internal::ThreadPool::ABSL_GUARDED_BY(mu_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2070837"></a>

## absl::synchronization_internal::WaiterBase::WaiterBase

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/waiter_base.h, строка 34 · prototype

```
absl::synchronization_internal::WaiterBase::WaiterBase()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2070838"></a>

## absl::synchronization_internal::WaiterBase::WaiterBase

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/waiter_base.h, строка 37 · prototype

```
absl::synchronization_internal::WaiterBase::WaiterBase(const WaiterBase &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070839"></a>

## absl::synchronization_internal::WaiterBase::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/waiter_base.h, строка 38 · prototype

```
WaiterBase & absl::synchronization_internal::WaiterBase::operator =(const WaiterBase &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070840"></a>

## absl::synchronization_internal::WaiterBase::MaybeBecomeIdle

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/waiter_base.h, строка 71 · prototype

```
void absl::synchronization_internal::WaiterBase::MaybeBecomeIdle()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070841"></a>

## absl::synchronization_internal::WaiterCrtp::GetWaiter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/waiter_base.h, строка 78 · function

```
T * absl::synchronization_internal::WaiterCrtp::GetWaiter(base_internal::ThreadIdentity * identity)
```

AST · строки 78–83

```
79 Операция — static_assert( sizeof(T) <= sizeof(base_internal::ThreadIdentity::WaiterState), "Insufficient space for Waiter");
82 Возвращает reinterpret_cast<T*>(identity->waiter_state.data)
```

<a id="sym-2070842"></a>

## absl::synchronization_internal::Win32Waiter::Win32Waiter

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/win32_waiter.h, строка 38 · prototype

```
absl::synchronization_internal::Win32Waiter::Win32Waiter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070843"></a>

## absl::synchronization_internal::Win32Waiter::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/win32_waiter.h, строка 40 · prototype

```
bool absl::synchronization_internal::Win32Waiter::Wait(KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070844"></a>

## absl::synchronization_internal::Win32Waiter::Post

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/win32_waiter.h, строка 41 · prototype

```
void absl::synchronization_internal::Win32Waiter::Post()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070845"></a>

## absl::synchronization_internal::Win32Waiter::Poke

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/win32_waiter.h, строка 42 · prototype

```
void absl::synchronization_internal::Win32Waiter::Poke()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070846"></a>

## absl::synchronization_internal::Win32Waiter::InternalCondVarPoke

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/internal/win32_waiter.h, строка 52 · prototype

```
void absl::synchronization_internal::Win32Waiter::InternalCondVarPoke()
```

Комментарий исходника

```
REQUIRES: WinHelper::GetLock(this) must be held.
```

<a id="sym-2070847"></a>

## absl::Mutex::Mutex

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 159 · prototype

```
absl::Mutex::Mutex()
```

[Разбор связанной реализации](symbols-2071.md#sym-2070960)

Комментарий исходника

```
Creates a `Mutex` that is not held by anyone. This constructor is
typically used for Mutexes allocated on the heap or the stack.

To create `Mutex` instances with static storage duration
(e.g. a namespace-scoped or global variable), see
`Mutex::Mutex(absl::kConstInit)` below instead.
```

<a id="sym-2070848"></a>

## absl::Mutex::Mutex

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 172 · prototype

```
absl::Mutex::Mutex(absl::ConstInitType)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070961)

Комментарий исходника

```
Creates a mutex with static storage duration.  A global variable
constructed this way avoids the lifetime issues that can occur on program
startup and shutdown.  (See absl/base/const_init.h.)

For Mutexes allocated on the heap and stack, instead use the default
constructor, which can interact more fully with the thread sanitizer.

Example usage:
namespace foo {
ABSL_CONST_INIT absl::Mutex mu(absl::kConstInit);
}
```

<a id="sym-2070849"></a>

## absl::Mutex::~Mutex

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 174 · prototype

```
absl::Mutex::~Mutex()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070850"></a>

## absl::Mutex::Lock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 180 · prototype

```
void absl::Mutex::Lock()
```

Комментарий исходника

```
Mutex::Lock()

Blocks the calling thread, if necessary, until this `Mutex` is free, and
then acquires it exclusively. (This lock is also known as a "write lock.")
```

<a id="sym-2070851"></a>

## absl::Mutex::Unlock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 186 · prototype

```
void absl::Mutex::Unlock()
```

Комментарий исходника

```
Mutex::Unlock()

Releases this `Mutex` and returns it from the exclusive/write state to the
free state. Calling thread must hold the `Mutex` exclusively.
```

<a id="sym-2070852"></a>

## absl::Mutex::TryLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 193 · prototype

```
ABSL_MUST_USE_RESULT bool absl::Mutex::TryLock()
```

Комментарий исходника

```
Mutex::TryLock()

If the mutex can be acquired without blocking, does so exclusively and
returns `true`. Otherwise, returns `false`. Returns `true` with high
probability if the `Mutex` was free.
```

<a id="sym-2070853"></a>

## absl::Mutex::AssertHeld

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 203 · prototype

```
void absl::Mutex::AssertHeld() const
```

Комментарий исходника

```
Mutex::AssertHeld()

Require that the mutex be held exclusively (write mode) by this thread.

If the mutex is not currently held by this thread, this function may report
an error (typically by crashing with a diagnostic) or it may do nothing.
This function is intended only as a tool to assist debugging; it doesn't
guarantee correctness.
```

<a id="sym-2070854"></a>

## absl::Mutex::ReaderLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 244 · prototype

```
void absl::Mutex::ReaderLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070855"></a>

## absl::Mutex::ReaderUnlock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 251 · prototype

```
void absl::Mutex::ReaderUnlock()
```

Комментарий исходника

```
Mutex::ReaderUnlock()

Releases a read share of this `Mutex`. `ReaderUnlock` may return a mutex to
the free state if this thread holds the last reader lock on the mutex. Note
that you cannot call `ReaderUnlock()` on a mutex held in write mode.
```

<a id="sym-2070856"></a>

## absl::Mutex::ReaderTryLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 258 · prototype

```
ABSL_MUST_USE_RESULT bool absl::Mutex::ReaderTryLock()
```

Комментарий исходника

```
Mutex::ReaderTryLock()

If the mutex can be acquired without blocking, acquires this mutex for
shared access and returns `true`. Otherwise, returns `false`. Returns
`true` with high probability if the `Mutex` was free or shared.
```

<a id="sym-2070857"></a>

## absl::Mutex::AssertReaderHeld

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 269 · prototype

```
void absl::Mutex::AssertReaderHeld() const
```

Комментарий исходника

```
Mutex::AssertReaderHeld()

Require that the mutex be held at least in shared mode (read mode) by this
thread.

If the mutex is not currently held by this thread, this function may report
an error (typically by crashing with a diagnostic) or it may do nothing.
This function is intended only as a tool to assist debugging; it doesn't
guarantee correctness.
```

<a id="sym-2070858"></a>

## absl::Mutex::WriterLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 280 · function

```
void absl::Mutex::WriterLock()
```

Передаёт управление this->Lock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 280–280

```
280 Вызывает this->Lock()
```

<a id="sym-2070859"></a>

## absl::Mutex::WriterUnlock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 282 · function

```
void absl::Mutex::WriterUnlock()
```

Передаёт управление this->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 282–282

```
282 Вызывает this->Unlock()
```

<a id="sym-2070860"></a>

## absl::Mutex::WriterTryLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 284 · function

```
ABSL_MUST_USE_RESULT bool absl::Mutex::WriterTryLock()
```

Возвращает результат this->TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 284–287

```
286 Возвращает this->TryLock()
```

<a id="sym-2070861"></a>

## absl::Mutex::Await

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 329 · function

```
void absl::Mutex::Await(const Condition & cond)
```

AST · строки 329–331

```
330 Вызывает AwaitCommon(cond, synchronization_internal::KernelTimeout::Never())
```

<a id="sym-2070862"></a>

## absl::Mutex::LockWhen

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 341 · function

```
void absl::Mutex::LockWhen(const Condition & cond)
```

Границы Ctags · строки 341–344

```
342 Вызывает LockWhenCommon(cond, synchronization_internal::KernelTimeout::Never(), true)
```

<a id="sym-2070863"></a>

## absl::Mutex::ReaderLockWhen

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 346 · function

```
void absl::Mutex::ReaderLockWhen(const Condition & cond)
```

Границы Ctags · строки 346–349

```
347 Вызывает LockWhenCommon(cond, synchronization_internal::KernelTimeout::Never(), false)
```

<a id="sym-2070864"></a>

## absl::Mutex::WriterLockWhen

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 351 · function

```
void absl::Mutex::WriterLockWhen(const Condition & cond)
```

Передаёт управление this->LockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 351–353

```
352 Вызывает this->LockWhen(cond)
```

<a id="sym-2070865"></a>

## absl::Mutex::AwaitWithTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 376 · function

```
bool absl::Mutex::AwaitWithTimeout(const Condition & cond,absl::Duration timeout)
```

Возвращает результат AwaitCommon с аргументами cond, synchronization_internal::KernelTimeout{timeout}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–378

```
377 Возвращает AwaitCommon(cond, synchronization_internal::KernelTimeout{timeout})
```

<a id="sym-2070866"></a>

## absl::Mutex::AwaitWithDeadline

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 380 · function

```
bool absl::Mutex::AwaitWithDeadline(const Condition & cond,absl::Time deadline)
```

Возвращает результат AwaitCommon с аргументами cond, synchronization_internal::KernelTimeout{deadline}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–382

```
381 Возвращает AwaitCommon(cond, synchronization_internal::KernelTimeout{deadline})
```

<a id="sym-2070867"></a>

## absl::Mutex::LockWhenWithTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 395 · function

```
bool absl::Mutex::LockWhenWithTimeout(const Condition & cond,absl::Duration timeout)
```

Возвращает результат LockWhenCommon с аргументами  cond, synchronization_internal::KernelTimeout{timeout}, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 395–399

```
397 Возвращает LockWhenCommon( cond, synchronization_internal::KernelTimeout{timeout}, true)
```

<a id="sym-2070868"></a>

## absl::Mutex::ReaderLockWhenWithTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 400 · function

```
bool absl::Mutex::ReaderLockWhenWithTimeout(const Condition & cond,absl::Duration timeout)
```

Возвращает результат LockWhenCommon с аргументами  cond, synchronization_internal::KernelTimeout{timeout}, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 400–404

```
402 Возвращает LockWhenCommon( cond, synchronization_internal::KernelTimeout{timeout}, false)
```

<a id="sym-2070869"></a>

## absl::Mutex::WriterLockWhenWithTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 405 · function

```
bool absl::Mutex::WriterLockWhenWithTimeout(const Condition & cond,absl::Duration timeout)
```

Возвращает результат this->LockWhenWithTimeout с аргументами cond, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 405–408

```
407 Возвращает this->LockWhenWithTimeout(cond, timeout)
```

<a id="sym-2070870"></a>

## absl::Mutex::LockWhenWithDeadline

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 421 · function

```
bool absl::Mutex::LockWhenWithDeadline(const Condition & cond,absl::Time deadline)
```

Возвращает результат LockWhenCommon с аргументами  cond, synchronization_internal::KernelTimeout{deadline}, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 421–425

```
423 Возвращает LockWhenCommon( cond, synchronization_internal::KernelTimeout{deadline}, true)
```

<a id="sym-2070871"></a>

## absl::Mutex::ReaderLockWhenWithDeadline

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 426 · function

```
bool absl::Mutex::ReaderLockWhenWithDeadline(const Condition & cond,absl::Time deadline)
```

Возвращает результат LockWhenCommon с аргументами  cond, synchronization_internal::KernelTimeout{deadline}, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 426–430

```
428 Возвращает LockWhenCommon( cond, synchronization_internal::KernelTimeout{deadline}, false)
```

<a id="sym-2070872"></a>

## absl::Mutex::WriterLockWhenWithDeadline

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 431 · function

```
bool absl::Mutex::WriterLockWhenWithDeadline(const Condition & cond,absl::Time deadline)
```

Возвращает результат this->LockWhenWithDeadline с аргументами cond, deadline. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 431–434

```
433 Возвращает this->LockWhenWithDeadline(cond, deadline)
```

<a id="sym-2070873"></a>

## absl::Mutex::EnableInvariantDebugging

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 453 · prototype

```
void absl::Mutex::EnableInvariantDebugging(void (* invariant)(void *),void * arg)
```

Комментарий исходника

```
Mutex::EnableInvariantDebugging()

If `invariant`!=null and if invariant debugging has been enabled globally,
cause `(*invariant)(arg)` to be called at moments when the invariant for
this `Mutex` should hold (for example: just after acquire, just before
release).

The routine `invariant` should have no side-effects since it is not
guaranteed how many times it will be called; it should check the invariant
and crash if it does not hold. Enabling global invariant debugging may
substantially reduce `Mutex` performance; it should be set only for
non-production runs.  Optimization options may also disable invariant
checks.
```

<a id="sym-2070874"></a>

## absl::Mutex::EnableDebugLog

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 462 · prototype

```
void absl::Mutex::EnableDebugLog(const char * name)
```

Комментарий исходника

```
Mutex::EnableDebugLog()

Cause all subsequent uses of this `Mutex` to be logged via
`ABSL_RAW_LOG(INFO)`. Log entries are tagged with `name` if no previous
call to `EnableInvariantDebugging()` or `EnableDebugLog()` has been made.

Note: This method substantially reduces `Mutex` performance.
```

<a id="sym-2070875"></a>

## absl::Mutex::ForgetDeadlockInfo

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 471 · prototype

```
void absl::Mutex::ForgetDeadlockInfo()
```

Комментарий исходника

```
Mutex::ForgetDeadlockInfo()

Forget any deadlock-detection information previously gathered
about this `Mutex`. Call this method in debug mode when the lock ordering
of a `Mutex` changes.
```

<a id="sym-2070876"></a>

## absl::Mutex::AssertNotHeld

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 484 · prototype

```
void absl::Mutex::AssertNotHeld() const
```

Комментарий исходника

```
Mutex::AssertNotHeld()

Return immediately if this thread does not hold this `Mutex` in any
mode; otherwise, may report an error (typically by crashing with a
diagnostic), or may return immediately.

Currently this check is performed only if all of:
- in debug mode
- SetMutexDeadlockDetectionMode() has been set to kReport or kAbort
- number of locks concurrently held by this thread is not large.
are true.
```

<a id="sym-2070877"></a>

## absl::Mutex::InternalAttemptToUseMutexInFatalSignalHandler

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 505 · prototype

```
void absl::Mutex::InternalAttemptToUseMutexInFatalSignalHandler()
```

Комментарий исходника

```
Mutex::InternalAttemptToUseMutexInFatalSignalHandler()

Causes the `Mutex` implementation to prepare itself for re-entry caused by
future use of `Mutex` within a fatal signal handler. This method is
intended for use only for last-ditch attempts to log crash information.
It does not guarantee that attempts to use Mutexes within the handler will
not deadlock; it merely makes other faults less likely.

WARNING:  This routine must be invoked from a signal handler, and the
signal handler must either loop forever or terminate the process.
Attempts to return from (or `longjmp` out of) the signal handler once this
call has been made may cause arbitrary program behaviour including
crashes and deadlocks.
```

<a id="sym-2070878"></a>

## absl::Mutex::IncrementSynchSem

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 512 · prototype

```
void absl::Mutex::IncrementSynchSem(Mutex * mu,base_internal::PerThreadSynch * w)
```

Комментарий исходника

```
Post()/Wait() versus associated PerThreadSem; in class for required
friendship with PerThreadSem.
```

<a id="sym-2070879"></a>

## absl::Mutex::DecrementSynchSem

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 513 · prototype

```
bool absl::Mutex::DecrementSynchSem(Mutex * mu,base_internal::PerThreadSynch * w,synchronization_internal::KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070880"></a>

## absl::Mutex::LockSlowLoop

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 517 · prototype

```
void absl::Mutex::LockSlowLoop(SynchWaitParams * waitp,int flags)
```

Комментарий исходника

```
slow path acquire
```

<a id="sym-2070881"></a>

## absl::Mutex::LockSlowWithDeadline

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 519 · prototype

```
bool absl::Mutex::LockSlowWithDeadline(MuHow how,const Condition * cond,synchronization_internal::KernelTimeout t,int flags)
```

Комментарий исходника

```
wrappers around LockSlowLoop()
```

<a id="sym-2070882"></a>

## absl::Mutex::LockSlow

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 522 · prototype

```
void absl::Mutex::LockSlow(MuHow how,const Condition * cond,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070883"></a>

## absl::Mutex::UnlockSlow

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 525 · prototype

```
void absl::Mutex::UnlockSlow(SynchWaitParams * waitp)
```

Комментарий исходника

```
slow path release
```

<a id="sym-2070884"></a>

## absl::Mutex::TryLockSlow

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 527 · prototype

```
bool absl::Mutex::TryLockSlow()
```

Комментарий исходника

```
TryLock slow path.
```

<a id="sym-2070885"></a>

## absl::Mutex::ReaderTryLockSlow

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 529 · prototype

```
bool absl::Mutex::ReaderTryLockSlow()
```

Комментарий исходника

```
ReaderTryLock slow path.
```

<a id="sym-2070886"></a>

## absl::Mutex::AwaitCommon

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 531 · prototype

```
bool absl::Mutex::AwaitCommon(const Condition & cond,synchronization_internal::KernelTimeout t)
```

Комментарий исходника

```
Common code between Await() and AwaitWithTimeout/Deadline()
```

<a id="sym-2070887"></a>

## absl::Mutex::LockWhenCommon

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 533 · prototype

```
bool absl::Mutex::LockWhenCommon(const Condition & cond,synchronization_internal::KernelTimeout t,bool write)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 342](symbols-2071.md#sym-2070862) · [строка 347](symbols-2071.md#sym-2070863) · [строка 397](symbols-2071.md#sym-2070867) · [строка 402](symbols-2071.md#sym-2070868)

<a id="sym-2070888"></a>

## absl::Mutex::TryRemove

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 536 · prototype

```
void absl::Mutex::TryRemove(base_internal::PerThreadSynch * s)
```

Комментарий исходника

```
Attempt to remove thread s from queue.
```

<a id="sym-2070889"></a>

## absl::Mutex::Block

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 538 · prototype

```
void absl::Mutex::Block(base_internal::PerThreadSynch * s)
```

Комментарий исходника

```
Block a thread on mutex.
```

<a id="sym-2070890"></a>

## absl::Mutex::Wakeup

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 540 · prototype

```
base_internal::PerThreadSynch * absl::Mutex::Wakeup(base_internal::PerThreadSynch * w)
```

Комментарий исходника

```
Wake a thread; return successor.
```

<a id="sym-2070891"></a>

## absl::Mutex::Dtor

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 541 · prototype

```
void absl::Mutex::Dtor()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1070](symbols-2071.md#sym-2070962)

<a id="sym-2070892"></a>

## absl::Mutex::Trans

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 544 · prototype

```
void absl::Mutex::Trans(MuHow how)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070893"></a>

## absl::Mutex::Fer

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 545 · prototype

```
void absl::Mutex::Fer(base_internal::PerThreadSynch * w)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070894"></a>

## absl::Mutex::Mutex

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 549 · function

```
absl::Mutex::Mutex(const volatile Mutex *)
```

AST · строки 549–549

```
549 Пустое тело функции.
```

<a id="sym-2070895"></a>

## absl::Mutex::Mutex

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 551 · prototype

```
absl::Mutex::Mutex(const Mutex &)
```

Явное объявление · строки 551–551

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070896"></a>

## absl::Mutex::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 552 · prototype

```
Mutex & absl::Mutex::operator =(const Mutex &)
```

Явное объявление · строки 552–552

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070897"></a>

## absl::MutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 584 · function

```
Mutex * mu absl::MutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION(mu)
```

AST · строки 584–586

```
584 Инициализирует — : mu_(mu)
585 Вызывает this->mu_->Lock()
```

<a id="sym-2070898"></a>

## absl::MutexLock::MutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 591 · function

```
absl::MutexLock::MutexLock(Mutex * mu,const Condition & cond)
```

Передаёт управление this->mu_->LockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 591–595

```
594 Вызывает this->mu_->LockWhen(cond)
```

<a id="sym-2070899"></a>

## absl::MutexLock::MutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 597 · prototype

```
absl::MutexLock::MutexLock(const MutexLock &)
```

Явное объявление · строки 597–597

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070900"></a>

## absl::MutexLock::MutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 598 · prototype

```
absl::MutexLock::MutexLock(MutexLock &&)
```

Явное объявление · строки 598–598

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070901"></a>

## absl::MutexLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 599 · prototype

```
MutexLock & absl::MutexLock::operator =(const MutexLock &)
```

Явное объявление · строки 599–599

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070902"></a>

## absl::MutexLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 600 · prototype

```
MutexLock & absl::MutexLock::operator =(MutexLock &&)
```

Явное объявление · строки 600–600

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070903"></a>

## absl::MutexLock::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 602 · function

```
~MutexLock () absl::MutexLock::ABSL_UNLOCK_FUNCTION()
```

Передаёт управление this->mu_->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 602–602

```
602 Вызывает this->mu_->Unlock()
```

<a id="sym-2070904"></a>

## absl::ReaderMutexLock::ABSL_SHARED_LOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 614 · function

```
Mutex * mu absl::ReaderMutexLock::ABSL_SHARED_LOCK_FUNCTION(mu)
```

AST · строки 614–616

```
614 Инициализирует — : mu_(mu)
615 Вызывает mu->ReaderLock()
```

<a id="sym-2070905"></a>

## absl::ReaderMutexLock::ReaderMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 618 · function

```
absl::ReaderMutexLock::ReaderMutexLock(Mutex * mu,const Condition & cond)
```

Передаёт управление mu->ReaderLockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 618–622

```
621 Вызывает mu->ReaderLockWhen(cond)
```

<a id="sym-2070906"></a>

## absl::ReaderMutexLock::ReaderMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 624 · prototype

```
absl::ReaderMutexLock::ReaderMutexLock(const ReaderMutexLock &)
```

Явное объявление · строки 624–624

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070907"></a>

## absl::ReaderMutexLock::ReaderMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 625 · prototype

```
absl::ReaderMutexLock::ReaderMutexLock(ReaderMutexLock &&)
```

Явное объявление · строки 625–625

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070908"></a>

## absl::ReaderMutexLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 626 · prototype

```
ReaderMutexLock & absl::ReaderMutexLock::operator =(const ReaderMutexLock &)
```

Явное объявление · строки 626–626

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070909"></a>

## absl::ReaderMutexLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 627 · prototype

```
ReaderMutexLock & absl::ReaderMutexLock::operator =(ReaderMutexLock &&)
```

Явное объявление · строки 627–627

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070910"></a>

## absl::ReaderMutexLock::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 629 · function

```
~ReaderMutexLock () absl::ReaderMutexLock::ABSL_UNLOCK_FUNCTION()
```

Передаёт управление this->mu_->ReaderUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 629–629

```
629 Вызывает this->mu_->ReaderUnlock()
```

<a id="sym-2070911"></a>

## absl::WriterMutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 641 · function

```
Mutex * mu absl::WriterMutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION(mu)
```

AST · строки 641–644

```
642 Инициализирует — : mu_(mu)
643 Вызывает mu->WriterLock()
```

<a id="sym-2070912"></a>

## absl::WriterMutexLock::WriterMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 646 · function

```
absl::WriterMutexLock::WriterMutexLock(Mutex * mu,const Condition & cond)
```

Передаёт управление mu->WriterLockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 646–650

```
649 Вызывает mu->WriterLockWhen(cond)
```

<a id="sym-2070913"></a>

## absl::WriterMutexLock::WriterMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 652 · prototype

```
absl::WriterMutexLock::WriterMutexLock(const WriterMutexLock &)
```

Явное объявление · строки 652–652

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070914"></a>

## absl::WriterMutexLock::WriterMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 653 · prototype

```
absl::WriterMutexLock::WriterMutexLock(WriterMutexLock &&)
```

Явное объявление · строки 653–653

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070915"></a>

## absl::WriterMutexLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 654 · prototype

```
WriterMutexLock & absl::WriterMutexLock::operator =(const WriterMutexLock &)
```

Явное объявление · строки 654–654

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070916"></a>

## absl::WriterMutexLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 655 · prototype

```
WriterMutexLock & absl::WriterMutexLock::operator =(WriterMutexLock &&)
```

Явное объявление · строки 655–655

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070917"></a>

## absl::WriterMutexLock::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 657 · function

```
~WriterMutexLock () absl::WriterMutexLock::ABSL_UNLOCK_FUNCTION()
```

Передаёт управление this->mu_->WriterUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–657

```
657 Вызывает this->mu_->WriterUnlock()
```

<a id="sym-2070918"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 718 · prototype

```
absl::Condition::Condition(bool (* func)(void *),void * arg)
```

Комментарий исходника

```
A Condition that returns the result of "(*func)(arg)"
```

<a id="sym-2070919"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 730 · prototype

```
absl::Condition::Condition(bool (* func)(T *),T * arg)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070967)

Комментарий исходника

```
Templated version for people who are averse to casts.

To use a lambda, prepend it with unary plus, which converts the lambda
into a function pointer:
Condition(+[](T* t) { return ...; }, arg).

Note: lambdas in this case must contain no bound variables.

See class comment for performance advice.
```

<a id="sym-2070920"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 744 · prototype

```
absl::Condition::Condition(bool (* func)(T *),typename absl::internal::type_identity<T>::type * arg)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070968)

Комментарий исходника

```
Same as above, but allows for cases where `arg` comes from a pointer that
is convertible to the function parameter type `T*` but not an exact match.

For example, the argument might be `X*` but the function takes `const X*`,
or the argument might be `Derived*` while the function takes `Base*`, and
so on for cases where the argument pointer can be implicitly converted.

Implementation notes: This constructor overload is required in addition to
the one above to allow deduction of `T` from `arg` for cases such as where
a function template is passed as `func`. Also, the dummy `typename = void`
template parameter exists just to work around a MSVC mangling bug.
```

<a id="sym-2070921"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 756 · prototype

```
absl::Condition::Condition(T * object,bool (absl::internal::type_identity<T>::type::* method)())
```

[Разбор связанной реализации](symbols-2071.md#sym-2070969)

Комментарий исходника

```
Templated version for invoking a method that returns a `bool`.

`Condition(object, &Class::Method)` constructs a `Condition` that evaluates
`object->Method()`.

Implementation Note: `absl::internal::type_identity` is used to allow
methods to come from base classes. A simpler signature like
`Condition(T*, bool (T::*)())` does not suffice.
```

<a id="sym-2070922"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 761 · prototype

```
absl::Condition::Condition(const T * object,bool (absl::internal::type_identity<T>::type::* method)()const)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070970)

Комментарий исходника

```
Same as above, for const members
```

<a id="sym-2070923"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 765 · prototype

```
absl::Condition::Condition(const bool * cond)
```

Комментарий исходника

```
A Condition that returns the value of `*cond`
```

<a id="sym-2070924"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 794 · function

```
absl::Condition::Condition(const T * obj)
```

AST · строки 794–795

```
795 Инициализирует — : Condition(obj, static_cast<bool (T::*)() const>(&T::operator()))
795 Пустое тело функции.
```

<a id="sym-2070925"></a>

## absl::Condition::Eval

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 811 · prototype

```
bool absl::Condition::Eval() const
```

Комментарий исходника

```
Evaluates the condition.
```

<a id="sym-2070926"></a>

## absl::Condition::GuaranteedEqual

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 820 · prototype

```
bool absl::Condition::GuaranteedEqual(const Condition * a,const Condition * b)
```

Комментарий исходника

```
Returns `true` if the two conditions are guaranteed to return the same
value if evaluated at the same time, `false` if the evaluation *may* return
different results.

Two `Condition` values are guaranteed equal if both their `func` and `arg`
components are the same. A null pointer is equivalent to a `true`
condition.
```

<a id="sym-2070927"></a>

## absl::Condition::CallVoidPtrFunction

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 851 · prototype

```
bool absl::Condition::CallVoidPtrFunction(const Condition *)
```

Комментарий исходника

```
Various functions eval_ can point to:
```

<a id="sym-2070928"></a>

## absl::Condition::CastAndCallFunction

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 853 · prototype

```
bool absl::Condition::CastAndCallFunction(const Condition * c)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070966)

<a id="sym-2070929"></a>

## absl::Condition::CastAndCallMethod

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 855 · prototype

```
bool absl::Condition::CastAndCallMethod(const Condition * c)
```

[Разбор связанной реализации](symbols-2071.md#sym-2070965)

<a id="sym-2070930"></a>

## absl::Condition::StoreCallback

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 859 · function

```
void absl::Condition::StoreCallback(T callback)
```

AST · строки 859–864

```
860 Операция — static_assert( sizeof(callback) <= sizeof(callback_), "An overlarge pointer was passed as a callback to Condition.");
863 Вызывает std::memcpy(callback_, &callback, sizeof(callback))
```

<a id="sym-2070931"></a>

## absl::Condition::ReadCallback

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 867 · function

```
void absl::Condition::ReadCallback(T * callback) const
```

AST · строки 867–869

```
868 Вызывает std::memcpy(callback, callback_, sizeof(*callback))
```

<a id="sym-2070932"></a>

## absl::Condition::AlwaysTrue

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 871 · function

```
bool absl::Condition::AlwaysTrue(const Condition *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 871–871

```
871 Возвращает true
```

<a id="sym-2070933"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 874 · function

```
absl::Condition::Condition()
```

AST · строки 874–874

```
874 Инициализирует — : eval_(AlwaysTrue), arg_(nullptr)
874 Пустое тело функции.
```

<a id="sym-2070934"></a>

## absl::CondVar::CondVar

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 916 · prototype

```
absl::CondVar::CondVar()
```

[Разбор связанной реализации](symbols-2071.md#sym-2070964)

Комментарий исходника

```
A `CondVar` allocated on the heap or on the stack can use the this
constructor.
```

<a id="sym-2070935"></a>

## absl::CondVar::Wait

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 925 · function

```
void absl::CondVar::Wait(Mutex * mu)
```

AST · строки 925–927

```
926 Вызывает WaitCommon(mu, synchronization_internal::KernelTimeout::Never())
```

<a id="sym-2070936"></a>

## absl::CondVar::WaitWithTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 942 · function

```
bool absl::CondVar::WaitWithTimeout(Mutex * mu,absl::Duration timeout)
```

AST · строки 942–944

```
943 Возвращает WaitCommon(mu, synchronization_internal::KernelTimeout(timeout))
```

<a id="sym-2070937"></a>

## absl::CondVar::WaitWithDeadline

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 961 · function

```
bool absl::CondVar::WaitWithDeadline(Mutex * mu,absl::Time deadline)
```

AST · строки 961–963

```
962 Возвращает WaitCommon(mu, synchronization_internal::KernelTimeout(deadline))
```

<a id="sym-2070938"></a>

## absl::CondVar::Signal

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 968 · prototype

```
void absl::CondVar::Signal()
```

Комментарий исходника

```
CondVar::Signal()

Signal this `CondVar`; wake at least one waiter if one exists.
```

<a id="sym-2070939"></a>

## absl::CondVar::SignalAll

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 973 · prototype

```
void absl::CondVar::SignalAll()
```

Комментарий исходника

```
CondVar::SignalAll()

Signal this `CondVar`; wake all waiters.
```

<a id="sym-2070940"></a>

## absl::CondVar::EnableDebugLog

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 980 · prototype

```
void absl::CondVar::EnableDebugLog(const char * name)
```

Комментарий исходника

```
CondVar::EnableDebugLog()

Causes all subsequent uses of this `CondVar` to be logged via
`ABSL_RAW_LOG(INFO)`. Log entries are tagged with `name` if `name != 0`.
Note: this method substantially reduces `CondVar` performance.
```

<a id="sym-2070941"></a>

## absl::CondVar::WaitCommon

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 983 · prototype

```
bool absl::CondVar::WaitCommon(Mutex * mutex,synchronization_internal::KernelTimeout t)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 926](symbols-2071.md#sym-2070935) · [строка 943](symbols-2071.md#sym-2070936) · [строка 962](symbols-2071.md#sym-2070937)

<a id="sym-2070942"></a>

## absl::CondVar::Remove

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 984 · prototype

```
void absl::CondVar::Remove(base_internal::PerThreadSynch * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070943"></a>

## absl::CondVar::CondVar

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 986 · prototype

```
absl::CondVar::CondVar(const CondVar &)
```

Явное объявление · строки 986–986

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070944"></a>

## absl::CondVar::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 987 · prototype

```
CondVar & absl::CondVar::operator =(const CondVar &)
```

Явное объявление · строки 987–987

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070945"></a>

## absl::MutexLockMaybe::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1000 · function

```
Mutex * mu absl::MutexLockMaybe::ABSL_EXCLUSIVE_LOCK_FUNCTION(mu)
```

AST · строки 1000–1005

```
1001 Инициализирует — : mu_(mu)
1002 Если (this->mu_ != nullptr)
1003   Вызывает this->mu_->Lock()
```

<a id="sym-2070946"></a>

## absl::MutexLockMaybe::MutexLockMaybe

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1007 · function

```
absl::MutexLockMaybe::MutexLockMaybe(Mutex * mu,const Condition & cond)
```

Границы Ctags · строки 1007–1013

```
1010 Если (this->mu_ != nullptr)
1011   Вызывает this->mu_->LockWhen(cond)
```

<a id="sym-2070947"></a>

## absl::MutexLockMaybe::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1015 · function

```
~MutexLockMaybe () absl::MutexLockMaybe::ABSL_UNLOCK_FUNCTION()
```

AST · строки 1015–1019

```
1016 Если (this->mu_ != nullptr)
1017   Вызывает this->mu_->Unlock()
```

<a id="sym-2070948"></a>

## absl::MutexLockMaybe::MutexLockMaybe

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1023 · prototype

```
absl::MutexLockMaybe::MutexLockMaybe(const MutexLockMaybe &)
```

Явное объявление · строки 1023–1023

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070949"></a>

## absl::MutexLockMaybe::MutexLockMaybe

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1024 · prototype

```
absl::MutexLockMaybe::MutexLockMaybe(MutexLockMaybe &&)
```

Явное объявление · строки 1024–1024

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070950"></a>

## absl::MutexLockMaybe::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1025 · prototype

```
MutexLockMaybe & absl::MutexLockMaybe::operator =(const MutexLockMaybe &)
```

Явное объявление · строки 1025–1025

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070951"></a>

## absl::MutexLockMaybe::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1026 · prototype

```
MutexLockMaybe & absl::MutexLockMaybe::operator =(MutexLockMaybe &&)
```

Явное объявление · строки 1026–1026

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070952"></a>

## absl::ReleasableMutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1035 · function

```
Mutex * mu absl::ReleasableMutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION(mu)
```

AST · строки 1035–1038

```
1036 Инициализирует — : mu_(mu)
1037 Вызывает this->mu_->Lock()
```

<a id="sym-2070953"></a>

## absl::ReleasableMutexLock::ReleasableMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1040 · function

```
absl::ReleasableMutexLock::ReleasableMutexLock(Mutex * mu,const Condition & cond)
```

Передаёт управление this->mu_->LockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1040–1044

```
1043 Вызывает this->mu_->LockWhen(cond)
```

<a id="sym-2070954"></a>

## absl::ReleasableMutexLock::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1046 · function

```
~ReleasableMutexLock () absl::ReleasableMutexLock::ABSL_UNLOCK_FUNCTION()
```

AST · строки 1046–1050

```
1047 Если (this->mu_ != nullptr)
1048   Вызывает this->mu_->Unlock()
```

<a id="sym-2070955"></a>

## absl::ReleasableMutexLock::Release

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1052 · prototype

```
void absl::ReleasableMutexLock::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070956"></a>

## absl::ReleasableMutexLock::ReleasableMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1056 · prototype

```
absl::ReleasableMutexLock::ReleasableMutexLock(const ReleasableMutexLock &)
```

Явное объявление · строки 1056–1056

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070957"></a>

## absl::ReleasableMutexLock::ReleasableMutexLock

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1057 · prototype

```
absl::ReleasableMutexLock::ReleasableMutexLock(ReleasableMutexLock &&)
```

Явное объявление · строки 1057–1057

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070958"></a>

## absl::ReleasableMutexLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1058 · prototype

```
ReleasableMutexLock & absl::ReleasableMutexLock::operator =(const ReleasableMutexLock &)
```

Явное объявление · строки 1058–1058

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070959"></a>

## absl::ReleasableMutexLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1059 · prototype

```
ReleasableMutexLock & absl::ReleasableMutexLock::operator =(ReleasableMutexLock &&)
```

Явное объявление · строки 1059–1059

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070960"></a>

## absl::Mutex::Mutex

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1062 · function

```
absl::Mutex::Mutex()
```

AST · строки 1062–1064

```
1062 Инициализирует — : mu_(0)
1063 Вызывает ABSL_TSAN_MUTEX_CREATE(this, __tsan_mutex_not_static)
```

<a id="sym-2070961"></a>

## absl::Mutex::Mutex

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1066 · function

```
absl::Mutex::Mutex(absl::ConstInitType)
```

AST · строки 1066–1066

```
1066 Инициализирует — : mu_(0)
1066 Пустое тело функции.
```

<a id="sym-2070962"></a>

## absl::Mutex::~Mutex

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1070 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE absl::Mutex::~Mutex()
```

Передаёт управление Dtor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1070

```
1070 Вызывает Dtor()
```

<a id="sym-2070963"></a>

## absl::Mutex::Dtor

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1080 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::Mutex::Dtor()
```

AST · строки 1080–1080

```
1080 Пустое тело функции.
```

<a id="sym-2070964"></a>

## absl::CondVar::CondVar

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1083 · function

```
absl::CondVar::CondVar()
```

AST · строки 1083–1083

```
1083 Инициализирует — : cv_(0)
1083 Пустое тело функции.
```

<a id="sym-2070965"></a>

## absl::Condition::CastAndCallMethod

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1087 · function

```
bool absl::Condition::CastAndCallMethod(const Condition * c)
```

AST с фрагментами · строки 1087–1092

```
1088 Объявляет — T* object = static_cast<T*>(c->arg_);
1089 Объявляет — ConditionMethodPtr condition_method_pointer;
1090 Вызывает c->ReadCallback(&condition_method_pointer)
1091 Возвращает (object->*condition_method_pointer)()
```

<a id="sym-2070966"></a>

## absl::Condition::CastAndCallFunction

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1096 · function

```
bool absl::Condition::CastAndCallFunction(const Condition * c)
```

AST · строки 1096–1101

```
1097 Объявляет — bool (*function)(T*);
1098 Вызывает c->ReadCallback(&function)
1099 Объявляет — T* argument = static_cast<T*>(c->arg_);
1100 Возвращает (*function)(argument)
```

<a id="sym-2070967"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1104 · function

```
absl::Condition::Condition(bool (* func)(T *),T * arg)
```

AST · строки 1104–1110

```
1105 Инициализирует — : eval_(&CastAndCallFunction<T>), arg_(const_cast<void*>(static_cast<const void*>(arg)))
1107 Операция — static_assert(sizeof(&func) <= sizeof(callback_), "An overlarge function pointer was passed to Condition.");
1109 Вызывает StoreCallback(func)
```

<a id="sym-2070968"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1113 · function

```
absl::Condition::Condition(bool (* func)(T *),typename absl::internal::type_identity<T>::type * arg)
```

AST · строки 1113–1116

```
1116 Инициализирует — : Condition(func, arg)
1116 Пустое тело функции.
```

<a id="sym-2070969"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1119 · function

```
absl::Condition::Condition(T * object,bool (absl::internal::type_identity<T>::type::* method)())
```

AST · строки 1119–1125

```
1121 Инициализирует — : eval_(&CastAndCallMethod<T, decltype(method)>), arg_(object)
1122 Операция — static_assert(sizeof(&method) <= sizeof(callback_), "An overlarge method pointer was passed to Condition.");
1124 Вызывает StoreCallback(method)
```

<a id="sym-2070970"></a>

## absl::Condition::Condition

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1128 · function

```
absl::Condition::Condition(const T * object,bool (absl::internal::type_identity<T>::type::* method)()const)
```

AST · строки 1128–1134

```
1131 Инициализирует — : eval_(&CastAndCallMethod<const T, decltype(method)>), arg_(reinterpret_cast<void*>(const_cast<T*>(object)))
1133 Вызывает StoreCallback(method)
```

<a id="sym-2070971"></a>

## absl::RegisterMutexProfiler

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1148 · prototype

```
void absl::RegisterMutexProfiler(void (* fn)(int64_t wait_cycles))
```

Комментарий исходника

```
Register hooks for profiling support.

The function pointer registered here will be called whenever a mutex is
contended.  The callback is given the cycles for which waiting happened (as
measured by //absl/base/internal/cycleclock.h, and which may not
be real "cycle" counts.)

There is no ordering guarantee between when the hook is registered and when
callbacks will begin.  Only a single profiler can be installed in a running
binary; if this function is called a second time with a different function
pointer, the value is ignored (and will cause an assertion failure in debug
mode.)
```

<a id="sym-2070972"></a>

## absl::RegisterMutexTracer

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1162 · prototype

```
void absl::RegisterMutexTracer(void (* fn)(const char * msg,const void * obj,int64_t wait_cycles))
```

Комментарий исходника

```
Register a hook for Mutex tracing.

The function pointer registered here will be called whenever a mutex is
contended.  The callback is given an opaque handle to the contended mutex,
an event name, and the number of wait cycles (as measured by
//absl/base/internal/cycleclock.h, and which may not be real
"cycle" counts.)

The only event name currently sent is "slow release".

This has the same ordering and single-use limitations as
RegisterMutexProfiler() above.
```

<a id="sym-2070973"></a>

## absl::RegisterCondVarTracer

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1177 · prototype

```
void absl::RegisterCondVarTracer(void (* fn)(const char * msg,const void * cv))
```

Комментарий исходника

```
Register a hook for CondVar tracing.

The function pointer registered here will be called here on various CondVar
events.  The callback is given an opaque handle to the CondVar object and
a string identifying the event.  This is thread-safe, but only a single
tracer can be registered.

Events that can be sent are "Wait", "Unwait", "Signal wakeup", and
"SignalAll wakeup".

This has the same ordering and single-use limitations as
RegisterMutexProfiler() above.
```

<a id="sym-2070974"></a>

## absl::EnableMutexInvariantDebugging

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1184 · prototype

```
void absl::EnableMutexInvariantDebugging(bool enabled)
```

Комментарий исходника

```
EnableMutexInvariantDebugging()

Enable or disable global support for Mutex invariant debugging.  If enabled,
then invariant predicates can be registered per-Mutex for debug checking.
See Mutex::EnableInvariantDebugging().
```

<a id="sym-2070975"></a>

## absl::SetMutexDeadlockDetectionMode

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1204 · prototype

```
void absl::SetMutexDeadlockDetectionMode(OnDeadlockCycle mode)
```

Комментарий исходника

```
SetMutexDeadlockDetectionMode()

Enable or disable global support for detection of potential deadlocks
due to Mutex lock ordering inversions.  When set to 'kIgnore', tracking of
lock ordering is disabled.  Otherwise, in debug builds, a lock ordering graph
will be maintained internally, and detected cycles will be reported in
the manner chosen here.
```

<a id="sym-2070976"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/mutex.h, строка 1216 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalMutexYield)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2070977"></a>

## absl::Notification::Notification

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 68 · function

```
absl::Notification::Notification()
```

AST · строки 68–68

```
68 Инициализирует — : notified_yet_(false)
68 Пустое тело функции.
```

<a id="sym-2070978"></a>

## absl::Notification::Notification

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 69 · function

```
absl::Notification::Notification(bool prenotify)
```

AST · строки 69–69

```
69 Инициализирует — : notified_yet_(prenotify)
69 Пустое тело функции.
```

<a id="sym-2070979"></a>

## absl::Notification::Notification

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 70 · prototype

```
absl::Notification::Notification(const Notification &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2070980"></a>

## absl::Notification::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 71 · prototype

```
Notification & absl::Notification::operator =(const Notification &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2070981"></a>

## absl::Notification::~Notification

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 72 · prototype

```
absl::Notification::~Notification()
```

Реализация для этой записи пока не установлена.

<a id="sym-2070982"></a>

## absl::Notification::HasBeenNotified

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 77 · function

```
ABSL_MUST_USE_RESULT bool absl::Notification::HasBeenNotified() const
```

Возвращает результат HasBeenNotifiedInternal с аргументами &this->notified_yet_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает HasBeenNotifiedInternal(&this->notified_yet_)
```

<a id="sym-2070983"></a>

## absl::Notification::WaitForNotification

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 86 · prototype

```
void absl::Notification::WaitForNotification() const
```

Комментарий исходника

```
Notification::WaitForNotification()

Blocks the calling thread until the notification's "notified" state is
`true`. Note that if `Notify()` has been previously called on this
notification, this function will immediately return.
```

<a id="sym-2070984"></a>

## absl::Notification::WaitForNotificationWithTimeout

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 93 · prototype

```
bool absl::Notification::WaitForNotificationWithTimeout(absl::Duration timeout) const
```

Комментарий исходника

```
Notification::WaitForNotificationWithTimeout()

Blocks until either the notification's "notified" state is `true` (which
may occur immediately) or the timeout has elapsed, returning the value of
its "notified" state in either case.
```

<a id="sym-2070985"></a>

## absl::Notification::WaitForNotificationWithDeadline

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 100 · prototype

```
bool absl::Notification::WaitForNotificationWithDeadline(absl::Time deadline) const
```

Комментарий исходника

```
Notification::WaitForNotificationWithDeadline()

Blocks until either the notification's "notified" state is `true` (which
may occur immediately) or the deadline has expired, returning the value of
its "notified" state in either case.
```

<a id="sym-2070986"></a>

## absl::Notification::Notify

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 108 · prototype

```
void absl::Notification::Notify()
```

Комментарий исходника

```
Notification::Notify()

Sets the "notified" state of this notification to `true` and wakes waiting
threads. Note: do not call `Notify()` multiple times on the same
`Notification`; calling `Notify()` more than once on the same notification
results in undefined behavior.
```

<a id="sym-2070987"></a>

## absl::Notification::HasBeenNotifiedInternal

Source/ThirdParty/abseil/20240722.0/include/absl/synchronization/notification.h, строка 111 · function

```
bool absl::Notification::HasBeenNotifiedInternal(const std::atomic<bool> * notified_yet)
```

Возвращает результат notified_yet->load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает notified_yet->load(std::memory_order_acquire)
```

<a id="sym-2070988"></a>

## absl::GetWeekday

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 383 · function

```
Weekday absl::GetWeekday(CivilSecond cs)
```

Возвращает результат time_internal::cctz::get_weekday с аргументами cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–385

```
384 Возвращает time_internal::cctz::get_weekday(cs)
```

<a id="sym-2070989"></a>

## absl::NextWeekday

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 417 · function

```
CivilDay absl::NextWeekday(CivilDay cd,Weekday wd)
```

AST · строки 417–419

```
418 Возвращает CivilDay(time_internal::cctz::next_weekday(cd, wd))
```

<a id="sym-2070990"></a>

## absl::PrevWeekday

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 420 · function

```
CivilDay absl::PrevWeekday(CivilDay cd,Weekday wd)
```

AST · строки 420–422

```
421 Возвращает CivilDay(time_internal::cctz::prev_weekday(cd, wd))
```

<a id="sym-2070991"></a>

## absl::GetYearDay

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 435 · function

```
int absl::GetYearDay(CivilSecond cs)
```

Возвращает результат time_internal::cctz::get_yearday с аргументами cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–437

```
436 Возвращает time_internal::cctz::get_yearday(cs)
```

<a id="sym-2070992"></a>

## absl::FormatCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 458 · prototype

```
std::string absl::FormatCivilTime(CivilSecond c)
```

Комментарий исходника

```
FormatCivilTime()

Formats the given civil-time value into a string value of the following
format:

Type        | Format
---------------------------------
CivilSecond | YYYY-MM-DDTHH:MM:SS
CivilMinute | YYYY-MM-DDTHH:MM
CivilHour   | YYYY-MM-DDTHH
CivilDay    | YYYY-MM-DD
CivilMonth  | YYYY-MM
CivilYear   | YYYY

Example:

absl::CivilDay d = absl::CivilDay(1969, 7, 20);
std::string day_string = absl::FormatCivilTime(d);  // "1969-07-20"
```

<a id="sym-2070993"></a>

## absl::FormatCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 459 · prototype

```
std::string absl::FormatCivilTime(CivilMinute c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070994"></a>

## absl::FormatCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 460 · prototype

```
std::string absl::FormatCivilTime(CivilHour c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070995"></a>

## absl::FormatCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 461 · prototype

```
std::string absl::FormatCivilTime(CivilDay c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070996"></a>

## absl::FormatCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 462 · prototype

```
std::string absl::FormatCivilTime(CivilMonth c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070997"></a>

## absl::FormatCivilTime

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 463 · prototype

```
std::string absl::FormatCivilTime(CivilYear c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2070998"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 467 · function

```
void absl::AbslStringify(Sink & sink,CivilSecond c)
```

AST · строки 467–469

```
468 Вызывает sink.Append(FormatCivilTime(c))
```

<a id="sym-2070999"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 471 · function

```
void absl::AbslStringify(Sink & sink,CivilMinute c)
```

AST · строки 471–473

```
472 Вызывает sink.Append(FormatCivilTime(c))
```

<a id="sym-2071000"></a>

## absl::AbslStringify

Source/ThirdParty/abseil/20240722.0/include/absl/time/civil_time.h, строка 475 · function

```
void absl::AbslStringify(Sink & sink,CivilHour c)
```

AST · строки 475–477

```
476 Вызывает sink.Append(FormatCivilTime(c))
```

